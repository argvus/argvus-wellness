//! The only thread that changes anything: it applies commands and due times
//! to the scheduler, and carries out the effects.

use crate::board::StatusBoard;
use crate::history::History;
use crate::presenter::Presenter;
use argvus_wellness_core::config::Config;
use argvus_wellness_core::model::Module;
use argvus_wellness_core::paths::Paths;
use argvus_wellness_core::scheduler::{ActionError, Active, Effect, Moment, Scheduler};
use argvus_wellness_core::timers::SavedTimers;
use argvus_wellness_ipc::{
  DaySummary, ModuleStatus, Occurrence, Problem, Status, WaterEntry, WellnessError,
};
use chrono::Utc;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;
use uuid::Uuid;

/// Longest wait without looking at the clocks. The wait itself does not count
/// suspended time; this bounds the delay when logind cannot tell about it, and
/// notices a new day.
const LONGEST_WAIT: Duration = Duration::from_secs(60);
/// Longest delay a client can ask for in a snooze.
const LONGEST_SNOOZE_SECONDS: u32 = 24 * 60 * 60;

type Reply<T> = Result<T, WellnessError>;
pub type Answer<T> = Sender<Reply<T>>;

pub enum Command {
  Request(Request),
  /// The notification service was paused or resumed.
  DoNotDisturb(bool),
  /// The computer woke up; the due times have to be checked now.
  Resumed,
  OverlayExited {
    occurrence: Uuid,
    is_success: bool,
  },
  /// The notification server accepted the notification of an occurrence.
  Notified {
    occurrence: Uuid,
    notification: u32,
  },
  NotificationAction {
    notification: u32,
    action: NotificationAction,
  },
  Shutdown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationAction {
  Break,
  Done,
  Snooze,
  Skip,
}

pub enum Request {
  GetConfig(Answer<(Config, u64)>),
  UpdateConfig {
    config: Config,
    revision: u64,
    answer: Answer<u64>,
  },
  StartBreak {
    module: Module,
    answer: Answer<()>,
  },
  Complete {
    id: String,
    answer: Answer<()>,
  },
  Snooze {
    id: String,
    seconds: u32,
    answer: Answer<()>,
  },
  Skip {
    id: String,
    answer: Answer<()>,
  },
  Pause {
    seconds: u32,
    answer: Answer<()>,
  },
  Resume(Answer<()>),
  AddWater {
    amount_ml: u32,
    answer: Answer<i64>,
  },
  EditWater {
    id: i64,
    amount_ml: u32,
    answer: Answer<()>,
  },
  RemoveWater {
    id: i64,
    answer: Answer<()>,
  },
  WaterEntries {
    day: String,
    answer: Answer<Vec<WaterEntry>>,
  },
  DaySummary {
    day: String,
    answer: Answer<DaySummary>,
  },
  ClearData(Answer<()>),
}

pub struct Controller {
  paths: Paths,
  board: Arc<StatusBoard>,
  scheduler: Scheduler,
  history: History,
  presenter: Presenter,
  /// Why `config.toml` could not be used. The file is kept as it is until the
  /// user saves the settings, and copied before that.
  config_problem: Option<String>,
  config_revision: u64,
  water_revision: u64,
  is_do_not_disturb: bool,
  saved_timers: SavedTimers,
}

impl Controller {
  pub fn new(
    paths: Paths,
    board: Arc<StatusBoard>,
    connection: zbus::blocking::Connection,
    commands: Sender<Command>,
  ) -> Self {
    let moment = Moment::now();
    let (config, config_problem) = match Config::load(&paths.config_file()) {
      Ok(config) => (config, None),
      Err(error) => {
        log::error!("{error}; using the default settings");
        (Config::default(), Some(error.to_string()))
      }
    };
    let saved_timers = SavedTimers::load(&paths.timers_file());
    // A client that outlives a restart must not mistake the new revisions for
    // the ones it knows, so they start at the current time.
    let revision = u64::try_from(moment.utc.timestamp_millis()).unwrap_or(0);
    Self {
      history: History::open(&paths.database(), moment.utc),
      scheduler: Scheduler::new(config, &saved_timers, moment),
      presenter: Presenter::new(connection, commands),
      paths,
      board,
      config_problem,
      config_revision: revision,
      water_revision: revision,
      is_do_not_disturb: false,
      saved_timers,
    }
  }

