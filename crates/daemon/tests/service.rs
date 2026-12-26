//! The service on a private session bus, with isolated XDG directories and a
//! stand-in for the notification server.

use argvus_wellness_core::config::Config;
use argvus_wellness_core::model::{Module, Stage};
use argvus_wellness_ipc::{Problem, Status, WellnessError, WellnessProxyBlocking};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use tempfile::TempDir;
use zbus::blocking::Connection;

const PATIENCE: Duration = Duration::from_secs(10);
const NOTIFICATION: u32 = 42;

/// A bus without service files, so nothing of the real session is activated.
const BUS_CONFIG: &str = r#"<busconfig>
  <type>session</type>
  <listen>unix:tmpdir=/tmp</listen>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>"#;

struct Bus {
  daemon: Child,
  address: String,
}

impl Bus {
  fn start() -> Self {
    let mut config = tempfile::NamedTempFile::new().unwrap();
    config.write_all(BUS_CONFIG.as_bytes()).unwrap();
    let mut daemon = Command::new("dbus-daemon")
      .args(["--nofork", "--print-address", "--config-file"])
      .arg(config.path())
      .stdout(Stdio::piped())
      .spawn()
      .expect("dbus-daemon runs");
    let mut address = String::new();
    BufReader::new(daemon.stdout.take().unwrap())
      .read_line(&mut address)
      .unwrap();
    Self {
      daemon,
      address: address.trim().to_owned(),
    }
  }

  fn connect(&self) -> Connection {
    zbus::blocking::connection::Builder::address(self.address.as_str())
      .unwrap()
      .build()
      .unwrap()
  }
}

impl Drop for Bus {
  fn drop(&mut self) {
    let _ = self.daemon.kill();
    let _ = self.daemon.wait();
  }
}

/// The service process and its files.
struct Service {
  process: Child,
}

impl Service {
  fn start(bus: &Bus, home: &TempDir) -> Self {
    let process = Command::new(env!("CARGO_BIN_EXE_argvus-wellnessd"))
      .env_clear()
      .env("HOME", home.path())
      .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
      .env("LANG", "en_US.UTF-8")
      .env("RUST_LOG", "off")
      .spawn()
      .unwrap();
    Self { process }
  }

  fn terminate(mut self) -> ExitStatus {
    let is_signalled = Command::new("kill")
      .arg(self.process.id().to_string())
      .status()
      .unwrap()
      .success();
    assert!(is_signalled);
    self.process.wait().unwrap()
  }
}

impl Drop for Service {
  fn drop(&mut self) {
    let _ = self.process.kill();
    let _ = self.process.wait();
  }
}

fn client(connection: &Connection) -> WellnessProxyBlocking<'static> {
  let proxy = WellnessProxyBlocking::new(connection).unwrap();
  let start = Instant::now();
  while proxy.version().is_err() {
    assert!(start.elapsed() < PATIENCE, "the service did not start");
    std::thread::sleep(Duration::from_millis(20));
  }
  proxy
}

fn wait_for(proxy: &WellnessProxyBlocking<'_>, is_expected: impl Fn(&Status) -> bool) -> Status {
  let start = Instant::now();
  loop {
    let status = proxy.status().unwrap();
    if is_expected(&status) {
      return status;
    }
    assert!(start.elapsed() < PATIENCE, "unexpected state: {status:?}");
    std::thread::sleep(Duration::from_millis(20));
  }
}

fn config_directory(home: &TempDir) -> PathBuf {
  home.path().join(".config/argvus/wellness")
}

#[derive(Debug, PartialEq, Eq)]
enum ServerCall {
  Notify { actions: Vec<String> },
  Close(u32),
}

