//! The published status and the signals.

use crate::service::WellnessService;
use argvus_wellness_ipc::{Occurrence, Status, WellnessError};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;
use zbus::blocking::object_server::InterfaceRef;

/// How long a call waits for the first status of a service that just started.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct StatusBoard {
  status: Mutex<Option<Status>>,
  is_ready: Condvar,
  interface: OnceLock<InterfaceRef<WellnessService>>,
}

impl StatusBoard {
  /// Connects the board to the served object, so changes become signals.
  pub fn attach(&self, interface: InterfaceRef<WellnessService>) {
    // Called once at startup; a second call would change nothing.
    let _ = self.interface.set(interface);
  }

  pub fn snapshot(&self) -> Result<Status, WellnessError> {
    let (status, _) = self
      .is_ready
      .wait_timeout_while(self.lock(), STARTUP_TIMEOUT, |status| status.is_none())
      .unwrap_or_else(PoisonError::into_inner);
    status
      .clone()
      .ok_or_else(|| WellnessError::Failed("the service is still starting".to_owned()))
  }

  /// Publishes `status`, with a signal when it differs from the last one.
  pub fn publish(&self, status: Status) {
    {
      let mut published = self.lock();
      if published.as_ref() == Some(&status) {
        return;
      }
      *published = Some(status.clone());
      self.is_ready.notify_all();
    }
    // Emitted without the lock: a slow bus never blocks readers of the status.
    if let Some(interface) = self.interface.get() {
      let emitted = zbus::block_on(WellnessService::status_changed(
        interface.signal_emitter(),
        status,
      ));
      if let Err(error) = emitted {
        log::warn!("cannot emit StatusChanged: {error}");
      }
    }
  }

  pub fn announce(&self, occurrence: Occurrence) {
    if let Some(interface) = self.interface.get() {
      let emitted = zbus::block_on(WellnessService::reminder_due(
        interface.signal_emitter(),
        occurrence,
      ));
      if let Err(error) = emitted {
        log::warn!("cannot emit ReminderDue: {error}");
      }
    }
  }

  fn lock(&self) -> MutexGuard<'_, Option<Status>> {
    self.status.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
