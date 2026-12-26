//! "Start with the session": the systemd user unit of the service.

use argvus_wellness_core::SERVICE_UNIT;
use argvus_wellness_core::atomic;
use argvus_wellness_core::paths::Paths;
use std::process::Command;

#[derive(Debug, thiserror::Error)]
pub enum AutostartError {
  #[error("cannot run systemctl: {0}")]
  Spawn(std::io::Error),
  #[error("systemctl --user {action} {SERVICE_UNIT} failed: {output}")]
  Failed {
    action: &'static str,
    output: String,
  },
}

/// Reads and changes whether the service starts with the graphical session.
pub struct Autostart;

impl Autostart {
  /// `None` without systemd or without the installed unit: the service then
  /// runs on demand, through D-Bus activation.
  pub fn is_enabled() -> Option<bool> {
    let output = Command::new("systemctl")
      .args(["--user", "is-enabled", SERVICE_UNIT])
      .output()
      .ok()?;
    match String::from_utf8_lossy(&output.stdout).trim() {
      "enabled" | "enabled-runtime" => Some(true),
      "disabled" => Some(false),
      // "not-found", "masked" and the like are not ours to change.
      _ => None,
    }
  }

  pub fn set_enabled(is_enabled: bool) -> Result<(), AutostartError> {
    let action = if is_enabled { "enable" } else { "disable" };
    let output = Command::new("systemctl")
      .args(["--user", action, SERVICE_UNIT])
      .output()
      .map_err(AutostartError::Spawn)?;
    if output.status.success() {
      return Ok(());
    }
    Err(AutostartError::Failed {
      action,
      output: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    })
  }

  /// Whether the user was already asked, or chose in the settings.
  pub fn was_answered(paths: &Paths) -> bool {
    paths.autostart_answer_file().exists()
  }

  pub fn remember_answer(paths: &Paths) {
    if let Err(error) = atomic::write(&paths.autostart_answer_file(), b"") {
      log::warn!("cannot remember the autostart answer: {error}");
    }
  }
}
