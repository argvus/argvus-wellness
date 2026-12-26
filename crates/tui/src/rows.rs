//! The content of a page as lines: what the arrows choose and what is only read.

use argvus_wellness_client::format;
use argvus_wellness_client::settings::Setting;
use argvus_wellness_client::{Notice, Page, Session};
use argvus_wellness_core::model::Module;
use argvus_wellness_core::phrases;
use argvus_wellness_core::texts::Texts;

/// A line the user can choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
  Done,
  Snooze,
  Skip,
  StartBreak(Module),
  AddGlass,
  AddOther,
  TogglePause,
  PauseHour,
  Setting(Setting),
  Entry(i64),
  Autostart,
  DeclineAutostart,
  ClearData,
  StartService,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
  Blank,
  Heading(String),
  Text(String),
  /// A label, how much of it passed or was reached, and the same in words.
  Meter {
    label: String,
    fraction: Option<f64>,
    value: String,
  },
  Item {
    item: Item,
    label: String,
    value: String,
  },
}

/// The lines of `page` for the current state.
pub fn of_page(page: Page, session: &Session, texts: &Texts) -> Vec<Row> {
  let mut rows = Rows {
    rows: Vec::new(),
    texts,
  };
  let Some(status) = &session.status else {
    rows.text("service.stopped");
    rows.blank();
    rows.action(Item::StartService, "action.start_service");
    return rows.rows;
  };
  if let Some(active) = status.active() {
    let words = phrases::reminder(texts, active.module, active.stage);
    let left = format::countdown(format::time_until(active.ends_unix_ms));
    rows.rows.push(Row::Heading(words.title));
    rows.rows.push(Row::Text(words.body));
    rows.rows.push(Row::Text(
      texts.tr_args("break.remaining", [("time", left)]),
    ));
    if active.module.has_break() && active.stage == argvus_wellness_core::model::Stage::Reminder {
      rows.action(Item::StartBreak(active.module), "action.start_break");
    }
    rows.item(
      Item::Done,
      phrases::done(texts, active.module, status.glass_ml),
      String::new(),
    );
    rows.item(
      Item::Snooze,
      phrases::snooze(texts, status.snooze_minutes),
      String::new(),
    );
    rows.action(Item::Skip, "action.skip");
    rows.blank();
  }
  if session.notice() == Some(Notice::Info("autostart.offer")) {
    rows.action(Item::Autostart, "setting.autostart");
    rows.action(Item::DeclineAutostart, "autostart.decline");
    rows.blank();
  }
  match page {
    Page::Overview => rows.overview(session),
    Page::Module(module) => rows.module(module, session),
    Page::Settings => rows.settings(session),
  }
  rows.rows
}

struct Rows<'a> {
  rows: Vec<Row>,
  texts: &'a Texts,
}

impl Rows<'_> {
  fn blank(&mut self) {
    self.rows.push(Row::Blank);
  }

  fn heading(&mut self, key: &str) {
    self.rows.push(Row::Heading(self.texts.tr(key)));
  }

  fn text(&mut self, key: &str) {
    self.rows.push(Row::Text(self.texts.tr(key)));
  }

  fn item(&mut self, item: Item, label: String, value: String) {
    self.rows.push(Row::Item { item, label, value });
  }

  fn action(&mut self, item: Item, key: &str) {
    self.item(item, self.texts.tr(key), String::new());
  }

  fn break_action(&mut self, module: Module) {
    self.item(
      Item::StartBreak(module),
      self.texts.tr("action.start_break"),
      self.texts.tr(format::module_key(module)),
    );
  }

  fn add_glass(&mut self, session: &Session) {
    if let Some(status) = &session.status {
      let amount = phrases::millilitres(self.texts, status.glass_ml);
      let label = self.texts.tr_args("action.add_glass", [("amount", amount)]);
      self.item(Item::AddGlass, label, String::new());
    }
  }

  fn timer(&mut self, module: Module, label: String, session: &Session) {
    let Some(status) = session
      .status
      .as_ref()
      .and_then(|status| status.module(module))
    else {
      return;
    };
    let fraction = session
      .config
      .as_ref()
      .and_then(|config| format::timer_fraction(status, config));
    self.rows.push(Row::Meter {
      label,
      fraction,
      value: format::timer(self.texts, status),
    });
  }

  fn water(&mut self, session: &Session) {
    if let Some(status) = &session.status {
      self.rows.push(Row::Meter {
        label: self.texts.tr("water.today"),
        fraction: format::water_fraction(status),
        value: format::water(self.texts, status),
      });
    }
  }

  fn overview(&mut self, session: &Session) {
    self.heading("overview.next");
    for module in Module::ALL {
      let label = self.texts.tr(format::module_key(module));
      self.timer(module, label, session);
    }
    self.water(session);
    self.blank();
    self.heading("overview.quick_actions");
    self.break_action(Module::Eye);
    self.break_action(Module::Movement);
    self.add_glass(session);
    let is_paused = session
      .status
      .as_ref()
      .is_some_and(|status| status.is_paused);
    if is_paused {
      self.action(Item::TogglePause, "action.resume");
    } else {
      self.action(Item::TogglePause, "action.pause");
      self.action(Item::PauseHour, "action.pause_hour");
    }
  }

  fn module(&mut self, module: Module, session: &Session) {
    self.text(format::module_detail_key(module));
    self.blank();
    self.timer(module, self.texts.tr("timer.next_in"), session);
    if module == Module::Hydration {
      self.water(session);
    }
    if let Some(status) = session
      .status
      .as_ref()
      .and_then(|status| status.module(module))
    {
      self
        .rows
        .push(Row::Text(format::completed_today(self.texts, status)));
    }
    self.blank();
    if module == Module::Hydration {
      self.add_glass(session);
      self.action(Item::AddOther, "water.add_other");
    } else {
      self.action(Item::StartBreak(module), "action.start_break");
    }
    self.blank();
    self.heading("page.settings");
    self.settings_of(Setting::of_module(module), session);
    if module == Module::Hydration {
      self.blank();
      self.heading("water.entries");
      if session.water.is_empty() {
        self.text("water.empty");
      }
      for entry in session.water.iter().rev() {
        self.item(
          Item::Entry(entry.id),
          format::water_entry_time(entry),
          phrases::millilitres(self.texts, entry.amount_ml),
        );
      }
    }
  }

  fn settings(&mut self, session: &Session) {
    self.heading("setting.group.general");
    self.settings_of(Setting::GENERAL, session);
    if let Some(is_enabled) = session.autostart.is_enabled {
      self.item(
        Item::Autostart,
        self.texts.tr("setting.autostart"),
        self
          .texts
          .tr(if is_enabled { "value.on" } else { "value.off" }),
      );
    }
    for module in Module::ALL {
      self.blank();
      self.heading(format::module_key(module));
      self.settings_of(Setting::of_module(module), session);
    }
    self.blank();
    self.heading("setting.group.data");
    self.action(Item::ClearData, "data.clear");
  }

  fn settings_of(&mut self, settings: &[Setting], session: &Session) {
    let Some(config) = &session.config else {
      return;
    };
    for setting in settings {
      self.item(
        Item::Setting(*setting),
        self.texts.tr(setting.label_key()),
        format::setting_value(self.texts, *setting, config),
      );
    }
  }
}
