//! The pages of the window. They are built once; `update` writes the current
//! state into them, so the focus and what is being typed stay in place.

use crate::ui::Ui;
use crate::widgets::{
  bar, button, clear, column, heading, icon, label, line, module_icon, primary,
};
use argvus_wellness_client::settings::{Change, Setting, Value};
use argvus_wellness_client::{ClientRequest, Page, Session, format};
use argvus_wellness_core::config::Config;
use argvus_wellness_core::model::{Delivery, Module};
use argvus_wellness_core::phrases;
use argvus_wellness_core::texts::Texts;
use argvus_wellness_ipc::WaterEntry;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

const HOUR_SECONDS: u32 = 3600;
/// Most a single entry can hold, as in the service.
pub const LARGEST_AMOUNT: f64 = 5000.0;
pub const AMOUNT_STEP: f64 = 50.0;

type Update = Box<dyn Fn(&Session, &Texts)>;

pub struct PageView {
  pub root: gtk::ScrolledWindow,
  updates: Vec<Update>,
}

impl PageView {
  pub fn update(&self, session: &Session, texts: &Texts) {
    for update in &self.updates {
      update(session, texts);
    }
  }
}

pub fn build(page: Page, texts: &Texts, ui: &Weak<Ui>) -> PageView {
  let mut builder = Builder {
    content: column(16),
    texts,
    ui,
    updates: Vec::new(),
  };
  match page {
    Page::Overview => builder.overview(),
    Page::Module(module) => builder.module(module),
    Page::Settings => builder.settings(),
  }
  builder.content.set_margin_end(12);
  builder.content.set_margin_start(4);
  builder.content.set_margin_top(4);
  builder.content.set_margin_bottom(4);
  PageView {
    root: gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .vexpand(true)
      .hexpand(true)
      .child(&builder.content)
      .build(),
    updates: builder.updates,
  }
}

struct Builder<'a> {
  content: gtk::Box,
  texts: &'a Texts,
  ui: &'a Weak<Ui>,
  updates: Vec<Update>,
}

