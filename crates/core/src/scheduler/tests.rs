use super::*;
use crate::model::Delivery;
use chrono::TimeZone;

const MINUTE: Duration = Duration::from_secs(60);

/// A clock moved by hand.
struct Clock {
  moment: Moment,
}

impl Clock {
  fn new() -> Self {
    Self {
      moment: Moment {
        ticks: Ticks {
          monotonic: Duration::from_secs(1000),
          boottime: Duration::from_secs(1000),
        },
        utc: Utc.with_ymd_and_hms(2026, 12, 26, 12, 0, 0).unwrap(),
      },
    }
  }

  fn advance(&mut self, time: Duration) -> Moment {
    self.moment.ticks.monotonic += time;
    self.sleep(time)
  }

  /// Time passes with the computer suspended.
  fn sleep(&mut self, time: Duration) -> Moment {
    self.moment.ticks.boottime += time;
    self.moment.utc += time;
    self.moment
  }
}

fn config_with(change: impl FnOnce(&mut Config)) -> Config {
  let mut config = Config::default();
  change(&mut config);
  config
}

fn start(config: Config) -> (Scheduler, Clock) {
  let clock = Clock::new();
  let scheduler = Scheduler::new(config, &SavedTimers::default(), clock.moment);
  (scheduler, clock)
}

fn state(scheduler: &Scheduler, module: Module) -> TimerState {
  view(scheduler, module).state
}

fn view(scheduler: &Scheduler, module: Module) -> TimerView {
  scheduler
    .timers()
    .find(|timer| timer.module == module)
    .unwrap()
}

/// The reminder presented by `effects`.
fn presented(effects: &[Effect]) -> &Active {
  match effects {
    [.., Effect::Present(active)] => active,
    other => panic!("nothing presented: {other:?}"),
  }
}

/// Runs to the first Eye Care reminder.
fn with_eye_reminder() -> (Scheduler, Clock, Uuid) {
  let (mut scheduler, mut clock) = start(Config::default());
  let effects = scheduler.tick(clock.advance(20 * MINUTE));
  let active = presented(&effects);
  assert_eq!(active.module, Module::Eye);
  assert_eq!(active.stage, Stage::Reminder);
  let id = active.id;
  (scheduler, clock, id)
}

#[test]
fn a_reminder_comes_at_its_interval_and_not_before() {
  let (mut scheduler, mut clock) = start(Config::default());
  assert_eq!(
    scheduler.time_to_next_event(clock.moment),
    Some(20 * MINUTE)
  );
  assert!(
    scheduler
      .tick(clock.advance(20 * MINUTE - Duration::from_secs(1)))
      .is_empty()
  );
  assert_eq!(
    scheduler.time_to_next_event(clock.moment),
    Some(Duration::from_secs(1))
  );
  presented(&scheduler.tick(clock.advance(Duration::from_secs(1))));
}

#[test]
fn completing_records_once_and_restarts_the_countdown() {
  let (mut scheduler, mut clock, id) = with_eye_reminder();
  let effects = scheduler.complete(id, clock.advance(MINUTE / 2)).unwrap();
  assert_eq!(
    effects,
    [Effect::Resolved {
      id,
      module: Module::Eye,
      outcome: Outcome::Completed
    }]
  );
  // The second interface to answer gets an error and no second record.
  assert_eq!(
    scheduler.skip(id, clock.moment),
    Err(ActionError::AlreadyResolved)
  );
  assert_eq!(
    scheduler.complete(Uuid::new_v4(), clock.moment),
    Err(ActionError::NotFound)
  );
  assert_eq!(
    view(&scheduler, Module::Eye).due_at,
    Some(clock.moment.utc + 20 * MINUTE)
  );
}

#[test]
fn a_snoozed_reminder_comes_back_with_a_new_id() {
  let (mut scheduler, mut clock, id) = with_eye_reminder();
  scheduler.snooze(id, 5 * MINUTE, clock.moment).unwrap();
  assert!(scheduler.tick(clock.advance(4 * MINUTE)).is_empty());
  let effects = scheduler.tick(clock.advance(MINUTE));
  assert_ne!(presented(&effects).id, id);
}

#[test]
fn an_unanswered_reminder_expires() {
  let (mut scheduler, mut clock, id) = with_eye_reminder();
  let effects = scheduler.tick(clock.advance(REMINDER_LIFETIME));
  assert_eq!(
    effects,
    [Effect::Resolved {
      id,
      module: Module::Eye,
      outcome: Outcome::Expired
    }]
  );
  assert_eq!(state(&scheduler, Module::Eye), TimerState::Counting);
}

