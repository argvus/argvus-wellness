//! The history as the controller sees it: it may be missing, and it keeps the
//! totals of today at hand so publishing the status reads no database.

use argvus_wellness_core::config::GLASS_ML;
use argvus_wellness_core::model::{Module, Outcome};
use argvus_wellness_ipc::{DaySummary, ModuleSummary, WaterEntry, WellnessError};
use argvus_wellness_storage::{StorageError, Store, local_day};
use chrono::{DateTime, NaiveDate, Utc};
use std::path::Path;

pub struct History {
  store: Option<Store>,
  /// Why the last operation failed; shown until one works.
  problem: Option<String>,
  day: NaiveDate,
  water_ml: u32,
  completed: [u32; Module::ALL.len()],
}

impl History {
  pub fn open(path: &Path, now: DateTime<Utc>) -> Self {
    let mut history = Self {
      store: None,
      problem: None,
      day: local_day(now),
      water_ml: 0,
      completed: [0; Module::ALL.len()],
    };
    match Store::open(path) {
      Ok(store) => {
        history.store = Some(store);
        history.reload();
      }
      Err(error) => history.fail(&error),
    }
    history
  }

  pub fn problem(&self) -> Option<&str> {
    self.problem.as_deref()
  }

  pub fn water_today(&self) -> u32 {
    self.water_ml
  }

  pub fn completed_today(&self, module: Module) -> u32 {
    Module::ALL
      .iter()
      .position(|candidate| *candidate == module)
      .map_or(0, |index| self.completed[index])
  }

  /// Starts new totals when the local day changed; tells whether it did.
  pub fn follow_day(&mut self, now: DateTime<Utc>) -> bool {
    let today = local_day(now);
    let has_changed = today != self.day;
    if has_changed {
      self.day = today;
      self.reload();
    }
    has_changed
  }

  /// Stores an outcome. A failure is kept as the problem: the schedule goes on.
  pub fn record(&mut self, id: &str, module: Module, outcome: Outcome, now: DateTime<Utc>) {
    let result = self.with_store(|store| store.record(id, module, outcome, now, local_day(now)));
    if result.is_ok() {
      self.reload();
    }
  }

  pub fn add_water(&mut self, amount_ml: u32, now: DateTime<Utc>) -> Result<i64, WellnessError> {
    check_amount(amount_ml)?;
    let id = self.with_store(|store| store.add_water(amount_ml, now, local_day(now)))?;
    self.reload();
    Ok(id)
  }

  pub fn edit_water(&mut self, id: i64, amount_ml: u32) -> Result<(), WellnessError> {
    check_amount(amount_ml)?;
    let is_found = self.with_store(|store| store.edit_water(id, amount_ml))?;
    self.finish_change(id, is_found)
  }

  pub fn remove_water(&mut self, id: i64) -> Result<(), WellnessError> {
    let is_found = self.with_store(|store| store.remove_water(id))?;
    self.finish_change(id, is_found)
  }

  pub fn water_entries(&mut self, day: &str) -> Result<Vec<WaterEntry>, WellnessError> {
    let day = self.parse_day(day)?;
    let entries = self.with_store(|store| store.water_entries(day))?;
    Ok(
      entries
        .into_iter()
        .map(|entry| WaterEntry {
          id: entry.id,
          amount_ml: entry.amount_ml,
          at_unix_ms: entry.at.timestamp_millis(),
        })
        .collect(),
    )
  }

  pub fn day_summary(&mut self, day: &str) -> Result<DaySummary, WellnessError> {
    let day = self.parse_day(day)?;
    self.with_store(|store| {
      let modules = Module::ALL
        .into_iter()
        .map(|module| {
          store.answers(module, day).map(|answers| ModuleSummary {
            module,
            completed: answers.completed,
            snoozed: answers.snoozed,
            skipped: answers.skipped,
            expired: answers.expired,
          })
        })
        .collect::<Result<_, _>>()?;
      Ok(DaySummary {
        day: day.to_string(),
        water_ml: store.water_total(day)?,
        modules,
      })
    })
  }

  pub fn clear(&mut self) -> Result<(), WellnessError> {
    self.with_store(Store::clear)?;
    self.reload();
    Ok(())
  }

  fn finish_change(&mut self, id: i64, is_found: bool) -> Result<(), WellnessError> {
    if !is_found {
      return Err(WellnessError::NotFound(format!("no water entry {id}")));
    }
    self.reload();
    Ok(())
  }

  fn reload(&mut self) {
    let day = self.day;
    let totals = self.with_store(|store| {
      let mut completed = [0; Module::ALL.len()];
      for (total, module) in completed.iter_mut().zip(Module::ALL) {
        *total = store.answers(module, day)?.completed;
      }
      Ok((store.water_total(day)?, completed))
    });
    if let Ok((water_ml, completed)) = totals {
      self.water_ml = water_ml;
      self.completed = completed;
    }
  }

  fn with_store<T>(
    &mut self,
    operation: impl FnOnce(&mut Store) -> Result<T, StorageError>,
  ) -> Result<T, WellnessError> {
    let Some(store) = &mut self.store else {
      return Err(WellnessError::Failed(
        "the history is not available".to_owned(),
      ));
    };
    match operation(store) {
      Ok(value) => {
        self.problem = None;
        Ok(value)
      }
      Err(error) => {
        self.fail(&error);
        Err(WellnessError::Failed(error.to_string()))
      }
    }
  }

  fn fail(&mut self, error: &StorageError) {
    log::error!("history: {error}");
    self.problem = Some(error.to_string());
  }

  fn parse_day(&self, day: &str) -> Result<NaiveDate, WellnessError> {
    if day.is_empty() {
      return Ok(self.day);
    }
    day
      .parse()
      .map_err(|_| WellnessError::InvalidArgument(format!("{day:?} is not a YYYY-MM-DD date")))
  }
}

fn check_amount(amount_ml: u32) -> Result<(), WellnessError> {
  if (1..=*GLASS_ML.end()).contains(&amount_ml) {
    return Ok(());
  }
  Err(WellnessError::InvalidArgument(format!(
    "{amount_ml} ml is outside 1 to {} ml",
    GLASS_ML.end()
  )))
}
