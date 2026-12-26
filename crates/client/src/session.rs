//! What an interface knows about the service, updated by the client events.

use crate::worker::{AutostartState, ClientEvent, ClientRequest};
use argvus_wellness_core::config::Config;
use argvus_wellness_ipc::{Problem, Status, WaterEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
  /// Key of a translated message.
  Info(&'static str),
  Error(&'static str),
}

#[derive(Debug, Default)]
pub struct Session {
  pub status: Option<Status>,
  /// The settings in force.
  pub config: Option<Config>,
  /// The water entries of today, oldest first.
  pub water: Vec<WaterEntry>,
  pub autostart: AutostartState,
  failure: Option<&'static str>,
}

impl Session {
  pub fn apply(&mut self, event: ClientEvent) {
    match event {
      ClientEvent::Status(status) => {
        self.status = Some(*status);
        if self.failure == Some("error.unavailable") {
          self.failure = None;
        }
      }
      ClientEvent::Config(config) => self.config = Some(config),
      ClientEvent::Water(entries) => self.water = entries,
      ClientEvent::Autostart(state) => self.autostart = state,
      ClientEvent::Stopped => self.status = None,
      // A background refresh must not hide why an action failed.
      ClientEvent::Done(ClientRequest::Refresh | ClientRequest::ReadAutostart) => {}
      ClientEvent::Done(_) => self.failure = None,
      ClientEvent::Failed { message_key, .. } => self.failure = Some(message_key),
    }
  }

  pub fn is_connected(&self) -> bool {
    self.status.is_some()
  }

  /// What to tell the user now, the most urgent first.
  pub fn notice(&self) -> Option<Notice> {
    if let Some(key) = self.failure {
      return Some(Notice::Error(key));
    }
    match self.status.as_ref()?.problem {
      Problem::Configuration => Some(Notice::Error("problem.configuration")),
      Problem::History => Some(Notice::Error("problem.history")),
      Problem::None => self
        .autostart
        .should_offer
        .then_some(Notice::Info("autostart.offer")),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_failure_stays_until_an_action_succeeds() {
    let mut session = Session::default();
    session.apply(ClientEvent::Failed {
      request: ClientRequest::Resume,
      message_key: "error.failed",
    });
    session.apply(ClientEvent::Done(ClientRequest::Refresh));
    assert_eq!(session.notice(), Some(Notice::Error("error.failed")));
    session.apply(ClientEvent::Done(ClientRequest::Resume));
    assert_eq!(session.notice(), None);
  }
}
