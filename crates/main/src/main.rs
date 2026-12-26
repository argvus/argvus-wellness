//! `argvus-wellness`: the window, the TUI and the command line of ARGVUS Wellness.

mod commands;
mod duration;
mod interface;
mod launch;
mod taskbar;

use argvus_wellness_core::model::Module;
use clap::{Parser, Subcommand, ValueEnum};
use std::process::ExitCode;
use std::time::Duration;

#[derive(Parser)]
#[command(
  name = "argvus-wellness",
  version,
  about = "Private, local reminders for eye breaks, water and movement",
  after_help = "Exit codes: 0 success, 1 failure, 2 wrong usage, 3 service not available, \
                4 nothing to act on."
)]
struct Cli {
  /// Open the GTK window. Without --gui or --tui, the interface chosen in
  /// the ARGVUS Control Center opens (the window by default).
  #[arg(long, conflicts_with = "tui")]
  gui: bool,
  /// Open the terminal interface.
  #[arg(long)]
  tui: bool,
  #[command(subcommand)]
  command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
  /// Show the timers and the water of today. Does not start the service.
  Status {
    /// Print the status as JSON.
    #[arg(long)]
    json: bool,
    /// Print the icon, tooltip and class of the ARGVUS taskbar indicator as JSON.
    #[arg(long, conflicts_with = "json")]
    taskbar: bool,
    /// Keep running and print the status again after every change.
    #[arg(long)]
    follow: bool,
  },
  /// Record and correct the water you drank.
  Hydration {
    #[command(subcommand)]
    command: HydrationCommand,
  },
  /// Take a break now.
  Break {
    #[command(subcommand)]
    command: BreakCommand,
  },
  /// Mark the reminder on screen as done. For water, records one glass.
  Done,
  /// Bring the reminder on screen back later.
  Snooze {
    /// Such as 5m or 1h30m. The default is the delay of the settings.
    #[arg(long, value_parser = duration::parse)]
    duration: Option<Duration>,
  },
  /// Skip the reminder on screen.
  Skip,
  /// Stop every reminder, until `resume` or for some time.
  Pause {
    /// Such as 30m or 2h.
    #[arg(long, value_parser = duration::parse)]
    duration: Option<Duration>,
    /// Pause, or continue when already paused. A stopped service only starts.
    #[arg(long, conflicts_with = "duration")]
    toggle: bool,
  },
  /// Continue after a pause.
  Resume,
  /// Show what was done.
  Stats {
    /// The current day, which is also the default.
    #[arg(long, conflicts_with = "day")]
    today: bool,
    /// Another day.
    #[arg(long, value_name = "YYYY-MM-DD")]
    day: Option<String>,
    /// Print the numbers as JSON.
    #[arg(long)]
    json: bool,
  },
  /// Print the completion script of a shell.
  Completions { shell: clap_complete::Shell },
}

#[derive(Subcommand)]
enum HydrationCommand {
  /// Record water; without an amount, one glass.
  Add {
    #[arg(value_name = "ML")]
    amount: Option<u32>,
  },
  /// List the entries of today.
  List {
    /// Print the entries as JSON.
    #[arg(long)]
    json: bool,
  },
  /// Change the amount of an entry.
  Edit {
    id: i64,
    #[arg(value_name = "ML")]
    amount: u32,
  },
  /// Remove an entry.
  Remove { id: i64 },
}

#[derive(Subcommand)]
enum BreakCommand {
  /// Start an eye or movement break.
  Start { kind: BreakKind },
}

#[derive(Clone, Copy, ValueEnum)]
enum BreakKind {
  Eye,
  Movement,
}

impl From<BreakKind> for Module {
  fn from(kind: BreakKind) -> Self {
    match kind {
      BreakKind::Eye => Self::Eye,
      BreakKind::Movement => Self::Movement,
    }
  }
}

fn main() -> ExitCode {
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
  let cli = Cli::parse();
  if let Some(command) = cli.command {
    return commands::run(command);
  }
  match interface::choose(interface::Request {
    gui: cli.gui,
    tui: cli.tui,
    has_display: launch::has_display(),
  }) {
    interface::Interface::Window => launch::gui(),
    interface::Interface::Terminal => launch::tui(),
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use clap::CommandFactory;

  #[test]
  fn the_command_line_is_consistent() {
    Cli::command().debug_assert();
  }
}
