//! The user's settings, in `config.toml`.
//!
//! The service is the only writer. Every key is optional and falls back to its
//! default. The defaults are ordinary starting points, not medical advice.

use crate::atomic;
use crate::model::{Delivery, Module};
use serde::{Deserialize, Serialize};
use std::io;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::time::Duration;
use zvariant::Type;

pub const INTERVAL_MINUTES: RangeInclusive<u32> = 1..=480;
pub const BREAK_SECONDS: RangeInclusive<u32> = 5..=3600;
pub const SNOOZE_MINUTES: RangeInclusive<u32> = 1..=120;
pub const GLASS_ML: RangeInclusive<u32> = 10..=5000;
/// 0 means that the user set no goal.
pub const GOAL_ML: RangeInclusive<u32> = 0..=20_000;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
  #[error("cannot {operation} {}: {source}", path.display())]
  Io {
    operation: &'static str,
    path: PathBuf,
    source: io::Error,
  },
  #[error("{} is not a valid configuration file: {detail}", path.display())]
  Malformed { path: PathBuf, detail: String },
  #[error(transparent)]
  OutOfRange(#[from] OutOfRange),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{key} is {value}, outside {minimum} to {maximum}")]
pub struct OutOfRange {
  key: &'static str,
  value: u32,
  minimum: u32,
  maximum: u32,
}

/// Eye Care and Movement: a reminder with a timed break.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct BreakConfig {
  pub enabled: bool,
  pub interval_minutes: u32,
  pub break_seconds: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct HydrationConfig {
  pub enabled: bool,
  pub interval_minutes: u32,
  /// Amount recorded when the reminder is answered with Done.
  pub glass_ml: u32,
  /// Daily goal chosen by the user; 0 for none.
  pub goal_ml: u32,
}

impl Default for HydrationConfig {
  fn default() -> Self {
    Self {
      enabled: true,
      interval_minutes: 45,
      glass_ml: 250,
      goal_ml: 0,
    }
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct Config {
  pub delivery: Delivery,
  pub snooze_minutes: u32,
  /// Hold reminders back while the notification service is paused.
  pub respect_do_not_disturb: bool,
  #[serde(deserialize_with = "eye_with_defaults")]
  pub eye: BreakConfig,
  pub hydration: HydrationConfig,
  #[serde(deserialize_with = "movement_with_defaults")]
  pub movement: BreakConfig,
}

const EYE: BreakConfig = BreakConfig {
  enabled: true,
  interval_minutes: 20,
  break_seconds: 20,
};

const MOVEMENT: BreakConfig = BreakConfig {
  enabled: true,
  interval_minutes: 60,
  break_seconds: 120,
};

impl Default for Config {
  fn default() -> Self {
    Self {
      delivery: Delivery::default(),
      snooze_minutes: 5,
      respect_do_not_disturb: true,
      eye: EYE,
      hydration: HydrationConfig::default(),
      movement: MOVEMENT,
    }
  }
}

impl Config {
  /// Reads `path`; a missing file gives the defaults.
  pub fn load(path: &Path) -> Result<Self, ConfigError> {
    let text = match std::fs::read_to_string(path) {
      Ok(text) => text,
      Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
      Err(source) => {
        return Err(ConfigError::Io {
          operation: "read",
          path: path.to_owned(),
          source,
        });
      }
    };
    let config: Self = toml::from_str(&text).map_err(|error| ConfigError::Malformed {
      path: path.to_owned(),
      detail: error.message().to_owned(),
    })?;
    config.validate()?;
    Ok(config)
  }

  pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
    self.validate()?;
    let text = toml::to_string(self).map_err(|error| ConfigError::Malformed {
      path: path.to_owned(),
      detail: error.to_string(),
    })?;
    atomic::write(path, text.as_bytes()).map_err(|source| ConfigError::Io {
      operation: "write",
      path: path.to_owned(),
      source,
    })
  }

  pub fn validate(&self) -> Result<(), OutOfRange> {
    let checks = [
      ("snooze_minutes", self.snooze_minutes, SNOOZE_MINUTES),
      (
        "eye.interval_minutes",
        self.eye.interval_minutes,
        INTERVAL_MINUTES,
      ),
      ("eye.break_seconds", self.eye.break_seconds, BREAK_SECONDS),
      (
        "hydration.interval_minutes",
        self.hydration.interval_minutes,
        INTERVAL_MINUTES,
      ),
      ("hydration.glass_ml", self.hydration.glass_ml, GLASS_ML),
      ("hydration.goal_ml", self.hydration.goal_ml, GOAL_ML),
      (
        "movement.interval_minutes",
        self.movement.interval_minutes,
        INTERVAL_MINUTES,
      ),
      (
        "movement.break_seconds",
        self.movement.break_seconds,
        BREAK_SECONDS,
      ),
    ];
    for (key, value, range) in checks {
      if !range.contains(&value) {
        return Err(OutOfRange {
          key,
          value,
          minimum: *range.start(),
          maximum: *range.end(),
        });
      }
    }
    Ok(())
  }

  pub fn is_enabled(&self, module: Module) -> bool {
    match module {
      Module::Eye => self.eye.enabled,
      Module::Hydration => self.hydration.enabled,
      Module::Movement => self.movement.enabled,
    }
  }

  pub fn interval(&self, module: Module) -> Duration {
    let minutes = match module {
      Module::Eye => self.eye.interval_minutes,
      Module::Hydration => self.hydration.interval_minutes,
      Module::Movement => self.movement.interval_minutes,
    };
    Duration::from_secs(u64::from(minutes) * 60)
  }

  /// Length of the break of `module`; `None` when it has no break.
  pub fn break_length(&self, module: Module) -> Option<Duration> {
    let seconds = match module {
      Module::Eye => self.eye.break_seconds,
      Module::Hydration => return None,
      Module::Movement => self.movement.break_seconds,
    };
    Some(Duration::from_secs(u64::from(seconds)))
  }

  pub fn snooze(&self) -> Duration {
    Duration::from_secs(u64::from(self.snooze_minutes) * 60)
  }
}

/// A `[eye]` or `[movement]` table as written, with every key optional: the
/// two modules share the type but not the defaults.
#[derive(Deserialize)]
struct PartialBreak {
  enabled: Option<bool>,
  interval_minutes: Option<u32>,
  break_seconds: Option<u32>,
}

impl PartialBreak {
  fn or(self, defaults: BreakConfig) -> BreakConfig {
    BreakConfig {
      enabled: self.enabled.unwrap_or(defaults.enabled),
      interval_minutes: self.interval_minutes.unwrap_or(defaults.interval_minutes),
      break_seconds: self.break_seconds.unwrap_or(defaults.break_seconds),
    }
  }
}

fn break_with_defaults<'de, D: serde::Deserializer<'de>>(
  deserializer: D,
  defaults: BreakConfig,
) -> Result<BreakConfig, D::Error> {
  // D-Bus carries the complete structure and has no optional values.
  if deserializer.is_human_readable() {
    PartialBreak::deserialize(deserializer).map(|table| table.or(defaults))
  } else {
    BreakConfig::deserialize(deserializer)
  }
}

fn eye_with_defaults<'de, D: serde::Deserializer<'de>>(
  deserializer: D,
) -> Result<BreakConfig, D::Error> {
  break_with_defaults(deserializer, EYE)
}

fn movement_with_defaults<'de, D: serde::Deserializer<'de>>(
  deserializer: D,
) -> Result<BreakConfig, D::Error> {
  break_with_defaults(deserializer, MOVEMENT)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn load(text: &str) -> Result<Config, ConfigError> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("config.toml");
    std::fs::write(&path, text).unwrap();
    Config::load(&path)
  }

  #[test]
  fn a_missing_file_gives_valid_defaults() {
    let directory = tempfile::tempdir().unwrap();
    let config = Config::load(&directory.path().join("config.toml")).unwrap();
    assert_eq!(config, Config::default());
    config.validate().unwrap();
  }

  #[test]
  fn saved_settings_load_back() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("nested/config.toml");
    let mut config = Config {
      delivery: Delivery::Immersive,
      ..Config::default()
    };
    config.hydration.goal_ml = 2000;
    config.movement.enabled = false;
    config.save(&path).unwrap();
    assert_eq!(Config::load(&path).unwrap(), config);
  }

  #[test]
  fn missing_keys_keep_the_defaults_of_their_module() {
    let config = load("[eye]\ninterval_minutes = 30\n[movement]\nenabled = false\n").unwrap();
    assert_eq!(config.eye.interval_minutes, 30);
    assert_eq!(config.eye.break_seconds, EYE.break_seconds);
    assert_eq!(config.movement.interval_minutes, MOVEMENT.interval_minutes);
    assert!(!config.movement.enabled);
  }

  #[test]
  fn malformed_and_out_of_range_files_are_errors() {
    assert!(matches!(
      load("delivery = 3"),
      Err(ConfigError::Malformed { .. })
    ));
    assert!(matches!(
      load("[hydration]\ninterval_minutes = 0\n"),
      Err(ConfigError::OutOfRange(_))
    ));
  }
}
