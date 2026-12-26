//! D-Bus contract of ARGVUS Wellness.
//!
//! The service owns `org.argvus.Wellness1` on the session bus. The window, the
//! overlay, the TUI, the command line and any other client use the proxies
//! generated here, so the names and types live in one place. Instants are
//! absolute (milliseconds since the Unix epoch): clients draw the countdowns
//! and the service only signals real changes.

use argvus_wellness_core::config::Config;
use argvus_wellness_core::model::{Delivery, Module, Stage, TimerState};
use serde::{Deserialize, Serialize};
use zvariant::Type;

pub const BUS_NAME: &str = "org.argvus.Wellness1";
pub const OBJECT_PATH: &str = "/org/argvus/Wellness1";

/// The last problem of the service. Interfaces translate it; the detail is
/// technical text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum Problem {
  None,
  /// `config.toml` is not valid; the defaults are in use and the file is kept.
  Configuration,
  /// The history cannot be read or written; reminders still work.
  History,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ModuleStatus {
  pub module: Module,
  pub state: TimerState,
  /// When a counting timer ends; 0 in the other states.
  pub due_unix_ms: i64,
  /// What a held timer has left; 0 in the other states.
  pub left_ms: u64,
  pub completed_today: u32,
}

/// The reminder or break on screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Occurrence {
  pub id: String,
  pub module: Module,
  pub stage: Stage,
  /// Started by the user, who then expects it to take the keyboard.
  pub is_manual: bool,
  pub ends_unix_ms: i64,
  pub length_ms: u64,
}

/// Everything an interface shows about the service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Status {
  pub is_paused: bool,
  /// End of the pause; 0 when it lasts until resumed, or without a pause.
  pub paused_until_unix_ms: i64,
  /// Reminders are held back by do not disturb.
  pub is_quiet: bool,
  pub delivery: Delivery,
  pub modules: Vec<ModuleStatus>,
  /// Empty, or the one occurrence on screen (D-Bus has no optional values).
  pub active: Vec<Occurrence>,
  pub water_today_ml: u32,
  /// 0 when the user set no goal.
  pub water_goal_ml: u32,
  pub glass_ml: u32,
  pub snooze_minutes: u32,
  /// Changes with the settings; [`WellnessProxy::update_config`] wants it back.
  pub config_revision: u64,
  /// Changes with the water entries, whose amounts can move without the total.
  pub water_revision: u64,
  pub problem: Problem,
  pub problem_detail: String,
}

impl Status {
  pub fn active(&self) -> Option<&Occurrence> {
    self.active.first()
  }

  pub fn module(&self, module: Module) -> Option<&ModuleStatus> {
    self.modules.iter().find(|status| status.module == module)
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WaterEntry {
  pub id: i64,
  pub amount_ml: u32,
  pub at_unix_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ModuleSummary {
  pub module: Module,
  pub completed: u32,
  pub snoozed: u32,
  pub skipped: u32,
  pub expired: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DaySummary {
  /// `YYYY-MM-DD`, in local time.
  pub day: String,
  pub water_ml: u32,
  pub modules: Vec<ModuleSummary>,
}

/// Errors returned by the service.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.argvus.Wellness1.Error")]
pub enum WellnessError {
  #[zbus(error)]
  ZBus(zbus::Error),
  InvalidArgument(String),
  /// The settings changed since they were read; read them again.
  Conflict(String),
  /// Another interface answered first.
  AlreadyResolved(String),
  NotFound(String),
  Failed(String),
}

#[zbus::proxy(
  interface = "org.argvus.Wellness1",
  default_service = "org.argvus.Wellness1",
  default_path = "/org/argvus/Wellness1"
)]
pub trait Wellness {
  fn version(&self) -> Result<String, WellnessError>;

  fn status(&self) -> Result<Status, WellnessError>;

  /// The settings and their revision.
  fn get_config(&self) -> Result<(Config, u64), WellnessError>;

  /// Replaces the settings when `revision` is still the current one, and
  /// returns the new revision.
  fn update_config(&self, config: Config, revision: u64) -> Result<u64, WellnessError>;

  /// Starts a break now: `eye` or `movement`.
  fn start_break(&self, module: Module) -> Result<(), WellnessError>;

  /// Marks an occurrence as done. For water it also records one glass.
  fn complete(&self, id: &str) -> Result<(), WellnessError>;

  /// Brings the reminder back in `seconds`; 0 uses the configured delay.
  fn snooze(&self, id: &str, seconds: u32) -> Result<(), WellnessError>;

  fn skip(&self, id: &str) -> Result<(), WellnessError>;

  /// Holds every reminder for `seconds`; 0 until `resume`.
  fn pause(&self, seconds: u32) -> Result<(), WellnessError>;

  fn resume(&self) -> Result<(), WellnessError>;

  /// Records water and returns the ID of the entry.
  fn add_water(&self, amount_ml: u32) -> Result<i64, WellnessError>;

  fn edit_water(&self, id: i64, amount_ml: u32) -> Result<(), WellnessError>;

  fn remove_water(&self, id: i64) -> Result<(), WellnessError>;

  /// The entries of a day, `YYYY-MM-DD`; an empty text means today.
  fn water_entries(&self, day: &str) -> Result<Vec<WaterEntry>, WellnessError>;

  /// The answers and the water of a day, `YYYY-MM-DD`; empty means today.
  fn day_summary(&self, day: &str) -> Result<DaySummary, WellnessError>;

  /// Removes the whole history. The settings stay.
  fn clear_data(&self) -> Result<(), WellnessError>;

  #[zbus(signal)]
  fn status_changed(&self, status: Status) -> zbus::Result<()>;

  /// A reminder or a break came on screen.
  #[zbus(signal)]
  fn reminder_due(&self, occurrence: Occurrence) -> zbus::Result<()>;
}

#[cfg(test)]
mod tests {
  use super::*;
  use zvariant::serialized::Context;
  use zvariant::{LE, to_bytes};

  #[test]
  fn the_types_have_stable_signatures() {
    // Changing one breaks every client that is not rebuilt with the service.
    // All of them ship in this package; once another one exists, bump the
    // interface name instead.
    assert_eq!(
      Status::SIGNATURE.to_string(),
      "(bxbsa(ssxtu)a(sssbxt)uuuuttss)"
    );
    assert_eq!(Config::SIGNATURE.to_string(), "(sub(buu)(buuu)(buu))");
    assert_eq!(DaySummary::SIGNATURE.to_string(), "(sua(suuuu))");
  }

  #[test]
  fn settings_survive_the_bus() {
    let mut config = Config::default();
    config.eye.interval_minutes = 33;
    config.movement.enabled = false;
    let encoded = to_bytes(Context::new_dbus(LE, 0), &config).unwrap();
    let (decoded, _): (Config, _) = encoded.deserialize().unwrap();
    assert_eq!(decoded, config);
  }
}
