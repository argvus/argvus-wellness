//! The rules of the reminders, as a state machine without a clock of its own.
//!
//! Every call receives a [`Moment`]. Countdowns run on the boot-time clock, so
//! changing the wall clock or the time zone neither fires nor delays a
//! reminder. The policy:
//!
//! - One reminder at a time, with [`GAP`] between two of them. A module is
//!   never queued twice, so nothing piles up behind a pause, do not disturb or
//!   a suspended computer.
//! - A module counts again only after its reminder was answered or expired.
//! - After [`ABSENCE`] or more of suspension, or with the service stopped for
//!   that long past the due time, Eye Care and Movement start over: the user
//!   was away from the screen.
//! - A pause freezes the countdowns. Do not disturb only holds reminders back.

use crate::config::Config;
use crate::model::{Module, Outcome, Stage, TimerState};
use crate::timers::{SavedPause, SavedTimer, SavedTimers};
use argvus_time_core::ticks::Ticks;
use chrono::{DateTime, TimeDelta, Utc};
use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;
use uuid::Uuid;

/// Quiet time between the end of a reminder and the next one.
pub const GAP: Duration = Duration::from_secs(60);
/// How long a reminder waits for an answer.
pub const REMINDER_LIFETIME: Duration = Duration::from_secs(120);
/// An absence this long counts as a break from the screen.
pub const ABSENCE: Duration = Duration::from_secs(5 * 60);
/// Answered occurrences remembered, to tell a late answer from a wrong ID.
const REMEMBERED_ANSWERS: usize = 32;
/// A wall-clock change smaller than this is measurement noise.
const CLOCK_TOLERANCE: TimeDelta = TimeDelta::seconds(1);

/// One reading of the clocks.
#[derive(Debug, Clone, Copy)]
pub struct Moment {
  pub ticks: Ticks,
  pub utc: DateTime<Utc>,
}

impl Moment {
  pub fn now() -> Self {
    Self {
      ticks: Ticks::now(),
      utc: Utc::now(),
    }
  }

  fn boot(self) -> Duration {
    self.ticks.boottime
  }
}

/// The reminder or break on screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Active {
  pub id: Uuid,
  pub module: Module,
  pub stage: Stage,
  /// Started by the user rather than by the timer.
  pub is_manual: bool,
  /// Full length of the current stage.
  pub length: Duration,
  ends: Duration,
}

