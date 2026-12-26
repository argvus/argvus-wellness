//! The indicator of the ARGVUS taskbar: one JSON line with `text`, `tooltip`
//! and `class`, like the other taskbar modules.

use crate::commands::{Failure, print_json};
use argvus_wellness_client::{ClientError, ServiceClient, format};
use argvus_wellness_core::model::TimerState;
use argvus_wellness_core::phrases;
use argvus_wellness_core::texts::Texts;
use argvus_wellness_ipc::Status;
use serde::Serialize;
use std::sync::mpsc::{self, Sender};

/// Nerd Fonts: nf-md-heart-pulse.
const ICON: &str = "\u{f05f6}";

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Indicator {
  text: &'static str,
  tooltip: String,
  /// `reminder` while one is on screen, `paused`, `stopped` or `running`.
  class: &'static str,
}

enum Event {
  Owner(bool),
  Status(Box<Status>),
}

pub fn print(texts: &Texts) -> Result<(), Failure> {
  let status = if ServiceClient::is_running()? {
    Some(ServiceClient::connect()?.status()?)
  } else {
    None
  };
  print_json(&render(texts, status.as_ref()), false)
}

/// Prints the indicator now and whenever it changes, also while the service
/// stops and starts. Never starts the service.
pub fn follow(texts: &Texts) -> Result<(), Failure> {
  let service = ServiceClient::connect()?;
  let (sender, events) = mpsc::channel();
  spawn(sender.clone(), |service, events| {
    service.watch_owner(|is_running| events.send(Event::Owner(is_running)).is_ok())
  });
  let initial = sender.clone();
  spawn(sender, |service, events| {
    service.watch_changes(|status| events.send(Event::Status(Box::new(status))).is_ok())
  });
  // The watchers report changes only.
  let _ = initial.send(Event::Owner(ServiceClient::is_running()?));
  drop(initial);
  let mut shown = None;
  for event in events {
    let status = match event {
      Event::Owner(false) => None,
      Event::Owner(true) => Some(service.status()?),
      Event::Status(status) => Some(*status),
    };
    let indicator = render(texts, status.as_ref());
    if shown.as_ref() != Some(&indicator) {
      print_json(&indicator, false)?;
      shown = Some(indicator);
    }
  }
  Ok(())
}

/// Runs a watcher until the bus closes or the receiver is gone.
fn spawn(
  events: Sender<Event>,
  watch: impl FnOnce(&ServiceClient, &Sender<Event>) -> Result<(), ClientError> + Send + 'static,
) {
  std::thread::spawn(move || {
    let watched = ServiceClient::connect().and_then(|service| watch(&service, &events));
    if let Err(error) = watched {
      log::warn!("taskbar watcher: {error}");
    }
  });
}

fn render(texts: &Texts, status: Option<&Status>) -> Indicator {
  let mut lines = vec![texts.tr("app.name")];
  let class = match status {
    None => "stopped",
    Some(status) if status.active().is_some() => "reminder",
    Some(status) if status.is_paused => "paused",
    Some(_) => "running",
  };
  match status {
    Some(status) => {
      if let Some(active) = status.active() {
        lines.push(phrases::reminder(texts, active.module, active.stage).title);
      } else if status.is_paused {
        lines.push(format::service(texts, Some(status)));
      } else if let Some(next) = next_reminder(texts, status) {
        lines.push(next);
      }
      lines.push(format!(
        "{}: {}",
        texts.tr("water.today"),
        format::water(texts, status)
      ));
    }
    None => lines.push(format::service(texts, None)),
  }
  Indicator {
    text: ICON,
    tooltip: lines.join("\n"),
    class,
  }
}

/// The module that is due first and at what time. A clock time stays true
/// without printing again, unlike a countdown.
fn next_reminder(texts: &Texts, status: &Status) -> Option<String> {
  let next = status
    .modules
    .iter()
    .filter(|module| module.state == TimerState::Counting)
    .min_by_key(|module| module.due_unix_ms)?;
  Some(format!(
    "{} · {}",
    texts.tr(format::module_key(next.module)),
    format::clock_time(next.due_unix_ms)
  ))
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_wellness_core::model::{Delivery, Module};
  use argvus_wellness_ipc::{ModuleStatus, Problem};

  fn status() -> Status {
    let module = |module, due_unix_ms, state| ModuleStatus {
      module,
      state,
      due_unix_ms,
      left_ms: 0,
      completed_today: 0,
    };
    Status {
      is_paused: false,
      paused_until_unix_ms: 0,
      is_quiet: false,
      delivery: Delivery::Overlay,
      modules: vec![
        module(Module::Eye, 0, TimerState::Off),
        module(Module::Hydration, 9_000_000, TimerState::Counting),
        module(Module::Movement, 6_000_000, TimerState::Counting),
      ],
      active: Vec::new(),
      water_today_ml: 250,
      water_goal_ml: 0,
      glass_ml: 250,
      snooze_minutes: 5,
      config_revision: 0,
      water_revision: 0,
      problem: Problem::None,
      problem_detail: String::new(),
    }
  }

  #[test]
  fn the_tooltip_names_the_module_due_first_and_ignores_disabled_ones() {
    let texts = Texts::load();
    let indicator = render(&texts, Some(&status()));
    assert_eq!(indicator.class, "running");
    let expected = texts.tr(format::module_key(Module::Movement));
    let line = indicator.tooltip.lines().nth(1).unwrap();
    assert!(line.starts_with(&expected), "{line}");
    assert_eq!(indicator.tooltip.lines().count(), 3);
  }

  #[test]
  fn a_pause_and_a_stopped_service_keep_the_icon_with_their_own_class() {
    let texts = Texts::load();
    let paused = Status {
      is_paused: true,
      ..status()
    };
    assert_eq!(render(&texts, Some(&paused)).class, "paused");
    let stopped = render(&texts, None);
    assert_eq!((stopped.text, stopped.class), (ICON, "stopped"));
  }
}
