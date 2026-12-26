//! History of ARGVUS Wellness in SQLite.
//!
//! Only the service opens the database; the interfaces ask it over D-Bus.
//! Every row keeps the instant in UTC and the local day it happened on, so
//! moving to another time zone never shifts past days.

use argvus_wellness_core::model::{Module, Outcome};
use argvus_wellness_core::paths::create_private_dir;
use chrono::{DateTime, Local, NaiveDate, TimeZone, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use std::fs::{OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// "AWEL", so another program's database is never modified.
const APPLICATION_ID: i32 = 0x4157_454C;
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// One script per schema version, applied in order. Released entries never change.
const MIGRATIONS: &[&str] = &["
  CREATE TABLE reminder_events (
    id TEXT PRIMARY KEY NOT NULL,
    module TEXT NOT NULL,
    outcome TEXT NOT NULL,
    at_ms INTEGER NOT NULL,
    day TEXT NOT NULL
  ) STRICT;
  CREATE INDEX reminder_events_day ON reminder_events (day);
  CREATE TABLE water_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    amount_ml INTEGER NOT NULL CHECK (amount_ml > 0),
    at_ms INTEGER NOT NULL,
    day TEXT NOT NULL
  ) STRICT;
  CREATE INDEX water_entries_day ON water_entries (day);
"];

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
  #[error("database error: {0}")]
  Database(#[from] rusqlite::Error),
  #[error("cannot create {}: {source}", path.display())]
  Create { path: PathBuf, source: io::Error },
  #[error("{} belongs to another application", path.display())]
  Foreign { path: PathBuf },
  #[error("the database uses schema {found}, newer than this version supports ({supported})")]
  NewerSchema { found: usize, supported: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterEntry {
  pub id: i64,
  pub amount_ml: u32,
  pub at: DateTime<Utc>,
}

/// Answers given to the reminders of a module in one day.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Answers {
  pub completed: u32,
  pub snoozed: u32,
  pub skipped: u32,
  pub expired: u32,
}

pub struct Store {
  connection: Connection,
}

impl Store {
  pub fn open(path: &Path) -> Result<Self, StorageError> {
    let create = || -> io::Result<()> {
      if let Some(parent) = path.parent() {
        create_private_dir(parent)?;
      }
      // SQLite would create the file with the umask; health data stays private.
      OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(path)?
        .set_permissions(Permissions::from_mode(0o600))
    };
    create().map_err(|source| StorageError::Create {
      path: path.to_owned(),
      source,
    })?;
    let mut connection = Connection::open(path)?;
    connection.busy_timeout(BUSY_TIMEOUT)?;
    migrate(&mut connection, path)?;
    // Removed entries are overwritten, not only unlinked.
    connection.pragma_update(None, "secure_delete", true)?;
    Ok(Self { connection })
  }

  /// Stores the outcome of an occurrence. A second one for the same
  /// occurrence is ignored; `false` tells that it was.
  pub fn record(
    &self,
    id: &str,
    module: Module,
    outcome: Outcome,
    at: DateTime<Utc>,
    day: NaiveDate,
  ) -> Result<bool, StorageError> {
    let inserted = self.connection.execute(
      "INSERT OR IGNORE INTO reminder_events (id, module, outcome, at_ms, day)
       VALUES (?1, ?2, ?3, ?4, ?5)",
      params![
        id,
        module.name(),
        outcome.name(),
        at.timestamp_millis(),
        day.to_string()
      ],
    )?;
    Ok(inserted == 1)
  }

  pub fn answers(&self, module: Module, day: NaiveDate) -> Result<Answers, StorageError> {
    let count = |outcome: Outcome| {
      self.connection.query_row(
        "SELECT count(*) FROM reminder_events WHERE day = ?1 AND module = ?2 AND outcome = ?3",
        params![day.to_string(), module.name(), outcome.name()],
        |row| row.get(0),
      )
    };
    Ok(Answers {
      completed: count(Outcome::Completed)?,
      snoozed: count(Outcome::Snoozed)?,
      skipped: count(Outcome::Skipped)?,
      expired: count(Outcome::Expired)?,
    })
  }

  pub fn add_water(
    &self,
    amount_ml: u32,
    at: DateTime<Utc>,
    day: NaiveDate,
  ) -> Result<i64, StorageError> {
    self.connection.execute(
      "INSERT INTO water_entries (amount_ml, at_ms, day) VALUES (?1, ?2, ?3)",
      params![amount_ml, at.timestamp_millis(), day.to_string()],
    )?;
    Ok(self.connection.last_insert_rowid())
  }

  /// Corrects an entry; `false` when it does not exist.
  pub fn edit_water(&self, id: i64, amount_ml: u32) -> Result<bool, StorageError> {
    let changed = self.connection.execute(
      "UPDATE water_entries SET amount_ml = ?2 WHERE id = ?1",
      params![id, amount_ml],
    )?;
    Ok(changed == 1)
  }

  pub fn remove_water(&self, id: i64) -> Result<bool, StorageError> {
    let removed = self
      .connection
      .execute("DELETE FROM water_entries WHERE id = ?1", [id])?;
    Ok(removed == 1)
  }

  /// The entries of `day`, oldest first.
  pub fn water_entries(&self, day: NaiveDate) -> Result<Vec<WaterEntry>, StorageError> {
    let mut statement = self.connection.prepare(
      "SELECT id, amount_ml, at_ms FROM water_entries WHERE day = ?1 ORDER BY at_ms, id",
    )?;
    let entries = statement
      .query_map([day.to_string()], |row| {
        let at_ms: i64 = row.get(2)?;
        Ok(WaterEntry {
          id: row.get(0)?,
          amount_ml: row.get(1)?,
          at: Utc
            .timestamp_millis_opt(at_ms)
            .single()
            .ok_or(rusqlite::Error::IntegralValueOutOfRange(2, at_ms))?,
        })
      })?
      .collect::<Result<_, _>>()?;
    Ok(entries)
  }

  pub fn water_total(&self, day: NaiveDate) -> Result<u32, StorageError> {
    let total: i64 = self.connection.query_row(
      "SELECT coalesce(sum(amount_ml), 0) FROM water_entries WHERE day = ?1",
      [day.to_string()],
      |row| row.get(0),
    )?;
    Ok(u32::try_from(total).unwrap_or(u32::MAX))
  }

  /// Removes the whole history.
  pub fn clear(&mut self) -> Result<(), StorageError> {
    let transaction = self.connection.transaction()?;
    transaction.execute_batch("DELETE FROM reminder_events; DELETE FROM water_entries;")?;
    transaction.commit()?;
    self.connection.execute_batch("VACUUM")?;
    Ok(())
  }
}

/// The local day of `at`.
pub fn local_day(at: DateTime<Utc>) -> NaiveDate {
  at.with_timezone(&Local).date_naive()
}

fn migrate(connection: &mut Connection, path: &Path) -> Result<(), StorageError> {
  let application: i32 = connection.pragma_query_value(None, "application_id", |row| row.get(0))?;
  let has_tables = connection
    .query_row("SELECT 1 FROM sqlite_schema LIMIT 1", [], |_| Ok(()))
    .optional()?
    .is_some();
  if application != APPLICATION_ID && (has_tables || application != 0) {
    return Err(StorageError::Foreign {
      path: path.to_owned(),
    });
  }
  let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
  let version = usize::try_from(version).unwrap_or(usize::MAX);
  let Some(pending) = MIGRATIONS.get(version..) else {
    return Err(StorageError::NewerSchema {
      found: version,
      supported: MIGRATIONS.len(),
    });
  };
  if pending.is_empty() {
    return Ok(());
  }
  // The version changes in the transaction of its scripts: an interrupted
  // upgrade leaves the previous schema intact.
  let transaction = connection.transaction()?;
  for script in pending {
    transaction.execute_batch(script)?;
  }
  transaction.pragma_update(None, "application_id", APPLICATION_ID)?;
  transaction.pragma_update(None, "user_version", MIGRATIONS.len() as i64)?;
  transaction.commit()?;
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  fn day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
  }

  fn at(hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 26, hour, 0, 0).unwrap()
  }

  fn temporary() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("nested/wellness.db");
    (directory, path)
  }

  #[test]
  fn history_survives_reopening_and_is_private() {
    let (_directory, path) = temporary();
    let store = Store::open(&path).unwrap();
    store.add_water(250, at(9), day(26)).unwrap();
    store
      .record("one", Module::Eye, Outcome::Completed, at(9), day(26))
      .unwrap();
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.water_total(day(26)).unwrap(), 250);
    assert_eq!(store.answers(Module::Eye, day(26)).unwrap().completed, 1);
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
  }

  #[test]
  fn an_occurrence_is_recorded_once() {
    let (_directory, path) = temporary();
    let store = Store::open(&path).unwrap();
    let record = |outcome| store.record("one", Module::Eye, outcome, at(9), day(26));
    assert!(record(Outcome::Completed).unwrap());
    assert!(!record(Outcome::Skipped).unwrap());
    let expected = Answers {
      completed: 1,
      ..Answers::default()
    };
    assert_eq!(store.answers(Module::Eye, day(26)).unwrap(), expected);
  }

  #[test]
  fn water_entries_can_be_corrected_and_removed() {
    let (_directory, path) = temporary();
    let store = Store::open(&path).unwrap();
    let first = store.add_water(250, at(9), day(26)).unwrap();
    let second = store.add_water(300, at(10), day(26)).unwrap();
    store.add_water(999, at(10), day(25)).unwrap();
    assert!(store.edit_water(first, 200).unwrap());
    assert_eq!(store.water_total(day(26)).unwrap(), 500);
    assert!(store.remove_water(second).unwrap());
    assert!(!store.remove_water(second).unwrap());
    assert!(!store.edit_water(second, 1).unwrap());
    let entries = store.water_entries(day(26)).unwrap();
    assert_eq!(
      entries,
      [WaterEntry {
        id: first,
        amount_ml: 200,
        at: at(9)
      }]
    );
  }

  #[test]
  fn clearing_removes_everything() {
    let (_directory, path) = temporary();
    let mut store = Store::open(&path).unwrap();
    store.add_water(250, at(9), day(26)).unwrap();
    store
      .record("one", Module::Eye, Outcome::Skipped, at(9), day(26))
      .unwrap();
    store.clear().unwrap();
    assert_eq!(store.water_total(day(26)).unwrap(), 0);
    assert_eq!(
      store.answers(Module::Eye, day(26)).unwrap(),
      Answers::default()
    );
  }

  #[test]
  fn foreign_newer_and_damaged_files_are_left_alone() {
    let (_directory, path) = temporary();
    drop(Store::open(&path).unwrap());
    let connection = Connection::open(&path).unwrap();
    connection.pragma_update(None, "user_version", 99).unwrap();
    assert!(matches!(
      Store::open(&path),
      Err(StorageError::NewerSchema { found: 99, .. })
    ));
    connection.pragma_update(None, "application_id", 7).unwrap();
    assert!(matches!(
      Store::open(&path),
      Err(StorageError::Foreign { .. })
    ));
    drop(connection);

    let damaged = path.with_file_name("damaged.db");
    std::fs::write(&damaged, "not a database, and long enough to have a header").unwrap();
    assert!(matches!(
      Store::open(&damaged),
      Err(StorageError::Database(_))
    ));
    assert!(
      std::fs::read(&damaged)
        .unwrap()
        .starts_with(b"not a database")
    );
  }
}
