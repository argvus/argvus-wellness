//! The editable settings: one list for the window and the TUI, so both offer
//! the same values and limits.

use argvus_wellness_core::config::{
  BREAK_SECONDS, Config, GLASS_ML, GOAL_ML, INTERVAL_MINUTES, SNOOZE_MINUTES,
};
use argvus_wellness_core::model::{Delivery, Module};
use std::ops::RangeInclusive;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
  Delivery,
  SnoozeMinutes,
  RespectDoNotDisturb,
  Enabled(Module),
  IntervalMinutes(Module),
  BreakSeconds(Module),
  GlassMl,
  GoalMl,
}

/// A number with its limits. The keys of both interfaces move it by `step`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Number {
  pub value: u32,
  pub range: RangeInclusive<u32>,
  pub step: u32,
  /// Key of the text with `{value}` and the unit.
  pub format_key: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
  Toggle(bool),
  Number(Number),
  Delivery(Delivery),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
  Down,
  Up,
}

/// What the user did to a setting. The worker applies it to the settings in
/// force then, so quick changes in a row, or in two windows, all count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
  Set(Value),
  Step(Direction),
}

impl Change {
  pub fn apply(&self, setting: Setting, config: &mut Config) {
    match self {
      Self::Set(value) => setting.set(config, value),
      Self::Step(direction) => setting.step(config, *direction),
    }
  }
}

impl Setting {
  pub const GENERAL: &[Self] = &[
    Self::Delivery,
    Self::SnoozeMinutes,
    Self::RespectDoNotDisturb,
  ];