#[test]
fn a_break_keeps_the_id_of_its_reminder_and_completes_by_itself() {
  let (mut scheduler, mut clock, id) = with_eye_reminder();
  let effects = scheduler.start_break(Module::Eye, clock.moment).unwrap();
  let active = presented(&effects);
  assert_eq!((active.id, active.stage), (id, Stage::Break));
  // A second request does not restart the countdown.
  assert!(
    scheduler
      .start_break(Module::Eye, clock.moment)
      .unwrap()
      .is_empty()
  );
  let effects = scheduler.tick(clock.advance(Duration::from_secs(20)));
  assert!(matches!(
    effects[..],
    [Effect::Resolved {
      outcome: Outcome::Completed,
      ..
    }]
  ));
}

#[test]
fn water_has_no_break() {
  let (mut scheduler, clock) = start(Config::default());
  assert_eq!(
    scheduler.start_break(Module::Hydration, clock.moment),
    Err(ActionError::NoBreak)
  );
}

#[test]
fn a_disabled_module_can_still_take_a_break_and_stays_off() {
  let (mut scheduler, mut clock) = start(config_with(|config| config.movement.enabled = false));
  let effects = scheduler
    .start_break(Module::Movement, clock.moment)
    .unwrap();
  let id = presented(&effects).id;
  assert_eq!(state(&scheduler, Module::Movement), TimerState::Off);
  scheduler.skip(id, clock.advance(MINUTE)).unwrap();
  assert_eq!(state(&scheduler, Module::Movement), TimerState::Off);
}

#[test]
fn simultaneous_reminders_come_one_at_a_time() {
  let (mut scheduler, mut clock) = start(config_with(|config| {
    config.eye.interval_minutes = 60;
    config.hydration.interval_minutes = 60;
  }));
  let mut order = Vec::new();
  let mut moment = clock.advance(60 * MINUTE);
  for _ in Module::ALL {
    let effects = scheduler.tick(moment);
    let active = presented(&effects).clone();
    assert!(
      scheduler.tick(clock.moment).is_empty(),
      "only one at a time"
    );
    scheduler.complete(active.id, clock.moment).unwrap();
    assert!(
      scheduler.tick(clock.advance(GAP / 2)).is_empty(),
      "quiet gap"
    );
    order.push(active.module);
    moment = clock.advance(GAP / 2);
  }
  order.sort();
  assert_eq!(order, Module::ALL);
  assert!(scheduler.tick(moment).is_empty());
}

#[test]
fn starting_a_break_makes_another_reminder_wait() {
  let (mut scheduler, mut clock, eye) = with_eye_reminder();
  let effects = scheduler
    .start_break(Module::Movement, clock.moment)
    .unwrap();
  assert_eq!(effects[0], Effect::Withdrawn(eye));
  assert_eq!(state(&scheduler, Module::Eye), TimerState::Waiting);
  scheduler.tick(clock.advance(2 * MINUTE));
  let effects = scheduler.tick(clock.advance(GAP));
  assert_eq!(presented(&effects).module, Module::Eye);
}

#[test]
fn a_pause_freezes_the_countdowns() {
  let (mut scheduler, mut clock) = start(Config::default());
  scheduler.tick(clock.advance(5 * MINUTE));
  assert!(scheduler.pause(Some(60 * MINUTE), clock.moment).is_empty());
  assert_eq!(view(&scheduler, Module::Eye).left, Some(15 * MINUTE));
  assert_eq!(
    scheduler.paused_until(),
    Some(clock.moment.utc + 60 * MINUTE)
  );
  assert!(scheduler.tick(clock.advance(59 * MINUTE)).is_empty());
  assert!(scheduler.tick(clock.advance(MINUTE)).is_empty());
  assert!(!scheduler.is_paused());
  assert_eq!(
    view(&scheduler, Module::Eye).due_at,
    Some(clock.moment.utc + 15 * MINUTE)
  );
}

#[test]
fn pausing_hides_a_reminder_until_after_the_pause() {
  let (mut scheduler, mut clock, id) = with_eye_reminder();
  assert_eq!(scheduler.pause(None, clock.moment), [Effect::Withdrawn(id)]);
  assert!(scheduler.tick(clock.advance(600 * MINUTE)).is_empty());
  scheduler.resume(clock.moment);
  assert!(scheduler.tick(clock.moment).is_empty());
  let effects = scheduler.tick(clock.advance(GAP));
  assert_eq!(presented(&effects).module, Module::Eye);
}

