//! The timers kept between two runs of the service.
//!
//! Due times are stored as wall-clock instants, so the file only changes when
//! the schedule does and nothing has to be saved periodically.

use crate::atomic;
use crate::model::Module;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

const VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SavedTimer {
  DueAt(DateTime<Utc>),
  /// Frozen by a pause, with this much left.
  HeldMilliseconds(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SavedPause {
  UntilResumed,
  Until(DateTime<Utc>),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedTimers {
  version: u32,
  #[serde(default)]
  pub pause: Option<SavedPause>,
  #[serde(default)]
  pub modules: BTreeMap<Module, SavedTimer>,
}

impl SavedTimers {
  pub fn new(pause: Option<SavedPause>, modules: BTreeMap<Module, SavedTimer>) -> Self {
    Self {
      version: VERSION,
      pause,
      modules,
    }
  }

  /// The timers in `path`. A missing or unreadable file only restarts the
  /// countdowns, so it is logged and never stops the service.
  pub fn load(path: &Path) -> Self {
    let text = match std::fs::read_to_string(path) {
      Ok(text) => text,
      Err(error) => {
        if error.kind() != io::ErrorKind::NotFound {
          log::warn!("cannot read {}: {error}", path.display());
        }
        return Self::default();
      }
    };
    match serde_json::from_str::<Self>(&text) {
      Ok(saved) if saved.version == VERSION => saved,
      Ok(saved) => {
        log::warn!("{} has unknown version {}", path.display(), saved.version);
        Self::default()
      }
      Err(error) => {
        log::warn!("{} is damaged: {error}", path.display());
        Self::default()
      }
    }
  }

  pub fn save(&self, path: &Path) -> io::Result<()> {
    atomic::write(path, &serde_json::to_vec(self)?)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use chrono::SubsecRound;

  #[test]
  fn timers_round_trip_and_damage_gives_none() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("timers.json");
    let now = Utc::now().trunc_subsecs(3);
    let saved = SavedTimers::new(
      Some(SavedPause::Until(now)),
      BTreeMap::from([
        (Module::Eye, SavedTimer::DueAt(now)),
        (Module::Movement, SavedTimer::HeldMilliseconds(90_000)),
      ]),
    );
    saved.save(&path).unwrap();
    assert_eq!(SavedTimers::load(&path), saved);
    std::fs::write(&path, "{\"version\":").unwrap();
    assert_eq!(SavedTimers::load(&path), SavedTimers::default());
    std::fs::write(&path, "{\"version\":99}").unwrap();
    assert_eq!(SavedTimers::load(&path), SavedTimers::default());
  }
}