  pub const fn of_module(module: Module) -> &'static [Self] {
    match module {
      Module::Eye => &[
        Self::Enabled(Module::Eye),
        Self::IntervalMinutes(Module::Eye),
        Self::BreakSeconds(Module::Eye),
      ],
      Module::Hydration => &[
        Self::Enabled(Module::Hydration),
        Self::IntervalMinutes(Module::Hydration),
        Self::GlassMl,
        Self::GoalMl,
      ],
      Module::Movement => &[
        Self::Enabled(Module::Movement),
        Self::IntervalMinutes(Module::Movement),
        Self::BreakSeconds(Module::Movement),
      ],
    }
  }

  pub const fn label_key(self) -> &'static str {
    match self {
      Self::Delivery => "setting.delivery",
      Self::SnoozeMinutes => "setting.snooze",
      Self::RespectDoNotDisturb => "setting.respect_dnd",
      Self::Enabled(_) => "status.reminders",
      Self::IntervalMinutes(_) => "setting.interval",
      Self::BreakSeconds(_) => "setting.break_length",
      Self::GlassMl => "setting.glass",
      Self::GoalMl => "setting.goal",
    }
  }

  pub fn value(self, config: &Config) -> Value {
    let number = |value, range, step, format_key| {
      Value::Number(Number {
        value,
        range,
        step,
        format_key,
      })
    };
    match self {
      Self::Delivery => Value::Delivery(config.delivery),
      Self::RespectDoNotDisturb => Value::Toggle(config.respect_do_not_disturb),
      Self::Enabled(module) => Value::Toggle(config.is_enabled(module)),
      Self::SnoozeMinutes => number(config.snooze_minutes, SNOOZE_MINUTES, 1, "unit.minutes"),
      Self::IntervalMinutes(module) => {
        let value = match module {
          Module::Eye => config.eye.interval_minutes,
          Module::Hydration => config.hydration.interval_minutes,
          Module::Movement => config.movement.interval_minutes,
        };
        number(value, INTERVAL_MINUTES, 5, "unit.minutes")
      }
      Self::BreakSeconds(module) => {
        let value = config.break_length(module).map_or(0, |length| {
          u32::try_from(length.as_secs()).unwrap_or(u32::MAX)
        });
        number(value, BREAK_SECONDS, 5, "unit.seconds")
      }
      Self::GlassMl => number(config.hydration.glass_ml, GLASS_ML, 10, "unit.millilitres"),
      Self::GoalMl => number(config.hydration.goal_ml, GOAL_ML, 100, "unit.millilitres"),
    }
  }

  /// Stores `value`. A value of another kind, or for a module without that
  /// setting, changes nothing.
  fn set(self, config: &mut Config, value: &Value) {
    match (self, value) {
      (Self::Delivery, Value::Delivery(delivery)) => config.delivery = *delivery,
      (Self::RespectDoNotDisturb, Value::Toggle(is_on)) => config.respect_do_not_disturb = *is_on,
      (Self::Enabled(module), Value::Toggle(is_on)) => {
        *match module {
          Module::Eye => &mut config.eye.enabled,
          Module::Hydration => &mut config.hydration.enabled,
          Module::Movement => &mut config.movement.enabled,
        } = *is_on;
      }
      (_, Value::Number(number)) => {
        let target = match self {
          Self::SnoozeMinutes => &mut config.snooze_minutes,
          Self::IntervalMinutes(Module::Eye) => &mut config.eye.interval_minutes,
          Self::IntervalMinutes(Module::Hydration) => &mut config.hydration.interval_minutes,
          Self::IntervalMinutes(Module::Movement) => &mut config.movement.interval_minutes,
          Self::BreakSeconds(Module::Eye) => &mut config.eye.break_seconds,
          Self::BreakSeconds(Module::Movement) => &mut config.movement.break_seconds,
          Self::GlassMl => &mut config.hydration.glass_ml,
          Self::GoalMl => &mut config.hydration.goal_ml,
          _ => return,
        };
        *target = number
          .value
          .clamp(*number.range.start(), *number.range.end());
      }
      _ => {}
    }
  }

  /// The next value in `direction`: switches flip, choices go around, and
  /// numbers move to the next multiple of their step within the limits.
  fn step(self, config: &mut Config, direction: Direction) {
    let next = match self.value(config) {
      Value::Toggle(is_on) => Value::Toggle(!is_on),
      Value::Delivery(delivery) => {
        let count = Delivery::ALL.len();
        let index = Delivery::ALL
          .iter()
          .position(|candidate| *candidate == delivery)
          .unwrap_or(0);
        let offset = match direction {
          Direction::Up => 1,
          Direction::Down => count - 1,
        };
        Value::Delivery(Delivery::ALL[(index + offset) % count])
      }
      Value::Number(number) => {
        let step = number.step;
        let value = match direction {
          Direction::Up => (number.value / step + 1) * step,
          Direction::Down => (number.value.saturating_sub(1) / step) * step,
        };
        Value::Number(Number { value, ..number })
      }
    };
    self.set(config, &next);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn all() -> impl Iterator<Item = Setting> {
    Module::ALL
      .into_iter()
      .flat_map(|module| Setting::of_module(module).iter())
      .chain(Setting::GENERAL)
      .copied()
  }

  #[test]
  fn every_step_changes_one_setting_and_stays_valid() {
    for setting in all() {
      for direction in [Direction::Up, Direction::Down] {
        let mut config = Config::default();
        setting.step(&mut config, direction);
        // A goal of 0 has nothing below it.
        if (setting, direction) != (Setting::GoalMl, Direction::Down) {
          assert_ne!(config, Config::default(), "{setting:?} {direction:?}");
        }
        for _ in 0..600 {
          setting.step(&mut config, direction);
        }
        config.validate().unwrap();
      }
    }
  }

  #[test]
  fn numbers_move_along_multiples_of_their_step() {
    let mut config = Config::default();
    let setting = Setting::IntervalMinutes(Module::Eye);
    config.eye.interval_minutes = 5;
    setting.step(&mut config, Direction::Down);
    assert_eq!(config.eye.interval_minutes, 1);
    setting.step(&mut config, Direction::Up);
    assert_eq!(config.eye.interval_minutes, 5);
    setting.step(&mut config, Direction::Up);
    assert_eq!(config.eye.interval_minutes, 10);
  }
}
