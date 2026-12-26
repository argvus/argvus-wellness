//! The `org.argvus.Wellness1` object. Methods forward a command to the
//! controller and wait for its answer; the controller never does slow work.

use crate::board::StatusBoard;
use crate::controller::{Answer, Command, Request};
use argvus_wellness_core::config::Config;
use argvus_wellness_core::model::Module;
use argvus_wellness_ipc::{DaySummary, Occurrence, Status, WaterEntry, WellnessError};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use zbus::object_server::SignalEmitter;

const REPLY_TIMEOUT: Duration = Duration::from_secs(10);

// zbus recognises a fallible method by the name `Result`.
type Result<T> = std::result::Result<T, WellnessError>;

pub struct WellnessService {
  // zbus requires the object to be Sync; Sender is only Send.
  commands: Mutex<Sender<Command>>,
  board: Arc<StatusBoard>,
}

impl WellnessService {
  pub fn new(commands: Sender<Command>, board: Arc<StatusBoard>) -> Self {
    Self {
      commands: Mutex::new(commands),
      board,
    }
  }

  fn request<T>(&self, make: impl FnOnce(Answer<T>) -> Request) -> Result<T> {
    let (answer, inbox) = mpsc::channel();
    self
      .commands
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .send(Command::Request(make(answer)))
      .map_err(|_| WellnessError::Failed("the service is shutting down".to_owned()))?;
    inbox
      .recv_timeout(REPLY_TIMEOUT)
      .map_err(|_| WellnessError::Failed("the service did not answer in time".to_owned()))?
  }
}

#[zbus::interface(name = "org.argvus.Wellness1")]
impl WellnessService {
  fn version(&self) -> String {
    argvus_wellness_core::VERSION.to_owned()
  }

  fn status(&self) -> Result<Status> {
    self.board.snapshot()
  }

  fn get_config(&self) -> Result<(Config, u64)> {
    self.request(Request::GetConfig)
  }

  fn update_config(&self, config: Config, revision: u64) -> Result<u64> {
    self.request(|answer| Request::UpdateConfig {
      config,
      revision,
      answer,
    })
  }

  fn start_break(&self, module: Module) -> Result<()> {
    self.request(|answer| Request::StartBreak { module, answer })
  }

  fn complete(&self, id: String) -> Result<()> {
    self.request(|answer| Request::Complete { id, answer })
  }

  fn snooze(&self, id: String, seconds: u32) -> Result<()> {
    self.request(|answer| Request::Snooze {
      id,
      seconds,
      answer,
    })
  }

  fn skip(&self, id: String) -> Result<()> {
    self.request(|answer| Request::Skip { id, answer })
  }

  fn pause(&self, seconds: u32) -> Result<()> {
    self.request(|answer| Request::Pause { seconds, answer })
  }

  fn resume(&self) -> Result<()> {
    self.request(Request::Resume)
  }

  fn add_water(&self, amount_ml: u32) -> Result<i64> {
    self.request(|answer| Request::AddWater { amount_ml, answer })
  }

  fn edit_water(&self, id: i64, amount_ml: u32) -> Result<()> {
    self.request(|answer| Request::EditWater {
      id,
      amount_ml,
      answer,
    })
  }

  fn remove_water(&self, id: i64) -> Result<()> {
    self.request(|answer| Request::RemoveWater { id, answer })
  }

  fn water_entries(&self, day: String) -> Result<Vec<WaterEntry>> {
    self.request(|answer| Request::WaterEntries { day, answer })
  }

  fn day_summary(&self, day: String) -> Result<DaySummary> {
    self.request(|answer| Request::DaySummary { day, answer })
  }

  fn clear_data(&self) -> Result<()> {
    self.request(Request::ClearData)
  }

  #[zbus(signal)]
  pub async fn status_changed(emitter: &SignalEmitter<'_>, status: Status) -> zbus::Result<()>;

  #[zbus(signal)]
  pub async fn reminder_due(
    emitter: &SignalEmitter<'_>,
    occurrence: Occurrence,
  ) -> zbus::Result<()>;
}
