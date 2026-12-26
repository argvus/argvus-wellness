//! Tells the controller when the computer wakes up, through logind. Without
//! logind the controller notices it within its longest wait.

use crate::controller::Command;
use std::io;
use std::sync::mpsc::Sender;
use zbus::MatchRule;
use zbus::blocking::{Connection, MessageIterator};
use zbus::message::Type;

pub fn watch(commands: Sender<Command>) -> io::Result<()> {
  std::thread::Builder::new()
    .name("sleep".to_owned())
    .spawn(move || {
      if let Err(error) = follow(&commands) {
        log::info!("logind does not tell about suspension: {error}");
      }
    })
    .map(drop)
}

fn follow(commands: &Sender<Command>) -> zbus::Result<()> {
  let connection = Connection::system()?;
  let rule = MatchRule::builder()
    .msg_type(Type::Signal)
    .sender("org.freedesktop.login1")?
    .interface("org.freedesktop.login1.Manager")?
    .member("PrepareForSleep")?
    .path("/org/freedesktop/login1")?
    .build();
  for signal in MessageIterator::for_match_rule(rule, &connection, None)? {
    let is_going_to_sleep: bool = signal?.body().deserialize()?;
    if !is_going_to_sleep && commands.send(Command::Resumed).is_err() {
      break;
    }
  }
  Ok(())
}