/// What the service has to do after a transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
  /// Show the active occurrence; its stage tells how.
  Present(Active),
  /// The occurrence ended; take it off the screen and store the outcome.
  Resolved {
    id: Uuid,
    module: Module,
    outcome: Outcome,
  },
  /// The occurrence left the screen without an outcome and will come back.
  Withdrawn(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ActionError {
  #[error("this reminder was already answered")]
  AlreadyResolved,
  #[error("there is no such reminder")]
  NotFound,
  #[error("this module has no break")]
  NoBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Timer {
  Off,
  Counting {
    due: Duration,
  },
  Held {
    left: Duration,
  },
  /// Owed since this moment; also what a restart of the service reads.
  Waiting {
    since: Duration,
  },
  Active {
    since: Duration,
  },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pause {
  UntilResumed,
  Until(Duration),
}

/// The timer of a module, for display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerView {
  pub module: Module,
  pub state: TimerState,
  /// When a counting timer ends.
  pub due_at: Option<DateTime<Utc>>,
  /// What a held timer has left.
  pub left: Option<Duration>,
}

#[derive(Debug)]
pub struct Scheduler {
  config: Config,
  timers: BTreeMap<Module, Timer>,
  active: Option<Active>,
  pause: Option<Pause>,
  is_quiet: bool,
  quiet_until: Duration,
  answered: VecDeque<Uuid>,
  last_ticks: Ticks,
  /// Wall-clock time of the boot-time origin. It moves only when the wall
  /// clock really changed, so published instants stay equal between ticks.
  origin: DateTime<Utc>,
}

impl Scheduler {
  /// Starts from the saved timers; a module without one starts a new countdown.
  pub fn new(config: Config, saved: &SavedTimers, moment: Moment) -> Self {
    let now = moment.boot();
    let mut scheduler = Self {
      config,
      timers: BTreeMap::new(),
      active: None,
      pause: None,
      is_quiet: false,
      // Leave the session a moment to settle before the first reminder.
      quiet_until: now + GAP,
      answered: VecDeque::new(),
      last_ticks: moment.ticks,
      origin: origin(moment),
    };
    for module in Module::ALL {
      let timer = if config.is_enabled(module) {
        scheduler.restored_timer(module, saved.modules.get(&module), moment)
      } else {
        Timer::Off
      };
      scheduler.timers.insert(module, timer);
    }
    match saved.pause {
      Some(SavedPause::UntilResumed) => scheduler.hold(None, now),
      Some(SavedPause::Until(end)) => match (end - moment.utc).to_std() {
        Ok(left) if !left.is_zero() => scheduler.hold(Some(left), now),
        _ => scheduler.release_held(now),
      },
      None => scheduler.release_held(now),
    }
    scheduler
  }

  fn restored_timer(&self, module: Module, saved: Option<&SavedTimer>, moment: Moment) -> Timer {
    let interval = self.config.interval(module);
    let now = moment.boot();
    let fresh = Timer::Counting {
      due: now + interval,
    };
    match saved {
      None => fresh,
      Some(SavedTimer::HeldMilliseconds(left)) => Timer::Held {
        left: Duration::from_millis(*left).min(interval),
      },
      Some(SavedTimer::DueAt(due_at)) => match (*due_at - moment.utc).to_std() {
        // A wall clock set back must not stretch the countdown. A snooze can
        // be longer than the interval, hence the larger of the two.
        Ok(left) => Timer::Counting {
          due: now + left.min(interval.max(self.config.snooze())),
        },
        Err(_) => {
          let late = (moment.utc - *due_at).to_std().unwrap_or_default();
          if module.is_satisfied_by_absence() && late >= ABSENCE {
            fresh
          } else {
            Timer::Waiting { since: now }
          }
        }
      },
    }
  }

  pub fn config(&self) -> &Config {
    &self.config
  }

  pub fn active(&self) -> Option<&Active> {
    self.active.as_ref()
  }

  pub fn is_paused(&self) -> bool {
    self.pause.is_some()
  }

  /// When the pause ends by itself.
  pub fn paused_until(&self) -> Option<DateTime<Utc>> {
    match self.pause {
      Some(Pause::Until(end)) => Some(self.wall_clock(end)),
      Some(Pause::UntilResumed) | None => None,
    }
  }

  pub fn is_quiet(&self) -> bool {
    self.is_quiet
  }

  /// When the current stage of the active occurrence ends.
  pub fn active_ends_at(&self) -> Option<DateTime<Utc>> {
    self
      .active
      .as_ref()
      .map(|active| self.wall_clock(active.ends))
  }

  pub fn timers(&self) -> impl Iterator<Item = TimerView> + '_ {
    self.timers.iter().map(|(module, timer)| {
      let (state, due_at, left) = match *timer {
        Timer::Off => (TimerState::Off, None, None),
        Timer::Counting { due } => (TimerState::Counting, Some(self.wall_clock(due)), None),
        Timer::Held { left } => (TimerState::Held, None, Some(left)),
        Timer::Waiting { .. } => (TimerState::Waiting, None, None),
        Timer::Active { .. } => (TimerState::Active, None, None),
      };
      TimerView {
        module: *module,
        state,
        due_at,
        left,
      }
    })
  }

  pub fn snapshot(&self) -> SavedTimers {
    let modules = self
      .timers
      .iter()
      .filter_map(|(module, timer)| {
        let saved = match *timer {
          Timer::Off => return None,
          Timer::Counting { due } => SavedTimer::DueAt(self.wall_clock(due)),
          Timer::Held { left } => {
            SavedTimer::HeldMilliseconds(u64::try_from(left.as_millis()).unwrap_or(u64::MAX))
          }
          // Still owed after a restart.
          Timer::Waiting { since } | Timer::Active { since } => {
            SavedTimer::DueAt(self.wall_clock(since))
          }
        };
        Some((*module, saved))
      })
      .collect();
    let pause = self.pause.map(|pause| match pause {
      Pause::UntilResumed => SavedPause::UntilResumed,
      Pause::Until(end) => SavedPause::Until(self.wall_clock(end)),
    });
    SavedTimers::new(pause, modules)
  }

  /// How long nothing can happen without an action of the user.
  pub fn time_to_next_event(&self, moment: Moment) -> Option<Duration> {
    let counting = self.timers.values().filter_map(|timer| match timer {
      Timer::Counting { due } => Some(*due),
      _ => None,
    });
    let pause_end = match self.pause {
      Some(Pause::Until(end)) => Some(end),
      _ => None,
    };
    let next_reminder =
      (self.can_present() && self.next_waiting().is_some()).then_some(self.quiet_until);
    counting
      .chain(self.active.as_ref().map(|active| active.ends))
      .chain(pause_end)
      .chain(next_reminder)
      .min()
      .map(|deadline| deadline.saturating_sub(moment.boot()))
  }

  /// Applies everything that became due. Call it when a deadline passed, and
  /// after the computer woke up.
  pub fn tick(&mut self, moment: Moment) -> Vec<Effect> {
    let now = moment.boot();
    let slept = moment.ticks.suspended_since(self.last_ticks);
    self.last_ticks = moment.ticks;
    let measured = origin(moment);
    if (measured - self.origin).abs() > CLOCK_TOLERANCE {
      self.origin = measured;
    }

    let mut effects = Vec::new();
    if slept >= ABSENCE {
      self.start_over_after_absence(now, &mut effects);
    }
    if let Some(active) = self.active.as_ref().filter(|active| active.ends <= now) {
      let outcome = match active.stage {
        Stage::Reminder => Outcome::Expired,
        Stage::Break => Outcome::Completed,
      };
      self.resolve(outcome, None, now, &mut effects);
    }
    if matches!(self.pause, Some(Pause::Until(end)) if end <= now) {
      self.release(now);
    }
    for timer in self.timers.values_mut() {
      if matches!(timer, Timer::Counting { due } if *due <= now) {
        *timer = Timer::Waiting { since: now };
      }
    }
    self.present_next(now, &mut effects);
    effects
  }

  fn start_over_after_absence(&mut self, now: Duration, effects: &mut Vec<Effect>) {
    if self.active.is_some() {
      self.resolve(Outcome::Expired, None, now, effects);
    }
    for (module, timer) in &mut self.timers {
      let is_owed = matches!(timer, Timer::Counting { .. } | Timer::Waiting { .. });
      if module.is_satisfied_by_absence() && is_owed {
        *timer = Timer::Counting {
          due: now + self.config.interval(*module),
        };
      }
    }
    self.quiet_until = now + GAP;
  }

  /// Starts the break of `module` now. The running reminder of the same module
  /// becomes the break; the one of another module waits for its turn.
  pub fn start_break(
    &mut self,
    module: Module,
    moment: Moment,
  ) -> Result<Vec<Effect>, ActionError> {
    let length = self
      .config
      .break_length(module)
      .ok_or(ActionError::NoBreak)?;
    let now = moment.boot();
    let mut effects = Vec::new();
    let mut id = Uuid::new_v4();
    if let Some(active) = &self.active {
      if active.module != module {
        self.withdraw(&mut effects);
      } else if active.stage == Stage::Break {
        return Ok(effects);
      } else {
        id = active.id;
      }
    }
    self.present(id, module, Stage::Break, true, length, now, &mut effects);
    Ok(effects)
  }

  pub fn complete(&mut self, id: Uuid, moment: Moment) -> Result<Vec<Effect>, ActionError> {
    self.answer(id, Outcome::Completed, None, moment)
  }

  pub fn skip(&mut self, id: Uuid, moment: Moment) -> Result<Vec<Effect>, ActionError> {
    self.answer(id, Outcome::Skipped, None, moment)
  }

  pub fn snooze(
    &mut self,
    id: Uuid,
    delay: Duration,
    moment: Moment,
  ) -> Result<Vec<Effect>, ActionError> {
    self.answer(id, Outcome::Snoozed, Some(delay), moment)
  }

  fn answer(
    &mut self,
    id: Uuid,
    outcome: Outcome,
    delay: Option<Duration>,
    moment: Moment,
  ) -> Result<Vec<Effect>, ActionError> {
    if self.active.as_ref().is_none_or(|active| active.id != id) {
      return Err(if self.answered.contains(&id) {
        ActionError::AlreadyResolved
      } else {
        ActionError::NotFound
      });
    }
    let mut effects = Vec::new();
    self.resolve(outcome, delay, moment.boot(), &mut effects);
    Ok(effects)
  }

  /// The user drank without being asked: answers a water reminder on screen
  /// and starts the countdown over.
  pub fn water_added(&mut self, moment: Moment) -> Vec<Effect> {
    let mut effects = Vec::new();
    let now = moment.boot();
    if self
      .active
      .as_ref()
      .is_some_and(|active| active.module == Module::Hydration)
    {
      self.resolve(Outcome::Completed, None, now, &mut effects);
    } else {
      self.restart(
        Module::Hydration,
        self.config.interval(Module::Hydration),
        now,
      );
    }
    effects
  }

  /// Freezes every countdown, for `length` or until [`Self::resume`].
  pub fn pause(&mut self, length: Option<Duration>, moment: Moment) -> Vec<Effect> {
    let mut effects = Vec::new();
    self.withdraw(&mut effects);
    self.hold(length, moment.boot());
    effects
  }

  pub fn resume(&mut self, moment: Moment) {
    if self.pause.is_some() {
      self.release(moment.boot());
    }
  }

  pub fn set_quiet(&mut self, is_quiet: bool) {
    self.is_quiet = is_quiet;
  }

  /// Applies new settings. Only a module whose own schedule changed starts a
  /// new countdown.
  pub fn set_config(&mut self, config: Config, moment: Moment) -> Vec<Effect> {
    let previous = std::mem::replace(&mut self.config, config);
    let now = moment.boot();
    let mut effects = Vec::new();
    for module in Module::ALL {
      let is_enabled = config.is_enabled(module);
      if is_enabled == previous.is_enabled(module)
        && config.interval(module) == previous.interval(module)
      {
        continue;
      }
      if self
        .active
        .as_ref()
        .is_some_and(|active| active.module == module)
      {
        if is_enabled {
          continue;
        }
        self.withdraw(&mut effects);
      }
      if is_enabled {
        self.timers.insert(module, Timer::Waiting { since: now });
        self.restart(module, config.interval(module), now);
      } else {
        self.timers.insert(module, Timer::Off);
      }
    }
    effects
  }

  // Transitions ---------------------------------------------------------------

  fn can_present(&self) -> bool {
    self.active.is_none() && self.pause.is_none() && !self.is_quiet
  }

  /// The module to remind about next. Longer intervals go first: they come
  /// around less often.
  fn next_waiting(&self) -> Option<Module> {
    self
      .timers
      .iter()
      .filter(|(_, timer)| matches!(timer, Timer::Waiting { .. }))
      .map(|(module, _)| *module)
      .max_by_key(|module| self.config.interval(*module))
  }

  fn present_next(&mut self, now: Duration, effects: &mut Vec<Effect>) {
    if !self.can_present() || now < self.quiet_until {
      return;
    }
    let Some(module) = self.next_waiting() else {
      return;
    };
    let break_length = self
      .config
      .break_length(module)
      .filter(|_| self.config.delivery == crate::model::Delivery::Immersive);
    let (stage, length) = match break_length {
      Some(length) => (Stage::Break, length),
      None => (Stage::Reminder, REMINDER_LIFETIME),
    };
    self.present(Uuid::new_v4(), module, stage, false, length, now, effects);
  }

  #[expect(clippy::too_many_arguments, reason = "the fields of one occurrence")]
  fn present(
    &mut self,
    id: Uuid,
    module: Module,
    stage: Stage,
    is_manual: bool,
    length: Duration,
    now: Duration,
    effects: &mut Vec<Effect>,
  ) {
    let active = Active {
      id,
      module,
      stage,
      is_manual,
      length,
      ends: now + length,
    };
    // A module that is turned off can still take a break by hand.
    if self.config.is_enabled(module) {
      self.timers.insert(module, Timer::Active { since: now });
    }
    effects.push(Effect::Present(active.clone()));
    self.active = Some(active);
  }

  /// Ends the active occurrence and starts the next countdown of its module.
  fn resolve(
    &mut self,
    outcome: Outcome,
    delay: Option<Duration>,
    now: Duration,
    effects: &mut Vec<Effect>,
  ) {
    let Some(active) = self.active.take() else {
      return;
    };
    if self.answered.len() == REMEMBERED_ANSWERS {
      self.answered.pop_front();
    }
    self.answered.push_back(active.id);
    let countdown = delay.unwrap_or_else(|| self.config.interval(active.module));
    self.restart(active.module, countdown, now);
    self.quiet_until = now + GAP;
    effects.push(Effect::Resolved {
      id: active.id,
      module: active.module,
      outcome,
    });
  }

  /// Takes the active occurrence off the screen; it is still owed.
  fn withdraw(&mut self, effects: &mut Vec<Effect>) {
    if let Some(active) = self.active.take() {
      if let Some(timer) = self.timers.get_mut(&active.module)
        && let Timer::Active { since } = *timer
      {
        *timer = Timer::Waiting { since };
      }
      effects.push(Effect::Withdrawn(active.id));
    }
  }

  fn restart(&mut self, module: Module, countdown: Duration, now: Duration) {
    let is_paused = self.pause.is_some();
    if let Some(timer) = self.timers.get_mut(&module)
      && *timer != Timer::Off
    {
      *timer = if is_paused {
        Timer::Held { left: countdown }
      } else {
        Timer::Counting {
          due: now + countdown,
        }
      };
    }
  }

  fn hold(&mut self, length: Option<Duration>, now: Duration) {
    self.pause = Some(length.map_or(Pause::UntilResumed, |length| Pause::Until(now + length)));
    for timer in self.timers.values_mut() {
      if let Timer::Counting { due } = *timer {
        *timer = Timer::Held {
          left: due.saturating_sub(now),
        };
      }
    }
  }

  fn release(&mut self, now: Duration) {
    self.pause = None;
    self.release_held(now);
    self.quiet_until = self.quiet_until.max(now + GAP);
  }

  fn release_held(&mut self, now: Duration) {
    for timer in self.timers.values_mut() {
      if let Timer::Held { left } = *timer {
        *timer = Timer::Counting { due: now + left };
      }
    }
  }

  fn wall_clock(&self, boot: Duration) -> DateTime<Utc> {
    TimeDelta::from_std(boot)
      .ok()
      .and_then(|since_boot| self.origin.checked_add_signed(since_boot))
      .unwrap_or(self.origin)
  }
}

fn origin(moment: Moment) -> DateTime<Utc> {
  TimeDelta::from_std(moment.boot())
    .ok()
    .and_then(|since_boot| moment.utc.checked_sub_signed(since_boot))
    .unwrap_or(moment.utc)
}

#[cfg(test)]
mod tests;
