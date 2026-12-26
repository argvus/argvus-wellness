//! Service calls off the interface thread.
//!
//! A D-Bus call can wait for the service to start, so neither the GTK main
//! loop nor the TUI event loop makes one. They send a [`ClientRequest`] and
//! read [`ClientEvent`]s back.

use crate::autostart::Autostart;
use crate::connection::{ClientError, ServiceClient};
use crate::settings::{Change, Setting};
use argvus_wellness_core::config::Config;
use argvus_wellness_core::model::Module;
use argvus_wellness_core::paths::Paths;
use argvus_wellness_ipc::{Status, WaterEntry, WellnessError};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

/// Wait before a broken signal subscription is made again.
const RETRY: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientRequest {
  /// Read the state again. Starts the service when it is stopped.
  Refresh,
  StartBreak(Module),
  Complete(String),
  Snooze(String),
  Skip(String),
  /// Seconds; 0 until resumed.
  Pause(u32),
  Resume,
  AddWater(u32),
  EditWater(i64, u32),
  RemoveWater(i64),
  ChangeSetting(Setting, Change),
  ClearData,
  ReadAutostart,
  SetAutostart(bool),
  /// "Not now" on the offer to start with the session.
  DeclineAutostart,
}

/// Whether the service starts with the session.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AutostartState {
  /// `None` when it cannot be changed here.
  pub is_enabled: Option<bool>,
  /// The user was never asked.
  pub should_offer: bool,
}

#[derive(Debug)]
pub enum ClientEvent {
  Status(Box<Status>),
  Config(Config),
  Water(Vec<WaterEntry>),
  Autostart(AutostartState),
  /// The service stopped.
  Stopped,
  Done(ClientRequest),
  Failed {
    request: ClientRequest,
    message_key: &'static str,
  },
}

/// Sends requests to the worker thread.
#[derive(Clone)]
pub struct ClientWorker {
  requests: Sender<ClientRequest>,
}

type Notify = Arc<dyn Fn() + Send + Sync>;

/// Queues events and wakes the interface.
#[derive(Clone)]
struct Events {
  sender: Sender<ClientEvent>,
  notify: Notify,
}

impl Events {
  /// `false` once the interface is gone.
  fn send(&self, event: ClientEvent) -> bool {
    let is_delivered = self.sender.send(event).is_ok();
    (self.notify)();
    is_delivered
  }
}

impl ClientWorker {
  /// Starts the worker and the signal watchers. `notify` runs after every
  /// queued event, so an interface can wake its loop.
  pub fn spawn(
    paths: Paths,
    notify: impl Fn() + Send + Sync + 'static,
  ) -> std::io::Result<(Self, Receiver<ClientEvent>)> {
    let (requests, inbox) = mpsc::channel();
    let (sender, receiver) = mpsc::channel();
    let events = Events {
      sender,
      notify: Arc::new(notify),
    };
    let worker = Self { requests };
    let spawn = |name: &str, body: Box<dyn FnOnce() + Send>| {
      std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(body)
        .map(drop)
    };
    let serving = events.clone();
    spawn(
      "wellness-client",
      Box::new(move || serve(&paths, &inbox, &serving)),
    )?;
    let (signals, watcher) = (events.clone(), worker.clone());
    spawn(
      "wellness-signals",
      Box::new(move || watch(&signals, &watcher)),
    )?;
    spawn("wellness-owner", Box::new(move || watch_owner(&events)))?;
    Ok((worker, receiver))
  }

  pub fn send(&self, request: ClientRequest) {
    // The worker only stops when the interface is closing.
    let _ = self.requests.send(request);
  }
}

fn serve(paths: &Paths, inbox: &Receiver<ClientRequest>, events: &Events) {
  let mut client: Option<ServiceClient> = None;
  for request in inbox {
    let event = match run(paths, &mut client, &request, events) {
      Ok(()) => ClientEvent::Done(request),
      // Another interface answered first: the reminder is gone, as asked.
      Err(ClientError::Service(WellnessError::AlreadyResolved(_))) => ClientEvent::Done(request),
      Err(error) => {
        log::warn!("{error}");
        // A broken connection is made again on the next request.
        if matches!(error, ClientError::Unavailable(_)) {
          client = None;
        }
        ClientEvent::Failed {
          request,
          message_key: error.message_key(),
        }
      }
    };
    if !events.send(event) {
      return;
    }
  }
}