impl Builder<'_> {
  fn overview(&mut self) {
    self
      .content
      .append(&heading(&self.texts.tr("overview.next")));
    let cards = gtk::Box::builder().spacing(12).homogeneous(true).build();
    for module in Module::ALL {
      let card = self.timer_card(module, &self.texts.tr(format::module_key(module)));
      cards.append(&card);
    }
    self.content.append(&cards);
    let water = self.water_card();
    self.content.append(&water);

    self
      .content
      .append(&heading(&self.texts.tr("overview.quick_actions")));
    let actions = line(12);
    for module in [Module::Eye, Module::Movement] {
      let text = format!(
        "{} · {}",
        self.texts.tr("action.start_break"),
        self.texts.tr(format::module_key(module))
      );
      actions.append(&self.request_button(&text, ClientRequest::StartBreak(module)));
    }
    actions.append(&self.add_glass_button());
    let pause_hour = self.request_button(
      &self.texts.tr("action.pause_hour"),
      ClientRequest::Pause(HOUR_SECONDS),
    );
    actions.append(&pause_hour);
    self.updates.push(Box::new(move |session, _| {
      let is_paused = session
        .status
        .as_ref()
        .is_some_and(|status| status.is_paused);
      pause_hour.set_visible(!is_paused);
    }));
    self.content.append(&actions);
  }

  fn module(&mut self, module: Module) {
    self
      .content
      .append(&heading(&self.texts.tr(format::module_key(module))));
    self.content.append(&label(
      &self.texts.tr(format::module_detail_key(module)),
      &["detail"],
    ));
    let cards = gtk::Box::builder().spacing(12).homogeneous(true).build();
    cards.append(&self.timer_card(module, &self.texts.tr("timer.next_in")));
    if module == Module::Hydration {
      cards.append(&self.water_card());
    }
    self.content.append(&cards);

    let actions = line(12);
    if module == Module::Hydration {
      actions.append(&primary(self.add_glass_button()));
      self.other_amount(&actions);
    } else {
      actions.append(&primary(self.request_button(
        &self.texts.tr("action.start_break"),
        ClientRequest::StartBreak(module),
      )));
    }
    self.content.append(&actions);

    self
      .content
      .append(&heading(&self.texts.tr("page.settings")));
    self.setting_rows(Setting::of_module(module));
    if module == Module::Hydration {
      self.entries();
    }
  }

  fn settings(&mut self) {
    self
      .content
      .append(&heading(&self.texts.tr("setting.group.general")));
    let general = self.setting_rows(Setting::GENERAL);
    general.append(&self.autostart_row());
    for module in Module::ALL {
      self
        .content
        .append(&heading(&self.texts.tr(format::module_key(module))));
      self.setting_rows(Setting::of_module(module));
    }
    self
      .content
      .append(&heading(&self.texts.tr("setting.group.data")));
    let ui = self.ui.clone();
    let clear_data = button(&self.texts.tr("data.clear"), move || {
      if let Some(ui) = ui.upgrade() {
        ui.ask_clear_data();
      }
    });
    clear_data.add_css_class("wellness-danger");
    clear_data.set_halign(gtk::Align::Start);
    self.content.append(&clear_data);
  }

  fn request_button(&self, text: &str, request: ClientRequest) -> gtk::Button {
    let ui = self.ui.clone();
    button(text, move || {
      if let Some(ui) = ui.upgrade() {
        ui.send(request.clone());
      }
    })
  }

  /// The countdown of a module, how much of it passed, and today's answers.
  fn timer_card(&mut self, module: Module, title: &str) -> gtk::Box {
    let card = card(module_icon(module), title);
    let value = label("", &["wellness-value"]);
    let progress = bar();
    let done = label("", &["detail"]);
    card.append(&value);
    card.append(&progress);
    card.append(&done);
    self.updates.push(Box::new(move |session, texts| {
      let status = session
        .status
        .as_ref()
        .and_then(|status| status.module(module));
      let Some(status) = status else {
        value.set_text("–");
        progress.set_value(0.0);
        done.set_text("");
        return;
      };
      value.set_text(&format::timer(texts, status));
      let fraction = session
        .config
        .as_ref()
        .and_then(|config| format::timer_fraction(status, config));
      progress.set_value(fraction.unwrap_or(0.0));
      done.set_text(&format::completed_today(texts, status));
    }));
    card
  }

  fn water_card(&mut self) -> gtk::Box {
    let card = card(
      module_icon(Module::Hydration),
      &self.texts.tr("water.today"),
    );
    let value = label("", &["wellness-value"]);
    let progress = bar();
    card.append(&value);
    card.append(&progress);
    self.updates.push(Box::new(move |session, texts| {
      let Some(status) = &session.status else {
        value.set_text("–");
        return;
      };
      value.set_text(&format::water(texts, status));
      let fraction = format::water_fraction(status);
      progress.set_visible(fraction.is_some());
      progress.set_value(fraction.unwrap_or(0.0));
    }));
    card
  }

  fn add_glass_button(&mut self) -> gtk::Button {
    let glass = Rc::new(Cell::new(0));
    let (ui, amount) = (self.ui.clone(), Rc::clone(&glass));
    let add = button("", move || {
      if let Some(ui) = ui.upgrade()
        && amount.get() > 0
      {
        ui.send(ClientRequest::AddWater(amount.get()));
      }
    });
    let shown = add.clone();
    self.updates.push(Box::new(move |session, texts| {
      if let Some(status) = &session.status {
        glass.set(status.glass_ml);
        let amount = phrases::millilitres(texts, status.glass_ml);
        shown.set_label(&texts.tr_args("action.add_glass", [("amount", amount)]));
      }
    }));
    add
  }

  fn other_amount(&self, actions: &gtk::Box) {
    let amount = amount_input(self.texts);
    amount.set_value(AMOUNT_STEP);
    let (ui, input) = (self.ui.clone(), amount.clone());
    let add = button(&self.texts.tr("water.add_other"), move || {
      if let Some(ui) = ui.upgrade() {
        ui.send(ClientRequest::AddWater(whole(&input)));
      }
    });
    actions.append(&amount);
    actions.append(&add);
  }

  /// The entries of today, newest first. Rebuilt only when they change.
  fn entries(&mut self) {
    self
      .content
      .append(&heading(&self.texts.tr("water.entries")));
    let list = column(8);
    self.content.append(&list);
    let shown: RefCell<Option<Vec<WaterEntry>>> = RefCell::new(None);
    let ui = self.ui.clone();
    self.updates.push(Box::new(move |session, texts| {
      if shown.borrow().as_ref() == Some(&session.water) {
        return;
      }
      clear(&list);
      if session.water.is_empty() {
        list.append(&label(&texts.tr("water.empty"), &["detail"]));
      }
      for entry in session.water.iter().rev() {
        list.append(&entry_row(entry, texts, &ui));
      }
      *shown.borrow_mut() = Some(session.water.clone());
    }));
  }

  fn setting_rows(&mut self, settings: &[Setting]) -> gtk::Box {
    let group = card_box();
    let units = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
    for setting in settings {
      let text = self.texts.tr(setting.label_key());
      let (control, unit) = self.setting_control(*setting);
      let row = setting_row(&text, &control);
      if matches!(setting.value(&Config::default()), Value::Number(_)) {
        units.add_widget(&unit);
        row.append(&unit);
      }
      group.append(&row);
    }
    self.content.append(&group);
    group
  }

  /// The widget of a setting, followed by its unit.
  fn setting_control(&mut self, setting: Setting) -> (gtk::Widget, gtk::Label) {
    let control = Control::new(setting, self.texts);
    let is_updating = Rc::new(Cell::new(false));
    let (ui, guard) = (self.ui.clone(), Rc::clone(&is_updating));
    control.connect_changed(move |value| {
      if !guard.get()
        && let Some(ui) = ui.upgrade()
      {
        ui.send(ClientRequest::ChangeSetting(setting, Change::Set(value)));
      }
    });
    let widget = control.widget();
    let unit = label("", &["detail"]);
    let (ui, shown_unit) = (self.ui.clone(), unit.clone());
    self.updates.push(Box::new(move |session, texts| {
      // An older value must not replace what the user is still changing.
      let is_settled = ui.upgrade().is_none_or(|ui| !ui.is_saving());
      if let Some(config) = &session.config
        && is_settled
      {
        is_updating.set(true);
        control.show(config);
        is_updating.set(false);
        shown_unit.set_text(&format::setting_unit(texts, setting, config));
      }
    }));
    (widget, unit)
  }

  fn autostart_row(&mut self) -> gtk::Box {
    let switch = switch();
    let is_updating = Rc::new(Cell::new(false));
    let (ui, guard) = (self.ui.clone(), Rc::clone(&is_updating));
    switch.connect_active_notify(move |switch| {
      if !guard.get()
        && let Some(ui) = ui.upgrade()
      {
        ui.send(ClientRequest::SetAutostart(switch.is_active()));
      }
    });
    let row = setting_row(&self.texts.tr("setting.autostart"), switch.upcast_ref());
    let shown = row.clone();
    self.updates.push(Box::new(move |session, _| {
      shown.set_visible(session.autostart.is_enabled.is_some());
      is_updating.set(true);
      switch.set_active(session.autostart.is_enabled == Some(true));
      is_updating.set(false);
    }));
    row
  }
}

