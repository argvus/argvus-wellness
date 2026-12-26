//! Reminders as desktop notifications (`org.freedesktop.Notifications`).
//!
//! The server may be slow or missing, so every call runs on its own thread
//! and reports back to the controller.

use crate::controller::{Command, NotificationAction};
use argvus_wellness_core::model::Stage;
use argvus_wellness_core::phrases;
use argvus_wellness_core::scheduler::Active;
use argvus_wellness_core::texts::Texts;
use argvus_wellness_core::{APPLICATION_ID, model::Module};
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::time::Duration;
use uuid::Uuid;
use zbus::blocking::{Connection, MessageIterator};
use zvariant::Value;

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

const ACTIONS: [(&str, NotificationAction); 4] = [
  ("break", NotificationAction::Break),
  ("done", NotificationAction::Done),
  ("snooze", NotificationAction::Snooze),
  ("skip", NotificationAction::Skip),
];

pub struct Notification {
  occurrence: Uuid,
  module: Module,
  stage: Stage,
  length: Duration,
  glass_ml: u32,
  snooze_minutes: u32,
}

impl Notification {
  pub fn new(active: &Active, glass_ml: u32, snooze_minutes: u32) -> Self {
    Self {
      occurrence: active.id,
      module: active.module,
      stage: active.stage,
      length: active.length,
      glass_ml,
      snooze_minutes,
    }
  }

  fn send(&self, connection: &Connection) -> zbus::Result<u32> {
    // Loaded each time, so a language change reaches the next reminder.
    let texts = Texts::load();
    let words = phrases::reminder(&texts, self.module, self.stage);
    let done = phrases::done(&texts, self.module, self.glass_ml);
    let snooze = phrases::snooze(&texts, self.snooze_minutes);
    let skip = texts.tr("action.skip");
    let start = texts.tr("action.start_break");
    let mut actions = Vec::new();
    if self.module.has_break() && self.stage == Stage::Reminder {
      actions.extend(["break", &start]);
    }
    actions.extend(["done", &done, "snooze", &snooze, "skip", &skip]);
    let hints = HashMap::from([("desktop-entry", Value::from(APPLICATION_ID))]);
    let lifetime = i32::try_from(self.length.as_millis()).unwrap_or(i32::MAX);
    let reply = connection.call_method(
      Some(SERVICE),
      PATH,
      Some(SERVICE),
      "Notify",
      &(
        "ARGVUS Wellness",
        0_u32,
        APPLICATION_ID,
        words.title,
        words.body,
        actions,
        hints,
        lifetime,
      ),
    )?;
    reply.body().deserialize()
  }
}

pub fn show(connection: Connection, notification: Notification, commands: Sender<Command>) {
  in_background(move || match notification.send(&connection) {
    Ok(id) => {
      // The controller is gone only when the service is exiting.
      let _ = commands.send(Command::Notified {
        occurrence: notification.occurrence,
        notification: id,
      });
    }
    Err(error) => log::warn!("cannot show a notification: {error}"),
  });
}

pub fn close(connection: Connection, notification: u32) {
  in_background(move || {
    let closed = connection.call_method(
      Some(SERVICE),
      PATH,
      Some(SERVICE),
      "CloseNotification",
      &(notification),
    );
    if let Err(error) = closed {
      log::debug!("cannot close a notification: {error}");
    }
  });
}

fn in_background(work: impl FnOnce() + Send + 'static) {
  let spawned = std::thread::Builder::new()
    .name("notification".to_owned())
    .spawn(work);
  if let Err(error) = spawned {
    log::warn!("cannot start a thread: {error}");
  }
}

/// Forwards the buttons pressed in notifications. The IDs of other
/// applications arrive too; the controller ignores them.
pub fn watch_actions(connection: Connection, commands: Sender<Command>) -> std::io::Result<()> {
  std::thread::Builder::new()
    .name("notification-actions".to_owned())
    .spawn(move || {
      if let Err(error) = forward_actions(&connection, &commands) {
        log::warn!("notification actions do not work: {error}");
      }
    })
    .map(drop)
}

fn forward_actions(connection: &Connection, commands: &Sender<Command>) -> zbus::Result<()> {
  let rule = zbus::MatchRule::builder()
    .msg_type(zbus::message::Type::Signal)
    .interface(SERVICE)?
    .member("ActionInvoked")?
    .path(PATH)?
    .build();
  for message in MessageIterator::for_match_rule(rule, connection, None)? {
    let message = message?;
    let body = message.body();
    let Ok((notification, key)) = body.deserialize::<(u32, &str)>() else {
      continue;
    };
    let action = ACTIONS
      .iter()
      .find(|(name, _)| *name == key)
      .map(|(_, action)| *action);
    if let Some(action) = action
      && commands
        .send(Command::NotificationAction {
          notification,
          action,
        })
        .is_err()
    {
      break;
    }
  }
  Ok(())
}
