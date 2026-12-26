//! The overlay process: started for a reminder, gone when it is answered.

use crate::controller::Command as ControllerCommand;
use std::env;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use uuid::Uuid;

/// Overrides the location of the executable, for tests.
const PATH_VARIABLE: &str = "ARGVUS_WELLNESS_OVERLAY";
const EXECUTABLE: &str = "argvus-wellness-overlay";

/// Starts the overlay and reports its end as `Command::OverlayExited`.
pub fn start(occurrence: Uuid, commands: Sender<ControllerCommand>) -> io::Result<()> {
  let has_display = ["WAYLAND_DISPLAY", "DISPLAY"]
    .iter()
    .any(|name| env::var_os(name).is_some_and(|value| !value.is_empty()));
  if !has_display {
    return Err(io::Error::other("there is no display"));
  }
  let mut child = Command::new(executable()?).stdin(Stdio::null()).spawn()?;
  std::thread::Builder::new()
    .name("overlay".to_owned())
    .spawn(move || {
      let is_success = match child.wait() {
        Ok(status) => status.success(),
        Err(error) => {
          log::warn!("cannot wait for the overlay: {error}");
          false
        }
      };
      // The controller is gone only when the service is exiting.
      let _ = commands.send(ControllerCommand::OverlayExited {
        occurrence,
        is_success,
      });
    })?;
  Ok(())
}

/// The package installs both private executables in the same directory.
fn executable() -> io::Result<PathBuf> {
  if let Some(path) = env::var_os(PATH_VARIABLE).filter(|path| !path.is_empty()) {
    return Ok(path.into());
  }
  Ok(env::current_exe()?.with_file_name(EXECUTABLE))
}
