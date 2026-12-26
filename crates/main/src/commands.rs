//! The subcommands: calls to the service, results on stdout and problems on
//! stderr.

use crate::launch::report;
use crate::taskbar;
use crate::{BreakCommand, Cli, Command, HydrationCommand};
use argvus_wellness_client::{ClientError, ServiceClient, format};
use argvus_wellness_core::phrases;
use argvus_wellness_core::texts::Texts;
use argvus_wellness_ipc::{DaySummary, Problem, Status, WellnessError};
use clap::CommandFactory;
use serde::Serialize;
use std::io::Write;
use std::process::ExitCode;
use std::time::Duration;

const FAILURE: u8 = 1;
const USAGE: u8 = 2;
const UNAVAILABLE: u8 = 3;
const NOT_APPLICABLE: u8 = 4;

pub enum Failure {
  Client(ClientError),
  /// `status` found no service, and starting it is not its job.
  NotRunning,
  /// No reminder is on screen.
  NoReminder,
  Output(std::io::Error),
}

impl From<ClientError> for Failure {
  fn from(error: ClientError) -> Self {
    Self::Client(error)
  }
}

impl From<std::io::Error> for Failure {
  fn from(error: std::io::Error) -> Self {
    Self::Output(error)
  }
}

pub fn run(command: Command) -> ExitCode {
  let texts = Texts::load();
  let failure = match execute(command, &texts) {
    Ok(()) => return ExitCode::SUCCESS,
    Err(failure) => failure,
  };
  let (key, detail, code) = match failure {
    // The reader of the pipe left, as `head` does.
    Failure::Output(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {
      return ExitCode::SUCCESS;
    }
    Failure::Output(error) => ("error.failed", error.to_string(), FAILURE),
    Failure::NotRunning => ("service.stopped", String::new(), UNAVAILABLE),
    Failure::NoReminder => ("cli.no_reminder", String::new(), NOT_APPLICABLE),
    Failure::Client(error) => (error.message_key(), error.to_string(), exit_code(&error)),
  };
  report(&texts.tr(key), &detail);
  ExitCode::from(code)
}

fn exit_code(error: &ClientError) -> u8 {
  match error {
    ClientError::Unavailable(_) => UNAVAILABLE,
    ClientError::Service(WellnessError::InvalidArgument(_)) => USAGE,
    ClientError::Service(WellnessError::AlreadyResolved(_) | WellnessError::NotFound(_)) => {
      NOT_APPLICABLE
    }
    ClientError::Service(_) => FAILURE,
  }
}

fn execute(command: Command, texts: &Texts) -> Result<(), Failure> {
  match command {
    Command::Completions { shell } => {
      let mut script = Vec::new();
      clap_complete::generate(shell, &mut Cli::command(), "argvus-wellness", &mut script);
      std::io::stdout().write_all(&script)?;
      return Ok(());
    }
    Command::Status {
      taskbar: true,
      follow,
      ..
    } => {
      return if follow {
        taskbar::follow(texts)
      } else {
        taskbar::print(texts)
      };
    }
    Command::Status { json, follow, .. } => return status(json, follow, texts),
    Command::Pause { toggle: true, .. } => return toggle_pause(),
    _ => {}
  }
  let service = ServiceClient::connect()?;
  match command {
    Command::Hydration { command } => return hydration(&service, command, texts),
    Command::Stats { day, json, .. } => {
      let summary = service.day_summary(&day.unwrap_or_default())?;
      return if json {
        print_json(&summary, true)
      } else {
        print_summary(&summary, texts)
      };
    }
    Command::Break {
      command: BreakCommand::Start { kind },
    } => service.start_break(kind.into())?,
    Command::Done => service.complete(&reminder(&service)?)?,
    Command::Skip => service.skip(&reminder(&service)?)?,
    Command::Snooze { duration } => service.snooze(&reminder(&service)?, seconds(duration))?,
    Command::Pause { duration, .. } => service.pause(seconds(duration))?,
    Command::Resume => service.resume()?,
    Command::Status { .. } | Command::Completions { .. } => {}
  }
  Ok(())
}

/// Pauses or continues. A service that was stopped is started with reminders
/// running, because the user asked for a change from "stopped".
fn toggle_pause() -> Result<(), Failure> {
  let was_running = ServiceClient::is_running()?;
  let service = ServiceClient::connect()?;
  if was_running && !service.status()?.is_paused {
    service.pause(0)?;
  } else {
    service.resume()?;
  }
  Ok(())
}

/// 0 stands for the default of the service.
fn seconds(duration: Option<Duration>) -> u32 {
  duration.map_or(0, |duration| {
    u32::try_from(duration.as_secs()).unwrap_or(u32::MAX)
  })
}

fn reminder(service: &ServiceClient) -> Result<String, Failure> {
  let status = service.status()?;
  let active = status.active().ok_or(Failure::NoReminder)?;
  Ok(active.id.clone())
}

fn hydration(
  service: &ServiceClient,
  command: HydrationCommand,
  texts: &Texts,
) -> Result<(), Failure> {
  match command {
    HydrationCommand::Add { amount } => {
      let amount = match amount {
        Some(amount) => amount,
        None => service.status()?.glass_ml,
      };
      service.add_water(amount)?;
    }
    HydrationCommand::Edit { id, amount } => service.edit_water(id, amount)?,
    HydrationCommand::Remove { id } => service.remove_water(id)?,
    HydrationCommand::List { json } => {
      let entries = service.water_entries("")?;
      if json {
        return print_json(&entries, true);
      }
      let mut output = std::io::stdout().lock();
      for entry in entries {
        writeln!(
          output,
          "{}  {}  {}",
          entry.id,
          format::water_entry_time(&entry),
          phrases::millilitres(texts, entry.amount_ml)
        )?;
      }
      return Ok(());
    }
  }
  writeln!(
    std::io::stdout(),
    "{}",
    format::water(texts, &service.status()?)
  )?;
  Ok(())
}

fn status(json: bool, follow: bool, texts: &Texts) -> Result<(), Failure> {
  if !ServiceClient::is_running()? {
    return Err(Failure::NotRunning);
  }
  let service = ServiceClient::connect()?;
  if !follow {
    let status = service.status()?;
    return if json {
      print_json(&status, true)
    } else {
      print_status(&status, texts)
    };
  }
  let mut result = Ok(());
  service.watch(|status| {
    result = if json {
      // One object per line, for programs that read a stream.
      print_json(&status, false)
    } else {
      print_status(&status, texts)
    };
    result.is_ok()
  })?;
  result
}

pub fn print_json(value: &impl Serialize, is_pretty: bool) -> Result<(), Failure> {
  let text = if is_pretty {
    serde_json::to_string_pretty(value)
  } else {
    serde_json::to_string(value)
  };
  writeln!(
    std::io::stdout(),
    "{}",
    text.map_err(std::io::Error::other)?
  )?;
  Ok(())
}

fn print_status(status: &Status, texts: &Texts) -> Result<(), Failure> {
  let mut rows = vec![(
    texts.tr("status.reminders"),
    format::service(texts, Some(status)),
  )];
  rows.extend(status.modules.iter().map(|module| {
    (
      texts.tr(format::module_key(module.module)),
      format::timer(texts, module),
    )
  }));
  rows.push((texts.tr("water.today"), format::water(texts, status)));
  if let Some(active) = status.active() {
    rows.push((
      texts.tr("status.now"),
      phrases::reminder(texts, active.module, active.stage).title,
    ));
  }
  print_rows(&rows)?;
  let problem = match status.problem {
    Problem::None => return Ok(()),
    Problem::Configuration => "problem.configuration",
    Problem::History => "problem.history",
  };
  eprintln!("{}\n  {}", texts.tr(problem), status.problem_detail);
  Ok(())
}

fn print_summary(summary: &DaySummary, texts: &Texts) -> Result<(), Failure> {
  let mut rows = vec![(
    summary.day.clone(),
    phrases::millilitres(texts, summary.water_ml),
  )];
  rows.extend(summary.modules.iter().map(|module| {
    let counts = texts.tr_args(
      "stats.counts",
      [
        ("completed", module.completed.to_string()),
        ("snoozed", module.snoozed.to_string()),
        ("skipped", module.skipped.to_string()),
        ("expired", module.expired.to_string()),
      ],
    );
    (texts.tr(format::module_key(module.module)), counts)
  }));
  print_rows(&rows)
}

fn print_rows(rows: &[(String, String)]) -> Result<(), Failure> {
  let width = rows
    .iter()
    .map(|(label, _)| label.chars().count())
    .max()
    .unwrap_or(0);
  let mut output = std::io::stdout().lock();
  for (label, value) in rows {
    writeln!(output, "{label:width$}  {value}")?;
  }
  Ok(())
}
