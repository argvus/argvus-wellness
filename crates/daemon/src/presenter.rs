//! Puts an occurrence on screen: with the overlay process, or with a desktop
//! notification when that is the choice or the overlay cannot open.

use crate::controller::Command;
use crate::notifications::{self, Notification};
use crate::overlay;
use argvus_wellness_core::config::Config;
use argvus_wellness_core::model::{Delivery, Stage};
use argvus_wellness_core::scheduler::Active;
use std::sync::mpsc::Sender;
use uuid::Uuid;

pub struct Presenter {
  connection: zbus::blocking::Connection,
  commands: Sender<Command>,
  /// The occurrence the running overlay was started for. That process follows
  /// the status by itself, so only one ever runs.
  overlay: Option<Uuid>,
  /// The notification on screen and its occurrence.
  notification: Option<(u32, Uuid)>,
}

impl Presenter {
  pub fn new(connection: zbus::blocking::Connection, commands: Sender<Command>) -> Self {
    Self {
      connection,
      commands,
      overlay: None,
      notification: None,
    }
  }

  pub fn present(&mut self, active: &Active, config: &Config) {
    // Gentle reminders are notifications. A break needs a countdown.
    let wants_overlay = config.delivery != Delivery::Gentle || active.stage == Stage::Break;
    if wants_overlay {
      // The break started from a notification replaces it.
      self.dismiss(active.id);
      if self.overlay.is_some() || self.open_overlay(active.id) {
        return;
      }
    }
    self.notify(active, config.hydration.glass_ml, config.snooze_minutes);
  }

  fn open_overlay(&mut self, occurrence: Uuid) -> bool {
    match overlay::start(occurrence, self.commands.clone()) {
      Ok(()) => {
        self.overlay = Some(occurrence);
        true
      }
      Err(error) => {
        log::info!("no overlay, using a notification: {error}");
        false
      }
    }
  }

  fn notify(&self, active: &Active, glass_ml: u32, snooze_minutes: u32) {
    notifications::show(
      self.connection.clone(),
      Notification::new(active, glass_ml, snooze_minutes),
      self.commands.clone(),
    );
  }

  /// The overlay process ended. When it failed, or ended while another
  /// occurrence came up, the current one is shown again.
  pub fn overlay_exited(
    &mut self,
    occurrence: Uuid,
    is_success: bool,
    active: Option<&Active>,
    glass_ml: u32,
    snooze_minutes: u32,
  ) {
    self.overlay = None;
    let Some(active) = active else {
      return;
    };
    if is_success && active.id == occurrence {
      return;
    }
    if is_success && self.open_overlay(active.id) {
      return;
    }
    self.notify(active, glass_ml, snooze_minutes);
  }

  pub fn notified(&mut self, occurrence: Uuid, notification: u32, active: Option<&Active>) {
    if active.is_some_and(|active| active.id == occurrence) {
      self.notification = Some((notification, occurrence));
    } else {
      // Answered elsewhere while the notification was on its way.
      notifications::close(self.connection.clone(), notification);
    }
  }

  pub fn occurrence_of(&self, notification: u32) -> Option<Uuid> {
    self
      .notification
      .filter(|(id, _)| *id == notification)
      .map(|(_, occurrence)| occurrence)
  }

  /// Takes the notification of `occurrence` away. The overlay closes by
  /// itself when the status has no active occurrence.
  pub fn dismiss(&mut self, occurrence: Uuid) {
    if let Some((notification, _)) = self.notification.take_if(|(_, shown)| *shown == occurrence) {
      notifications::close(self.connection.clone(), notification);
    }
  }
}
