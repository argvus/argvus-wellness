//! ARGVUS Wellness service.
//!
//! Owns `org.argvus.Wellness1` on the session bus. One thread, the
//! [`controller`], changes the schedule, the history and the settings. The
//! others only send it [`controller::Command`]s: the zbus dispatcher, the
//! watchers of do not disturb and of suspension, and the short-lived threads
//! that wait for the overlay or for the notification server.

mod board;
mod controller;
mod history;
mod notifications;
mod overlay;
mod presenter;
mod quiet;
mod service;
mod sleep;
mod termination;

use argvus_wellness_core::paths::{Paths, PathsError};
use argvus_wellness_ipc::{BUS_NAME, OBJECT_PATH};
use board::StatusBoard;
use controller::Controller;
use service::WellnessService;
use std::process::ExitCode;
use std::sync::{Arc, mpsc};
use zbus::fdo::RequestNameFlags;

#[derive(Debug, thiserror::Error)]
enum DaemonError {
  #[error(transparent)]
  Paths(#[from] PathsError),
  #[error("the service is already running")]
  AlreadyRunning,
  #[error("cannot register on the session bus: {0}")]
  Bus(zbus::Error),
  #[error("cannot start a thread: {0}")]
  Thread(#[from] std::io::Error),
}

impl From<zbus::Error> for DaemonError {
  fn from(error: zbus::Error) -> Self {
    match error {
      zbus::Error::NameTaken => Self::AlreadyRunning,
      error => Self::Bus(error),
    }
  }
}

fn main() -> ExitCode {
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
  match run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      log::error!("{error}");
      ExitCode::FAILURE
    }
  }
}

fn run() -> Result<(), DaemonError> {
  let paths = Paths::from_environment()?;
  let (commands, inbox) = mpsc::channel();
  let board = Arc::new(StatusBoard::default());
  let connection = zbus::blocking::connection::Builder::session()?
    .serve_at(
      OBJECT_PATH,
      WellnessService::new(commands.clone(), Arc::clone(&board)),
    )?
    .build()?;
  // The name is the lock against a second service, so it comes before any
  // file is opened. It is never handed over to a newcomer.
  connection.request_name_with_flags(BUS_NAME, RequestNameFlags::DoNotQueue.into())?;
  board.attach(
    connection
      .object_server()
      .interface::<_, WellnessService>(OBJECT_PATH)?,
  );
  termination::forward_to(commands.clone())?;
  quiet::watch(connection.clone(), commands.clone())?;
  sleep::watch(commands.clone())?;
  notifications::watch_actions(connection.clone(), commands.clone())?;
  log::info!("serving {BUS_NAME}");

  Controller::new(paths, board, connection, commands).run(&inbox);
  Ok(())
}