struct NotificationServer {
  calls: Sender<ServerCall>,
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl NotificationServer {
  #[expect(clippy::too_many_arguments, reason = "the freedesktop signature")]
  fn notify(
    &self,
    _app_name: String,
    _replaces: u32,
    _icon: String,
    _summary: String,
    _body: String,
    actions: Vec<String>,
    _hints: std::collections::HashMap<String, zbus::zvariant::OwnedValue>,
    _timeout: i32,
  ) -> u32 {
    let _ = self.calls.send(ServerCall::Notify { actions });
    NOTIFICATION
  }

  fn close_notification(&self, id: u32) {
    let _ = self.calls.send(ServerCall::Close(id));
  }
}

struct Dunst {
  is_paused: bool,
}

#[zbus::interface(name = "org.dunstproject.cmd0")]
impl Dunst {
  // Dunst names it in lower case.
  #[zbus(property, name = "paused")]
  fn paused(&self) -> bool {
    self.is_paused
  }
}

const NOTIFICATIONS_PATH: &str = "/org/freedesktop/Notifications";

fn start_notification_server(bus: &Bus, is_paused: bool) -> (Connection, Receiver<ServerCall>) {
  let (calls, received) = mpsc::channel();
  let connection = zbus::blocking::connection::Builder::address(bus.address.as_str())
    .unwrap()
    .serve_at(NOTIFICATIONS_PATH, NotificationServer { calls })
    .unwrap()
    .serve_at(NOTIFICATIONS_PATH, Dunst { is_paused })
    .unwrap()
    .name("org.freedesktop.Notifications")
    .unwrap()
    .build()
    .unwrap();
  (connection, received)
}

#[test]
fn a_second_service_is_refused() {
  let (bus, home) = (Bus::start(), tempfile::tempdir().unwrap());
  let _service = Service::start(&bus, &home);
  let connection = bus.connect();
  let proxy = client(&connection);
  let mut second = Service::start(&bus, &home);
  assert!(!second.process.wait().unwrap().success());
  assert!(proxy.status().is_ok());
}

#[test]
fn simultaneous_answers_are_recorded_once() {
  let (bus, home) = (Bus::start(), tempfile::tempdir().unwrap());
  let _service = Service::start(&bus, &home);
  client(&bus.connect()).start_break(Module::Eye).unwrap();
  let status = client(&bus.connect()).status().unwrap();
  let occurrence = status.active().unwrap();
  assert_eq!(
    (occurrence.stage, occurrence.is_manual),
    (Stage::Break, true)
  );

  let results: Vec<_> = std::thread::scope(|scope| {
    let calls: Vec<_> = (0..8)
      .map(|_| {
        scope.spawn(|| {
          let connection = bus.connect();
          client(&connection).complete(&occurrence.id)
        })
      })
      .collect();
    calls.into_iter().map(|call| call.join().unwrap()).collect()
  });
  let accepted = results.iter().filter(|result| result.is_ok()).count();
  let refused = results
    .iter()
    .filter(|result| matches!(result, Err(WellnessError::AlreadyResolved(_))))
    .count();
  assert_eq!((accepted, refused), (1, 7));
  let summary = client(&bus.connect()).day_summary("").unwrap();
  assert_eq!(summary.modules[0].completed, 1);
}

#[test]
fn the_history_and_the_pause_survive_a_restart() {
  let (bus, home) = (Bus::start(), tempfile::tempdir().unwrap());
  let connection = bus.connect();
  let service = Service::start(&bus, &home);
  let proxy = client(&connection);
  let first = proxy.add_water(250).unwrap();
  let second = proxy.add_water(300).unwrap();
  proxy.edit_water(first, 200).unwrap();
  proxy.pause(0).unwrap();
  assert!(service.terminate().success());

  let _service = Service::start(&bus, &home);
  let status = client(&connection).status().unwrap();
  assert_eq!(status.water_today_ml, 500);
  assert!(status.is_paused);
  proxy.remove_water(second).unwrap();
  assert_eq!(proxy.status().unwrap().water_today_ml, 200);
  assert!(matches!(
    proxy.remove_water(second),
    Err(WellnessError::NotFound(_))
  ));
}

#[test]
fn wrong_values_are_refused() {
  let (bus, home) = (Bus::start(), tempfile::tempdir().unwrap());
  let _service = Service::start(&bus, &home);
  let connection = bus.connect();
  let proxy = client(&connection);
  for error in [
    proxy.add_water(0).unwrap_err(),
    proxy.add_water(u32::MAX).unwrap_err(),
    proxy.complete("not-an-id").unwrap_err(),
    proxy.start_break(Module::Hydration).unwrap_err(),
    proxy.day_summary("yesterday").unwrap_err(),
  ] {
    assert!(
      matches!(error, WellnessError::InvalidArgument(_)),
      "{error}"
    );
  }
  let (mut config, revision) = proxy.get_config().unwrap();
  config.eye.interval_minutes = 0;
  assert!(matches!(
    proxy.update_config(config, revision),
    Err(WellnessError::InvalidArgument(_))
  ));
  config.eye.interval_minutes = 30;
  let next = proxy.update_config(config, revision).unwrap();
  assert!(matches!(
    proxy.update_config(config, revision),
    Err(WellnessError::Conflict(_))
  ));
  assert_eq!(proxy.get_config().unwrap(), (config, next));
}

#[test]
fn an_invalid_settings_file_is_kept_and_copied_before_saving() {
  let (bus, home) = (Bus::start(), tempfile::tempdir().unwrap());
  let directory = config_directory(&home);
  std::fs::create_dir_all(&directory).unwrap();
  let broken = "[eye]\ninterval_minutes = \"often\"\n";
  std::fs::write(directory.join("config.toml"), broken).unwrap();
  let _service = Service::start(&bus, &home);
  let connection = bus.connect();
  let proxy = client(&connection);
  assert_eq!(proxy.status().unwrap().problem, Problem::Configuration);
  let kept = std::fs::read_to_string(directory.join("config.toml")).unwrap();
  assert_eq!(kept, broken);

  let (config, revision) = proxy.get_config().unwrap();
  assert_eq!(config, Config::default());
  proxy.update_config(config, revision).unwrap();
  assert_eq!(proxy.status().unwrap().problem, Problem::None);
  let copy = std::fs::read_dir(&directory)
    .unwrap()
    .map(|entry| entry.unwrap().path())
    .find(|path| path.to_string_lossy().contains("invalid"))
    .expect("a copy of the broken file");
  assert_eq!(std::fs::read_to_string(copy).unwrap(), broken);
}

#[test]
fn a_damaged_history_does_not_stop_the_reminders() {
  let (bus, home) = (Bus::start(), tempfile::tempdir().unwrap());
  let directory = home.path().join(".local/share/argvus/wellness");
  std::fs::create_dir_all(&directory).unwrap();
  let damaged = vec![b'x'; 4096];
  std::fs::write(directory.join("wellness.db"), &damaged).unwrap();
  let _service = Service::start(&bus, &home);
  let connection = bus.connect();
  let proxy = client(&connection);
  assert_eq!(proxy.status().unwrap().problem, Problem::History);
  assert!(matches!(
    proxy.add_water(200),
    Err(WellnessError::Failed(_))
  ));
  proxy.start_break(Module::Movement).unwrap();
  assert!(proxy.status().unwrap().active().is_some());
  assert_eq!(
    std::fs::read(directory.join("wellness.db")).unwrap(),
    damaged
  );
}

#[test]
fn without_a_display_a_break_is_a_notification_that_can_be_answered() {
  let (bus, home) = (Bus::start(), tempfile::tempdir().unwrap());
  let (server, calls) = start_notification_server(&bus, false);
  let _service = Service::start(&bus, &home);
  let connection = bus.connect();
  let proxy = client(&connection);

  proxy.start_break(Module::Eye).unwrap();
  let ServerCall::Notify { actions } = calls.recv_timeout(PATIENCE).unwrap() else {
    panic!("a notification comes first");
  };
  let keys: Vec<_> = actions.iter().step_by(2).collect();
  assert_eq!(keys, ["done", "snooze", "skip"]);
  // The press can reach the service before the ID of the notification does.
  let start = Instant::now();
  while proxy.status().unwrap().active().is_some() {
    assert!(start.elapsed() < PATIENCE, "the action had no effect");
    server
      .emit_signal(
        None::<&str>,
        NOTIFICATIONS_PATH,
        "org.freedesktop.Notifications",
        "ActionInvoked",
        &(NOTIFICATION, "done"),
      )
      .unwrap();
    std::thread::sleep(Duration::from_millis(50));
  }
  assert_eq!(
    calls.recv_timeout(PATIENCE),
    Ok(ServerCall::Close(NOTIFICATION))
  );
  assert_eq!(proxy.day_summary("").unwrap().modules[0].completed, 1);
}

#[test]
fn do_not_disturb_follows_the_notification_server() {
  let (bus, home) = (Bus::start(), tempfile::tempdir().unwrap());
  let (server, _calls) = start_notification_server(&bus, true);
  let dunst = server
    .object_server()
    .interface::<_, Dunst>(NOTIFICATIONS_PATH)
    .unwrap();
  let set_paused = |is_paused| {
    let mut state = dunst.get_mut();
    state.is_paused = is_paused;
    zbus::block_on(state.paused_changed(dunst.signal_emitter())).unwrap();
  };
  let _service = Service::start(&bus, &home);
  let connection = bus.connect();
  let proxy = client(&connection);
  wait_for(&proxy, |status| status.is_quiet);
  set_paused(false);
  wait_for(&proxy, |status| !status.is_quiet);
  set_paused(true);
  wait_for(&proxy, |status| status.is_quiet);
  // Without a server there is no do not disturb.
  server.close().unwrap();
  wait_for(&proxy, |status| !status.is_quiet);
}