/// The widget that edits a setting, by the kind of its value.
enum Control {
  Toggle(Setting, gtk::Switch),
  Number(Setting, gtk::SpinButton),
  Delivery(gtk::DropDown),
}

impl Control {
  fn new(setting: Setting, texts: &Texts) -> Self {
    match setting.value(&Config::default()) {
      Value::Toggle(_) => Self::Toggle(setting, switch()),
      Value::Number(number) => {
        let input = gtk::SpinButton::with_range(
          f64::from(*number.range.start()),
          f64::from(*number.range.end()),
          f64::from(number.step),
        );
        input.set_tooltip_text(Some(&format!(
          "{} – {}",
          texts.tr_args(
            number.format_key,
            [("value", number.range.start().to_string())]
          ),
          texts.tr_args(
            number.format_key,
            [("value", number.range.end().to_string())]
          ),
        )));
        Self::Number(setting, input)
      }
      Value::Delivery(_) => {
        let names = Delivery::ALL.map(|delivery| format::delivery(texts, delivery));
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        Self::Delivery(gtk::DropDown::from_strings(&names))
      }
    }
  }

  fn widget(&self) -> gtk::Widget {
    match self {
      Self::Toggle(_, switch) => switch.clone().upcast(),
      Self::Number(_, input) => input.clone().upcast(),
      Self::Delivery(choice) => choice.clone().upcast(),
    }
  }