  /// Runs until a [`Command::Shutdown`].
  pub fn run(mut self, inbox: &Receiver<Command>) {
    self.advance();
    loop {
      let wait = self
        .scheduler
        .time_to_next_event(Moment::now())
        .map_or(LONGEST_WAIT, |time| time.min(LONGEST_WAIT));
      match inbox.recv_timeout(wait) {
        Ok(Command::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
        Ok(command) => {
          // What became due before the command happens before it.
          self.tick();
          self.apply(command);
        }
        Err(RecvTimeoutError::Timeout) => {}
      }
      self.advance();
    }
  }

  /// Applies the due times, then publishes and saves the result.
  fn advance(&mut self) {
    self.tick();
    self.publish();
    self.save_timers();
  }

  fn tick(&mut self) {
    let moment = Moment::now();
    if self.history.follow_day(moment.utc) {
      self.water_revision += 1;
    }
    let effects = self.scheduler.tick(moment);
    self.carry_out(effects);
  }

  fn apply(&mut self, command: Command) {
    match command {
      Command::Request(request) => self.answer(request),
      Command::DoNotDisturb(is_on) => {
        self.is_do_not_disturb = is_on;
        self.update_quiet();
      }
      Command::OverlayExited {
        occurrence,
        is_success,
      } => {
        let glass_ml = self.scheduler.config().hydration.glass_ml;
        let snooze_minutes = self.scheduler.config().snooze_minutes;
        self.presenter.overlay_exited(
          occurrence,
          is_success,
          self.scheduler.active(),
          glass_ml,
          snooze_minutes,
        );
      }
      Command::Notified {
        occurrence,
        notification,
      } => self
        .presenter
        .notified(occurrence, notification, self.scheduler.active()),
      Command::NotificationAction {
        notification,
        action,
      } => self.notification_action(notification, action),
      // The tick around every command does the work.
      Command::Resumed | Command::Shutdown => {}
    }
  }

  fn answer(&mut self, request: Request) {
    // A client that gave up waiting is not an error of the service.
    match request {
      Request::GetConfig(answer) => {
        let _ = answer.send(Ok((*self.scheduler.config(), self.config_revision)));
      }
      Request::UpdateConfig {
        config,
        revision,
        answer,
      } => {
        let _ = answer.send(self.update_config(config, revision));
      }
      Request::StartBreak { module, answer } => {
        let _ = answer.send(self.start_break(module));
      }
      Request::Complete { id, answer } => {
        let _ = answer.send(parse_id(&id).and_then(|id| self.complete(id)));
      }
      Request::Snooze {
        id,
        seconds,
        answer,
      } => {
        let _ = answer.send(parse_id(&id).and_then(|id| self.snooze(id, seconds)));
      }
      Request::Skip { id, answer } => {
        let _ = answer.send(parse_id(&id).and_then(|id| self.skip(id)));
      }
      Request::Pause { seconds, answer } => {
        let length = (seconds > 0).then(|| Duration::from_secs(u64::from(seconds)));
        let effects = self.scheduler.pause(length, Moment::now());
        self.carry_out(effects);
        let _ = answer.send(Ok(()));
      }
      Request::Resume(answer) => {
        self.scheduler.resume(Moment::now());
        let _ = answer.send(Ok(()));
      }
      Request::AddWater { amount_ml, answer } => {
        let _ = answer.send(self.add_water(amount_ml));
      }
      Request::EditWater {
        id,
        amount_ml,
        answer,
      } => {
        let result = self.history.edit_water(id, amount_ml);
        self.water_revision += 1;
        let _ = answer.send(result);
      }
      Request::RemoveWater { id, answer } => {
        let result = self.history.remove_water(id);
        self.water_revision += 1;
        let _ = answer.send(result);
      }
      Request::WaterEntries { day, answer } => {
        let _ = answer.send(self.history.water_entries(&day));
      }
      Request::DaySummary { day, answer } => {
        let _ = answer.send(self.history.day_summary(&day));
      }
      Request::ClearData(answer) => {
        let result = self.history.clear();
        self.water_revision += 1;
        let _ = answer.send(result);
      }
    }
  }

  fn update_config(&mut self, config: Config, revision: u64) -> Reply<u64> {
    if revision != self.config_revision {
      return Err(WellnessError::Conflict(
        "the settings changed since they were read".to_owned(),
      ));
    }
    config
      .validate()
      .map_err(|error| WellnessError::InvalidArgument(error.to_string()))?;
    let path = self.paths.config_file();
    if self.config_problem.is_some() {
      self.keep_broken_config(&path)?;
    }
    config
      .save(&path)
      .map_err(|error| WellnessError::Failed(error.to_string()))?;
    self.config_problem = None;
    self.config_revision += 1;
    let effects = self.scheduler.set_config(config, Moment::now());
    self.carry_out(effects);
    self.update_quiet();
    Ok(self.config_revision)
  }

  /// Copies a file that could not be read, so saving never loses it.
  fn keep_broken_config(&self, path: &PathBuf) -> Reply<()> {
    let copy = path.with_file_name(format!("config.toml.invalid-{}", Utc::now().timestamp()));
    match std::fs::copy(path, &copy) {
      Ok(_) => {
        log::info!("kept the previous settings in {}", copy.display());
        Ok(())
      }
      Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
      Err(error) => Err(WellnessError::Failed(format!(
        "cannot keep a copy of {}: {error}",
        path.display()
      ))),
    }
  }

  fn start_break(&mut self, module: Module) -> Reply<()> {
    let effects = self
      .scheduler
      .start_break(module, Moment::now())
      .map_err(refused)?;
    self.carry_out(effects);
    Ok(())
  }

  fn complete(&mut self, id: Uuid) -> Reply<()> {
    let is_water = self
      .scheduler
      .active()
      .is_some_and(|active| active.id == id && active.module == Module::Hydration);
    if is_water {
      // The glass first: without a history the reminder stays unanswered
      // instead of losing the entry.
      self.add_water(self.scheduler.config().hydration.glass_ml)?;
      return Ok(());
    }
    let effects = self
      .scheduler
      .complete(id, Moment::now())
      .map_err(refused)?;
    self.carry_out(effects);
    Ok(())
  }

  fn snooze(&mut self, id: Uuid, seconds: u32) -> Reply<()> {
    let delay = match seconds {
      0 => self.scheduler.config().snooze(),
      1..=LONGEST_SNOOZE_SECONDS => Duration::from_secs(u64::from(seconds)),
      _ => {
        return Err(WellnessError::InvalidArgument(format!(
          "{seconds} seconds is longer than a day"
        )));
      }
    };
    let effects = self
      .scheduler
      .snooze(id, delay, Moment::now())
      .map_err(refused)?;
    self.carry_out(effects);
    Ok(())
  }

  fn skip(&mut self, id: Uuid) -> Reply<()> {
    let effects = self.scheduler.skip(id, Moment::now()).map_err(refused)?;
    self.carry_out(effects);
    Ok(())
  }

  fn add_water(&mut self, amount_ml: u32) -> Reply<i64> {
    let moment = Moment::now();
    let id = self.history.add_water(amount_ml, moment.utc)?;
    self.water_revision += 1;
    let effects = self.scheduler.water_added(moment);
    self.carry_out(effects);
    Ok(id)
  }

  fn notification_action(&mut self, notification: u32, action: NotificationAction) {
    let Some(id) = self.presenter.occurrence_of(notification) else {
      return;
    };
    let result = match action {
      NotificationAction::Done => self.complete(id),
      NotificationAction::Snooze => self.snooze(id, 0),
      NotificationAction::Skip => self.skip(id),
      NotificationAction::Break => match self.scheduler.active() {
        Some(active) if active.id == id => self.start_break(active.module),
        _ => Ok(()),
      },
    };
    if let Err(error) = result {
      log::warn!("notification action: {error}");
    }
  }

  fn update_quiet(&mut self) {
    let is_quiet = self.is_do_not_disturb && self.scheduler.config().respect_do_not_disturb;
    self.scheduler.set_quiet(is_quiet);
  }

  fn carry_out(&mut self, effects: Vec<Effect>) {
    for effect in effects {
      match effect {
        Effect::Present(active) => {
          let config = *self.scheduler.config();
          // The overlay reads the status as soon as it starts.
          self.publish();
          if let Some(occurrence) = self.occurrence(&active) {
            self.board.announce(occurrence);
          }
          self.presenter.present(&active, &config);
        }
        Effect::Resolved {
          id,
          module,
          outcome,
        } => {
          self
            .history
            .record(&id.to_string(), module, outcome, Utc::now());
          self.presenter.dismiss(id);
        }
        Effect::Withdrawn(id) => self.presenter.dismiss(id),
      }
    }
  }

  fn occurrence(&self, active: &Active) -> Option<Occurrence> {
    Some(Occurrence {
      id: active.id.to_string(),
      module: active.module,
      stage: active.stage,
      is_manual: active.is_manual,
      ends_unix_ms: self.scheduler.active_ends_at()?.timestamp_millis(),
      length_ms: milliseconds(active.length),
    })
  }

  fn publish(&self) {
    let config = self.scheduler.config();
    let modules = self
      .scheduler
      .timers()
      .map(|timer| ModuleStatus {
        module: timer.module,
        state: timer.state,
        due_unix_ms: timer.due_at.map_or(0, |due| due.timestamp_millis()),
        left_ms: timer.left.map_or(0, milliseconds),
        completed_today: self.history.completed_today(timer.module),
      })
      .collect();
    let (problem, problem_detail) = match (&self.config_problem, self.history.problem()) {
      (Some(detail), _) => (Problem::Configuration, detail.clone()),
      (None, Some(detail)) => (Problem::History, detail.to_owned()),
      (None, None) => (Problem::None, String::new()),
    };
    self.board.publish(Status {
      is_paused: self.scheduler.is_paused(),
      paused_until_unix_ms: self
        .scheduler
        .paused_until()
        .map_or(0, |end| end.timestamp_millis()),
      is_quiet: self.scheduler.is_quiet(),
      delivery: config.delivery,
      modules,
      active: self
        .scheduler
        .active()
        .and_then(|active| self.occurrence(active))
        .into_iter()
        .collect(),
      water_today_ml: self.history.water_today(),
      water_goal_ml: config.hydration.goal_ml,
      glass_ml: config.hydration.glass_ml,
      snooze_minutes: config.snooze_minutes,
      config_revision: self.config_revision,
      water_revision: self.water_revision,
      problem,
      problem_detail,
    });
  }

  /// Saves the timers when the schedule changed.
  fn save_timers(&mut self) {
    let timers = self.scheduler.snapshot();
    if timers == self.saved_timers {
      return;
    }
    if let Err(error) = timers.save(&self.paths.timers_file()) {
      log::warn!("cannot save the timers: {error}");
    }
    self.saved_timers = timers;
  }
}

fn milliseconds(duration: Duration) -> u64 {
  u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

fn parse_id(id: &str) -> Reply<Uuid> {
  id.parse()
    .map_err(|_| WellnessError::InvalidArgument(format!("{id:?} is not a reminder ID")))
}

fn refused(error: ActionError) -> WellnessError {
  let detail = error.to_string();
  match error {
    ActionError::AlreadyResolved => WellnessError::AlreadyResolved(detail),
    ActionError::NotFound => WellnessError::NotFound(detail),
    ActionError::NoBreak => WellnessError::InvalidArgument(detail),
  }
}
