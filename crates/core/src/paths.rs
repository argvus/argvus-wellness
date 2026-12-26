//! Locations of ARGVUS Wellness, one subdirectory in each XDG base directory:
//!
//! ```text
//! $XDG_CONFIG_HOME/argvus/wellness/config.toml
//! $XDG_DATA_HOME/argvus/wellness/wellness.db
//! $XDG_STATE_HOME/argvus/wellness/timers.json
//! ```

use std::env;
use std::ffi::OsString;
use std::fs::DirBuilder;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

const SUBDIRECTORY: &str = "argvus/wellness";

/// Permission bits of the directories created for the user's data.
const PRIVATE_DIRECTORY_MODE: u32 = 0o700;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathsError {
  #[error("HOME is not set to an absolute path")]
  MissingHome,
}

/// Resolved locations for the current user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
  config: PathBuf,
  data: PathBuf,
  state: PathBuf,
}

impl Paths {
  pub fn from_environment() -> Result<Self, PathsError> {
    Self::resolve(|name| env::var_os(name))
  }

  /// Resolves the locations from `variable`. A relative XDG directory is
  /// ignored, as the XDG Base Directory specification requires.
  fn resolve(variable: impl Fn(&str) -> Option<OsString>) -> Result<Self, PathsError> {
    let absolute = |name: &str| {
      variable(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
    };
    let base = |name: &str, fallback: &str| {
      absolute(name)
        .or_else(|| absolute("HOME").map(|home| home.join(fallback)))
        .map(|directory| directory.join(SUBDIRECTORY))
        .ok_or(PathsError::MissingHome)
    };
    Ok(Self {
      config: base("XDG_CONFIG_HOME", ".config")?,
      data: base("XDG_DATA_HOME", ".local/share")?,
      state: base("XDG_STATE_HOME", ".local/state")?,
    })
  }

  /// All locations under one directory, for tests.
  pub fn at(root: &Path) -> Self {
    Self {
      config: root.join("config"),
      data: root.join("data"),
      state: root.join("state"),
    }
  }

  pub fn config_file(&self) -> PathBuf {
    self.config.join("config.toml")
  }

  pub fn database(&self) -> PathBuf {
    self.data.join("wellness.db")
  }

  pub fn timers_file(&self) -> PathBuf {
    self.state.join("timers.json")
  }

  /// Exists once the user answered whether the service starts with the session.
  pub fn autostart_answer_file(&self) -> PathBuf {
    self.state.join("autostart-answered")
  }
}

/// Creates `directory` and its missing parents with mode 0700.
pub fn create_private_dir(directory: &Path) -> io::Result<()> {
  DirBuilder::new()
    .recursive(true)
    .mode(PRIVATE_DIRECTORY_MODE)
    .create(directory)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn resolve(variables: &[(&str, &str)]) -> Result<Paths, PathsError> {
    Paths::resolve(|name| {
      variables
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| OsString::from(value))
    })
  }

  #[test]
  fn defaults_come_from_home() {
    let paths = resolve(&[("HOME", "/home/user")]).unwrap();
    assert_eq!(
      paths.config_file(),
      Path::new("/home/user/.config/argvus/wellness/config.toml")
    );
    assert_eq!(
      paths.database(),
      Path::new("/home/user/.local/share/argvus/wellness/wellness.db")
    );
    assert_eq!(
      paths.timers_file(),
      Path::new("/home/user/.local/state/argvus/wellness/timers.json")
    );
  }

  #[test]
  fn absolute_xdg_directories_win_and_relative_ones_are_ignored() {
    let paths = resolve(&[
      ("HOME", "/home/user"),
      ("XDG_CONFIG_HOME", "/xdg/config"),
      ("XDG_DATA_HOME", "relative"),
    ])
    .unwrap();
    assert_eq!(
      paths.config_file(),
      Path::new("/xdg/config/argvus/wellness/config.toml")
    );
    assert_eq!(
      paths.database(),
      Path::new("/home/user/.local/share/argvus/wellness/wellness.db")
    );
  }

  #[test]
  fn without_a_home_there_is_an_error() {
    assert_eq!(resolve(&[]), Err(PathsError::MissingHome));
  }
}
