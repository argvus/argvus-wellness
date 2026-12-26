//! The words of a reminder, the same in notifications and in every interface.

use crate::model::{Module, Stage};
use crate::texts::Texts;

/// A title and one line below it.
pub struct ReminderText {
  pub title: String,
  pub body: String,
}

pub fn reminder(texts: &Texts, module: Module, stage: Stage) -> ReminderText {
  let (title, body) = match (module, stage) {
    (Module::Eye, Stage::Reminder) => ("reminder.eye.title", "reminder.eye.body"),
    (Module::Eye, Stage::Break) => ("break.eye.title", "break.eye.body"),
    (Module::Hydration, _) => ("reminder.hydration.title", "reminder.hydration.body"),
    (Module::Movement, Stage::Reminder) => ("reminder.movement.title", "reminder.movement.body"),
    (Module::Movement, Stage::Break) => ("break.movement.title", "break.movement.body"),
  };
  ReminderText {
    title: texts.tr(title),
    body: texts.tr(body),
  }
}

/// "Done", which for water names the glass it records.
pub fn done(texts: &Texts, module: Module, glass_ml: u32) -> String {
  match module {
    Module::Hydration => texts.tr_args(
      "action.done_water",
      [("amount", millilitres(texts, glass_ml))],
    ),
    Module::Eye | Module::Movement => texts.tr("action.done"),
  }
}

pub fn snooze(texts: &Texts, minutes: u32) -> String {
  texts.tr_args("action.snooze", [("minutes", minutes.to_string())])
}

pub fn millilitres(texts: &Texts, amount: u32) -> String {
  texts.tr_args("unit.millilitres", [("value", amount.to_string())])
}