  fn connect_changed(&self, on_change: impl Fn(Value) + 'static) {
    match self {
      Self::Toggle(_, switch) => {
        switch.connect_active_notify(move |switch| on_change(Value::Toggle(switch.is_active())));
      }
      Self::Number(setting, input) => {
        let setting = *setting;
        input.connect_value_changed(move |input| {
          if let Value::Number(number) = setting.value(&Config::default()) {
            on_change(Value::Number(argvus_wellness_client::settings::Number {
              value: whole(input),
              ..number
            }));
          }
        });
      }
      Self::Delivery(choice) => {
        choice.connect_selected_notify(move |choice| {
          let selected = usize::try_from(choice.selected()).unwrap_or(usize::MAX);
          if let Some(delivery) = Delivery::ALL.get(selected) {
            on_change(Value::Delivery(*delivery));
          }
        });
      }
    }
  }

  fn show(&self, config: &Config) {
    match self {
      Self::Toggle(setting, switch) => {
        if let Value::Toggle(is_on) = setting.value(config) {
          switch.set_active(is_on);
        }
      }
      Self::Number(setting, input) => {
        if let Value::Number(number) = setting.value(config) {
          input.set_value(f64::from(number.value));
        }
      }
      Self::Delivery(choice) => {
        let index = Delivery::ALL
          .iter()
          .position(|delivery| *delivery == config.delivery)
          .and_then(|index| u32::try_from(index).ok());
        if let Some(index) = index {
          choice.set_selected(index);
        }
      }
    }
  }
}

pub fn amount_input(texts: &Texts) -> gtk::SpinButton {
  let input = gtk::SpinButton::with_range(1.0, LARGEST_AMOUNT, AMOUNT_STEP);
  input.set_valign(gtk::Align::Center);
  input.update_property(&[gtk::accessible::Property::Label(&texts.tr("water.amount"))]);
  input
}

/// The value of a number field whose range has no negative number.
pub fn whole(input: &gtk::SpinButton) -> u32 {
  u32::try_from(input.value_as_int()).unwrap_or(0)
}

fn switch() -> gtk::Switch {
  gtk::Switch::builder().valign(gtk::Align::Center).build()
}

fn card_box() -> gtk::Box {
  let card = column(10);
  card.add_css_class("wellness-card");
  card
}

fn card(icon_name: &str, title: &str) -> gtk::Box {
  let card = card_box();
  let header = line(8);
  header.append(&icon(icon_name, 18));
  header.append(&label(title, &["wellness-label"]));
  card.append(&header);
  card
}

fn setting_row(text: &str, control: &gtk::Widget) -> gtk::Box {
  let row = line(16);
  let name = label(text, &[]);
  name.set_hexpand(true);
  row.append(&name);
  control.update_property(&[gtk::accessible::Property::Label(text)]);
  row.append(control);
  row
}

fn entry_row(entry: &WaterEntry, texts: &Texts, ui: &Weak<Ui>) -> gtk::Box {
  let entry = *entry;
  let row = line(12);
  row.append(&label(&format::water_entry_time(&entry), &["detail"]));
  let amount = label(
    &phrases::millilitres(texts, entry.amount_ml),
    &["row-title"],
  );
  amount.set_hexpand(true);
  row.append(&amount);
  let editor = ui.clone();
  row.append(&button(&texts.tr("action.edit"), move || {
    if let Some(ui) = editor.upgrade() {
      ui.edit_entry(entry);
    }
  }));
  let remover = ui.clone();
  row.append(&button(&texts.tr("action.remove"), move || {
    if let Some(ui) = remover.upgrade() {
      ui.ask_remove_entry(entry);
    }
  }));
  row
}