fn run(
  paths: &Paths,
  client: &mut Option<ServiceClient>,
  request: &ClientRequest,
  events: &Events,
) -> Result<(), ClientError> {
  match request {
    ClientRequest::ReadAutostart => {
      read_autostart(paths, events);
      return Ok(());
    }
    ClientRequest::SetAutostart(is_enabled) => {
      let result = Autostart::set_enabled(*is_enabled);
      if result.is_ok() {
        Autostart::remember_answer(paths);
      }
      read_autostart(paths, events);
      return result
        .map_err(|error| ClientError::Service(WellnessError::Failed(error.to_string())));
    }
    ClientRequest::DeclineAutostart => {
      Autostart::remember_answer(paths);
      read_autostart(paths, events);
      return Ok(());
    }
    _ => {}
  }
  let service = match client {
    Some(service) => service,
    None => client.insert(ServiceClient::connect()?),
  };
  match request {
    ClientRequest::Refresh => {
      events.send(ClientEvent::Status(Box::new(service.status()?)));
      events.send(ClientEvent::Config(service.config()?.0));
      events.send(ClientEvent::Water(service.water_entries("")?));
    }
    ClientRequest::StartBreak(module) => service.start_break(*module)?,
    ClientRequest::Complete(id) => service.complete(id)?,
    ClientRequest::Snooze(id) => service.snooze(id, 0)?,
    ClientRequest::Skip(id) => service.skip(id)?,
    ClientRequest::Pause(seconds) => service.pause(*seconds)?,
    ClientRequest::Resume => service.resume()?,
    ClientRequest::AddWater(amount_ml) => drop(service.add_water(*amount_ml)?),
    ClientRequest::EditWater(id, amount_ml) => service.edit_water(*id, *amount_ml)?,
    ClientRequest::RemoveWater(id) => service.remove_water(*id)?,
    ClientRequest::ChangeSetting(setting, change) => {
      let result = change_setting(service, *setting, change);
      // Shows the values in force, also after a refused change.
      events.send(ClientEvent::Config(service.config()?.0));
      result?;
    }
    ClientRequest::ClearData => service.clear_data()?,
    ClientRequest::ReadAutostart
    | ClientRequest::SetAutostart(_)
    | ClientRequest::DeclineAutostart => {}
  }
  Ok(())
}

fn change_setting(
  service: &ServiceClient,
  setting: Setting,
  change: &Change,
) -> Result<(), ClientError> {
  let mut is_second_try = false;
  loop {
    let (current, revision) = service.config()?;
    let mut changed = current;
    change.apply(setting, &mut changed);
    if changed == current {
      return Ok(());
    }
    match service.update_config(changed, revision) {
      // Another interface saved in between.
      Err(ClientError::Service(WellnessError::Conflict(_))) if !is_second_try => {
        is_second_try = true;
      }
      result => return result.map(drop),
    }
  }
}

fn read_autostart(paths: &Paths, events: &Events) {
  let is_enabled = Autostart::is_enabled();
  events.send(ClientEvent::Autostart(AutostartState {
    is_enabled,
    should_offer: is_enabled == Some(false) && !Autostart::was_answered(paths),
  }));
}

/// Forwards every status. The settings and the entries are read again only
/// when their revision changed.
fn watch(events: &Events, worker: &ClientWorker) {
  let mut is_listening = true;
  let mut revisions = None;
  while is_listening {
    let watched = ServiceClient::connect().and_then(|client| {
      client.watch(|status| {
        let current = (status.config_revision, status.water_revision);
        if revisions.replace(current) != Some(current) {
          worker.send(ClientRequest::Refresh);
        }
        is_listening = events.send(ClientEvent::Status(Box::new(status)));
        is_listening
      })
    });
    if let Err(error) = watched {
      log::debug!("status watcher: {error}");
      // The worker reports why, as the failure of a refresh.
      worker.send(ClientRequest::Refresh);
      std::thread::sleep(RETRY);
    }
  }
}

fn watch_owner(events: &Events) {
  let watched = ServiceClient::connect().and_then(|client| {
    // The first owner seen may be none while the service starts.
    let mut was_running = false;
    client.watch_owner(|is_running| {
      let has_stopped = was_running && !is_running;
      was_running = is_running;
      !has_stopped || events.send(ClientEvent::Stopped)
    })
  });
  if let Err(error) = watched {
    log::debug!("owner watcher: {error}");
  }
}