#[test]
fn do_not_disturb_holds_one_reminder_back() {
  let (mut scheduler, mut clock) = start(config_with(|config| {
    config.hydration.enabled = false;
    config.movement.enabled = false;
  }));
  scheduler.set_quiet(true);
  // Three intervals go by; the reminder is owed once, not three times.
  for _ in 0..3 {
    assert!(scheduler.tick(clock.advance(20 * MINUTE)).is_empty());
  }
  assert_eq!(state(&scheduler, Module::Eye), TimerState::Waiting);
  assert_eq!(scheduler.time_to_next_event(clock.moment), None);
  scheduler.set_quiet(false);
  let id = presented(&scheduler.tick(clock.moment)).id;
  scheduler.complete(id, clock.moment).unwrap();
  assert!(scheduler.tick(clock.advance(GAP)).is_empty());
}

#[test]
fn a_long_suspension_counts_as_a_break_from_the_screen() {
  let (mut scheduler, mut clock) = start(Config::default());
  assert!(scheduler.tick(clock.sleep(8 * 60 * MINUTE)).is_empty());
  let restarted = Some(clock.moment.utc + 20 * MINUTE);
  assert_eq!(view(&scheduler, Module::Eye).due_at, restarted);
  assert_eq!(state(&scheduler, Module::Movement), TimerState::Counting);
  // Water is still owed: one reminder, after a moment to settle.
  assert_eq!(state(&scheduler, Module::Hydration), TimerState::Waiting);
  let effects = scheduler.tick(clock.advance(GAP));
  assert_eq!(presented(&effects).module, Module::Hydration);
}

#[test]
fn a_short_suspension_changes_nothing() {
  let (mut scheduler, mut clock) = start(Config::default());
  let due_at = view(&scheduler, Module::Eye).due_at;
  scheduler.tick(clock.sleep(4 * MINUTE));
  assert_eq!(view(&scheduler, Module::Eye).due_at, due_at);
}

#[test]
fn a_reminder_on_screen_expires_during_a_long_suspension() {
  let (mut scheduler, mut clock, id) = with_eye_reminder();
  let effects = scheduler.tick(clock.sleep(60 * MINUTE));
  assert_eq!(
    effects,
    [Effect::Resolved {
      id,
      module: Module::Eye,
      outcome: Outcome::Expired
    }]
  );
}

#[test]
fn a_wall_clock_change_moves_the_displayed_time_only() {
  let (mut scheduler, mut clock) = start(Config::default());
  clock.moment.utc += TimeDelta::hours(3);
  assert!(scheduler.tick(clock.moment).is_empty());
  assert_eq!(
    view(&scheduler, Module::Eye).due_at,
    Some(clock.moment.utc + 20 * MINUTE)
  );
  assert_eq!(
    scheduler.time_to_next_event(clock.moment),
    Some(20 * MINUTE)
  );
}

#[test]
fn clock_noise_does_not_change_the_published_times() {
  let (mut scheduler, mut clock) = start(Config::default());
  let due_at = view(&scheduler, Module::Eye).due_at;
  clock.moment.utc += TimeDelta::milliseconds(300);
  scheduler.tick(clock.moment);
  assert_eq!(view(&scheduler, Module::Eye).due_at, due_at);
}

#[test]
fn timers_continue_after_a_restart_of_the_service() {
  let (mut scheduler, mut clock) = start(Config::default());
  scheduler.tick(clock.advance(5 * MINUTE));
  let saved = scheduler.snapshot();
  let restarted = Scheduler::new(Config::default(), &saved, clock.advance(MINUTE));
  assert_eq!(
    view(&restarted, Module::Eye).due_at,
    Some(clock.moment.utc + 14 * MINUTE)
  );
}

#[test]
fn a_reminder_on_screen_is_still_owed_after_a_quick_restart() {
  let (scheduler, mut clock, _) = with_eye_reminder();
  let saved = scheduler.snapshot();
  let mut restarted = Scheduler::new(Config::default(), &saved, clock.advance(MINUTE));
  assert!(restarted.tick(clock.moment).is_empty());
  let effects = restarted.tick(clock.advance(GAP));
  assert_eq!(presented(&effects).module, Module::Eye);
}

