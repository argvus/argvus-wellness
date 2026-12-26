//! Do not disturb, as the notification server knows it.
//!
//! There is no standard property for it. Dunst, the server of the ARGVUS
//! desktop, has `paused`; with another server the state is always "off".
//! Signals tell when to read it again, so nothing polls, and reading never
//! starts a server that is not running.

use crate::controller::Command;
use std::io;
use std::sync::mpsc::Sender;
use zbus::blocking::{Connection, MessageIterator};
use zbus::message::Type;
use zbus::names::{BusName, InterfaceName};
use zbus::zvariant::OwnedValue;
use zbus::{MatchRule, blocking};

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const DUNST: &str = "org.dunstproject.cmd0";

pub fn watch(connection: Connection, commands: Sender<Command>) -> io::Result<()> {
  let properties = || {
    MatchRule::builder()
      .msg_type(Type::Signal)
      .interface("org.freedesktop.DBus.Properties")?
      .member("PropertiesChanged")?
      .path(PATH)?
      .arg(0, DUNST)
      .map(|rule| rule.build().to_owned())
  };
  let owner = || {
    MatchRule::builder()
      .msg_type(Type::Signal)
      .sender("org.freedesktop.DBus")?
      .interface("org.freedesktop.DBus")?
      .member("NameOwnerChanged")?
      .arg(0, SERVICE)
      .map(|rule| rule.build().to_owned())
  };
  for (name, rule) in [("dnd-state", properties()), ("dnd-server", owner())] {
    let (connection, commands) = (connection.clone(), commands.clone());
    std::thread::Builder::new()
      .name(name.to_owned())
      .spawn(move || {
        let followed = rule.and_then(|rule| follow(&connection, rule, &commands));
        if let Err(error) = followed {
          log::warn!("cannot follow do not disturb: {error}");
        }
      })?;
  }
  Ok(())
}

fn follow(
  connection: &Connection,
  rule: MatchRule<'static>,
  commands: &Sender<Command>,
) -> zbus::Result<()> {
  // Subscribed before the first reading, so no change is lost in between.
  let signals = MessageIterator::for_match_rule(rule, connection, None)?;
  let report = || {
    commands
      .send(Command::DoNotDisturb(is_paused(connection)))
      .is_ok()
  };
  if !report() {
    return Ok(());
  }
  for signal in signals {
    signal?;
    if !report() {
      break;
    }
  }
  Ok(())
}

fn is_paused(connection: &Connection) -> bool {
  read_paused(connection).unwrap_or_else(|error| {
    log::debug!("do not disturb is unknown: {error}");
    false
  })
}

fn read_paused(connection: &Connection) -> zbus::Result<bool> {
  let bus = blocking::fdo::DBusProxy::new(connection)?;
  if !bus.name_has_owner(BusName::try_from(SERVICE)?)? {
    return Ok(false);
  }
  let properties = blocking::fdo::PropertiesProxy::builder(connection)
    .destination(SERVICE)?
    .path(PATH)?
    .build()?;
  let value: OwnedValue = properties.get(InterfaceName::try_from(DUNST)?, "paused")?;
  Ok(bool::try_from(value)?)
}
