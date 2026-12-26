//! Blocking connection to the service.

use argvus_wellness_core::config::Config;
use argvus_wellness_core::model::Module;
use argvus_wellness_ipc::{
  BUS_NAME, DaySummary, Status, WaterEntry, WellnessError, WellnessProxyBlocking,
};

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
  /// The session bus is missing, or the service is neither running nor activatable.
  #[error("the ARGVUS Wellness service is not available: {0}")]
  Unavailable(String),
  #[error(transparent)]
  Service(WellnessError),
}

impl From<zbus::Error> for ClientError {
  fn from(error: zbus::Error) -> Self {
    Self::Unavailable(error.to_string())
  }
}

impl From<WellnessError> for ClientError {
  fn from(error: WellnessError) -> Self {
    match error {
      WellnessError::ZBus(error) => error.into(),
      error => Self::Service(error),
    }
  }
}

impl ClientError {
  /// Key of the translated message for this error.
  pub fn message_key(&self) -> &'static str {
    match self {
      Self::Unavailable(_) | Self::Service(WellnessError::ZBus(_)) => "error.unavailable",
      Self::Service(WellnessError::InvalidArgument(_)) => "error.invalid",
      Self::Service(WellnessError::Conflict(_)) => "error.conflict",
      Self::Service(WellnessError::AlreadyResolved(_)) => "error.already_resolved",
      Self::Service(WellnessError::NotFound(_)) => "error.not_found",
      Self::Service(WellnessError::Failed(_)) => "error.failed",
    }
  }
}

type Result<T> = std::result::Result<T, ClientError>;

/// The methods of the service. The first call starts it through D-Bus
/// activation when it is not running.
pub struct ServiceClient {
  proxy: WellnessProxyBlocking<'static>,
}

impl ServiceClient {
  pub fn connect() -> Result<Self> {
    let connection = zbus::blocking::Connection::session()?;
    let proxy = WellnessProxyBlocking::new(&connection)?;
    Ok(Self { proxy })
  }

  /// Whether the service runs now. Asking does not start it.
  pub fn is_running() -> Result<bool> {
    let connection = zbus::blocking::Connection::session()?;
    let bus = zbus::blocking::fdo::DBusProxy::new(&connection)?;
    let name = zbus::names::BusName::try_from(BUS_NAME).map_err(zbus::Error::from)?;
    Ok(bus.name_has_owner(name).map_err(zbus::Error::from)?)
  }

  pub fn status(&self) -> Result<Status> {
    Ok(self.proxy.status()?)
  }

  pub fn config(&self) -> Result<(Config, u64)> {
    Ok(self.proxy.get_config()?)
  }

  pub fn update_config(&self, config: Config, revision: u64) -> Result<u64> {
    Ok(self.proxy.update_config(config, revision)?)
  }

  pub fn start_break(&self, module: Module) -> Result<()> {
    Ok(self.proxy.start_break(module)?)
  }

  pub fn complete(&self, id: &str) -> Result<()> {
    Ok(self.proxy.complete(id)?)
  }

  pub fn snooze(&self, id: &str, seconds: u32) -> Result<()> {
    Ok(self.proxy.snooze(id, seconds)?)
  }

  pub fn skip(&self, id: &str) -> Result<()> {
    Ok(self.proxy.skip(id)?)
  }

  pub fn pause(&self, seconds: u32) -> Result<()> {
    Ok(self.proxy.pause(seconds)?)
  }

  pub fn resume(&self) -> Result<()> {
    Ok(self.proxy.resume()?)
  }

  pub fn add_water(&self, amount_ml: u32) -> Result<i64> {
    Ok(self.proxy.add_water(amount_ml)?)
  }

  pub fn edit_water(&self, id: i64, amount_ml: u32) -> Result<()> {
    Ok(self.proxy.edit_water(id, amount_ml)?)
  }

  pub fn remove_water(&self, id: i64) -> Result<()> {
    Ok(self.proxy.remove_water(id)?)
  }

  /// The entries of `day` (`YYYY-MM-DD`), or of today when it is empty.
  pub fn water_entries(&self, day: &str) -> Result<Vec<WaterEntry>> {
    Ok(self.proxy.water_entries(day)?)
  }

  pub fn day_summary(&self, day: &str) -> Result<DaySummary> {
    Ok(self.proxy.day_summary(day)?)
  }

  pub fn clear_data(&self) -> Result<()> {
    Ok(self.proxy.clear_data()?)
  }

  /// Calls `on_status` with the current status and then with every change,
  /// until it returns `false` or the connection closes.
  pub fn watch(&self, mut on_status: impl FnMut(Status) -> bool) -> Result<()> {
    // Subscribed before reading, so no change is lost in between.
    let changes = self.proxy.receive_status_changed()?;
    if !on_status(self.status()?) {
      return Ok(());
    }
    for signal in changes {
      if !on_status(signal.args()?.status) {
        break;
      }
    }
    Ok(())
  }

  /// Calls `on_status` with every change, but not with the current status.
  /// Unlike [`Self::watch`], this never starts the service.
  pub fn watch_changes(&self, mut on_status: impl FnMut(Status) -> bool) -> Result<()> {
    for signal in self.proxy.receive_status_changed()? {
      if !on_status(signal.args()?.status) {
        break;
      }
    }
    Ok(())
  }

  /// Calls `on_owner` with whether the service runs whenever that changes. The
  /// state at the start may not be reported; see [`Self::is_running`]. Ends when
  /// it returns `false` or the connection closes.
  pub fn watch_owner(&self, mut on_owner: impl FnMut(bool) -> bool) -> Result<()> {
    for owner in self.proxy.inner().receive_owner_changed()? {
      if !on_owner(owner.is_some()) {
        break;
      }
    }
    Ok(())
  }
}
