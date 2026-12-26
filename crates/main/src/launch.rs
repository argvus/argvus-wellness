//! Opens the window or the terminal interface, one of each at a time.

use argvus_wellness_core::texts::Texts;
use std::io::IsTerminal;
use std::process::ExitCode;

/// Window class of the terminal that hosts the TUI when it starts outside one.
/// The desktop entry's TUI action uses the same class.
const TUI_WINDOW_CLASS: &str = "argvus-wellness-tui";

pub fn has_display() -> bool {
  ["WAYLAND_DISPLAY", "DISPLAY"]
    .iter()
    .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

#[cfg(feature = "gui")]
pub fn gui() -> ExitCode {
  // One window: an open one is focused, and Hyprland switches to its workspace.
  if argvus_single_instance::focus_existing(argvus_single_instance::Target::Class(
    argvus_wellness_core::APPLICATION_ID,
  )) {
    return ExitCode::SUCCESS;
  }
  argvus_wellness_gtk::run()
}

/// Built without the window, only the terminal interface exists.
#[cfg(not(feature = "gui"))]
pub fn gui() -> ExitCode {
  tui()
}

pub fn tui() -> ExitCode {
  let texts = Texts::load();
  if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
    return match argvus_wellness_tui::run() {
      Ok(()) => ExitCode::SUCCESS,
      Err(error) => fail(&texts.tr("error.terminal"), &error.to_string()),
    };
  }
  // Started from a menu or a key binding: open a terminal window through the
  // ARGVUS terminal wrapper, which picks the configured terminal backend.
  let Ok(executable) = std::env::current_exe() else {
    return fail(&texts.tr("error.tui_needs_terminal"), "");
  };
  let mut command = std::process::Command::new("argvus");
  command
    .args([
      "tui-terminal",
      "--class",
      TUI_WINDOW_CLASS,
      "--title",
      "ARGVUS Wellness",
      "--profile",
      "tui-app",
      "--",
    ])
    .arg(executable)
    .arg("--tui");
  match argvus_single_instance::spawn_once(
    "wellness-tui",
    argvus_single_instance::Target::Class(TUI_WINDOW_CLASS),
    &mut command,
  ) {
    Ok(argvus_single_instance::Spawned::Started(Some(status))) if !status.success() => {
      ExitCode::FAILURE
    }
    Ok(_) => ExitCode::SUCCESS,
    Err(error) => fail(&texts.tr("error.tui_needs_terminal"), &error.to_string()),
  }
}

fn fail(message: &str, detail: &str) -> ExitCode {
  report(message, detail);
  ExitCode::FAILURE
}

/// Tells about a failure on stderr; stdout only carries results.
pub fn report(message: &str, detail: &str) {
  eprintln!("argvus-wellness: {message}");
  if !detail.is_empty() {
    eprintln!("  {detail}");
  }
}