#[test]
fn a_service_stopped_for_long_owes_only_water() {
  let (scheduler, mut clock) = start(Config::default());
  let saved = scheduler.snapshot();
  let restarted = Scheduler::new(Config::default(), &saved, clock.sleep(600 * MINUTE));
  assert_eq!(state(&restarted, Module::Eye), TimerState::Counting);
  assert_eq!(state(&restarted, Module::Movement), TimerState::Counting);
  assert_eq!(state(&restarted, Module::Hydration), TimerState::Waiting);
}

#[test]
fn a_pause_survives_a_restart_and_ends_on_time() {
  let (mut scheduler, mut clock) = start(Config::default());
  scheduler.pause(Some(60 * MINUTE), clock.moment);
  let saved = scheduler.snapshot();
  let restarted = Scheduler::new(Config::default(), &saved, clock.sleep(30 * MINUTE));
  assert_eq!(
    restarted.paused_until(),
    Some(clock.moment.utc + 30 * MINUTE)
  );
  assert_eq!(view(&restarted, Module::Eye).left, Some(20 * MINUTE));

  let restarted = Scheduler::new(Config::default(), &saved, clock.sleep(60 * MINUTE));
  assert!(!restarted.is_paused());
  assert_eq!(state(&restarted, Module::Eye), TimerState::Counting);
}

#[test]
fn drinking_answers_the_water_reminder_or_restarts_its_countdown() {
  let (mut scheduler, mut clock) = start(config_with(|config| {
    config.eye.enabled = false;
    config.movement.enabled = false;
  }));
  scheduler.tick(clock.advance(30 * MINUTE));
  assert!(scheduler.water_added(clock.moment).is_empty());
  let due_at = Some(clock.moment.utc + 45 * MINUTE);
  assert_eq!(view(&scheduler, Module::Hydration).due_at, due_at);

  scheduler.tick(clock.advance(45 * MINUTE));
  assert!(matches!(
    scheduler.water_added(clock.moment)[..],
    [Effect::Resolved {
      outcome: Outcome::Completed,
      ..
    }]
  ));
}

#[test]
fn new_settings_restart_only_the_module_they_change() {
  let (mut scheduler, mut clock) = start(Config::default());
  scheduler.tick(clock.advance(5 * MINUTE));
  let eye = view(&scheduler, Module::Eye).due_at;
  scheduler.set_config(
    config_with(|config| {
      config.movement.interval_minutes = 30;
      config.hydration.enabled = false;
    }),
    clock.moment,
  );
  assert_eq!(view(&scheduler, Module::Eye).due_at, eye);
  assert_eq!(
    view(&scheduler, Module::Movement).due_at,
    Some(clock.moment.utc + 30 * MINUTE)
  );
  assert_eq!(state(&scheduler, Module::Hydration), TimerState::Off);
}

#[test]
fn turning_a_module_off_removes_its_reminder() {
  let (mut scheduler, clock, id) = with_eye_reminder();
  let effects = scheduler.set_config(
    config_with(|config| config.eye.enabled = false),
    clock.moment,
  );
  assert_eq!(effects, [Effect::Withdrawn(id)]);
  assert_eq!(state(&scheduler, Module::Eye), TimerState::Off);
}

#[test]
fn a_module_turned_on_during_a_pause_waits_for_its_end() {
  let (mut scheduler, clock) = start(config_with(|config| config.eye.enabled = false));
  scheduler.pause(None, clock.moment);
  scheduler.set_config(Config::default(), clock.moment);
  assert_eq!(view(&scheduler, Module::Eye).left, Some(20 * MINUTE));
}

#[test]
fn immersive_delivery_opens_breaks_at_once_but_not_for_water() {
  let (mut scheduler, mut clock) = start(config_with(|config| {
    config.delivery = Delivery::Immersive;
  }));
  let effects = scheduler.tick(clock.advance(20 * MINUTE));
  let active = presented(&effects);
  assert_eq!((active.stage, active.is_manual), (Stage::Break, false));
  let id = active.id;
  scheduler.complete(id, clock.moment).unwrap();
  let mut water = None;
  for _ in 0..40 {
    let effects = scheduler.tick(clock.advance(MINUTE));
    if let [Effect::Present(active)] = &effects[..] {
      if active.module == Module::Hydration {
        water = Some(active.stage);
        break;
      }
      let id = active.id;
      scheduler.complete(id, clock.moment).unwrap();
    }
  }
  assert_eq!(water, Some(Stage::Reminder));
}
