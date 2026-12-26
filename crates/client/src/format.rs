//! Texts built from the state of the service, the same in every interface.

use crate::settings::{Setting, Value};
use argvus_time_core::duration::format_remaining;
use argvus_wellness_core::config::Config;
use argvus_wellness_core::model::{Delivery, Module, TimerState};
use argvus_wellness_core::phrases::millilitres;
use argvus_wellness_core::texts::Texts;
use argvus_wellness_ipc::{ModuleStatus, Status, WaterEntry};
use chrono::{DateTime, Local, Utc};
use std::time::Duration;

pub const fn module_key(module: Module) -> &'static str {
  match module {
    Module::Eye => "module.eye",
    Module::Hydration => "module.hydration",
    Module::Movement => "module.movement",
  }
}

/// What the module does, in one sentence.
pub const fn module_detail_key(module: Module) -> &'static str {
  match module {
    Module::Eye => "module.eye.detail",
    Module::Hydration => "module.hydration.detail",
    Module::Movement => "module.movement.detail",
  }
}

const fn delivery_key(delivery: Delivery) -> &'static str {
  match delivery {
    Delivery::Gentle => "delivery.gentle",
    Delivery::Overlay => "delivery.overlay",
    Delivery::Immersive => "delivery.immersive",
  }
}

pub fn delivery(texts: &Texts, value: Delivery) -> String {
  texts.tr(delivery_key(value))
}

/// Time from now to `unix_ms`; zero once it passed.
pub fn time_until(unix_ms: i64) -> Duration {
  let left = unix_ms.saturating_sub(Utc::now().timestamp_millis());
  Duration::from_millis(u64::try_from(left).unwrap_or(0))
}

pub fn countdown(left: Duration) -> String {
  format_remaining(left)
}

/// The countdown of a module, or why it is not counting.
pub fn timer(texts: &Texts, status: &ModuleStatus) -> String {
  match status.state {
    TimerState::Counting => countdown(time_until(status.due_unix_ms)),
    TimerState::Held => countdown(Duration::from_millis(status.left_ms)),
    TimerState::Off => texts.tr("timer.off"),
    TimerState::Waiting => texts.tr("timer.waiting"),
    TimerState::Active => texts.tr("timer.active"),
  }
}

/// Part of the interval that passed, from 0 to 1; `None` unless it counts.
pub fn timer_fraction(status: &ModuleStatus, config: &Config) -> Option<f64> {
  let left = match status.state {
    TimerState::Counting => time_until(status.due_unix_ms),
    TimerState::Held => Duration::from_millis(status.left_ms),
    TimerState::Off | TimerState::Waiting | TimerState::Active => return None,
  };
  let interval = config.interval(status.module);
  Some((1.0 - left.as_secs_f64() / interval.as_secs_f64()).clamp(0.0, 1.0))
}

/// `1200 / 2000 ml`, or only the total without a goal.
pub fn water(texts: &Texts, status: &Status) -> String {
  if status.water_goal_ml == 0 {
    return millilitres(texts, status.water_today_ml);
  }
  texts.tr_args(
    "water.of_goal",
    [
      ("value", status.water_today_ml.to_string()),
      ("goal", status.water_goal_ml.to_string()),
    ],
  )
}

/// Part of the goal reached, from 0 to 1; `None` without a goal.
pub fn water_fraction(status: &Status) -> Option<f64> {
  (status.water_goal_ml > 0)
    .then(|| (f64::from(status.water_today_ml) / f64::from(status.water_goal_ml)).min(1.0))
}

pub fn completed_today(texts: &Texts, status: &ModuleStatus) -> String {
  texts.tr_args(
    "overview.completed_today",
    [("count", status.completed_today.to_string())],
  )
}

/// Whether reminders run, are paused or are held back.
pub fn service(texts: &Texts, status: Option<&Status>) -> String {
  let Some(status) = status else {
    return texts.tr("service.stopped");
  };
  if !status.is_paused {
    return texts.tr("service.running");
  }
  if status.paused_until_unix_ms == 0 {
    return texts.tr("service.paused");
  }
  texts.tr_args(
    "service.paused_until",
    [("time", clock_time(status.paused_until_unix_ms))],
  )
}

pub fn do_not_disturb(texts: &Texts, status: &Status) -> String {
  texts.tr(if status.is_quiet { "dnd.on" } else { "dnd.off" })
}

pub fn water_entry_time(entry: &WaterEntry) -> String {
  clock_time(entry.at_unix_ms)
}

/// The local time of day, as `14:05`.
pub fn clock_time(unix_ms: i64) -> String {
  DateTime::from_timestamp_millis(unix_ms)
    .map(|instant| instant.with_timezone(&Local).format("%H:%M").to_string())
    .unwrap_or_default()
}

pub fn setting_value(texts: &Texts, setting: Setting, config: &Config) -> String {
  match setting.value(config) {
    Value::Toggle(is_on) => texts.tr(if is_on { "value.on" } else { "value.off" }),
    Value::Delivery(value) => delivery(texts, value),
    Value::Number(number) if setting == Setting::GoalMl && number.value == 0 => {
      texts.tr("value.no_goal")
    }
    Value::Number(number) => {
      texts.tr_args(number.format_key, [("value", number.value.to_string())])
    }
  }
}

/// The unit beside the number of a setting, or what 0 means for the goal.
pub fn setting_unit(texts: &Texts, setting: Setting, config: &Config) -> String {
  match setting.value(config) {
    Value::Number(number) if setting == Setting::GoalMl && number.value == 0 => {
      texts.tr("value.no_goal")
    }
    Value::Number(number) => texts
      .tr_args(number.format_key, [("value", String::new())])
      .trim()
      .to_owned(),
    Value::Toggle(_) | Value::Delivery(_) => String::new(),
  }
}
