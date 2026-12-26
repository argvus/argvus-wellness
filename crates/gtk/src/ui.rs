//! The window and its behavior.

use crate::pages::{self, PageView, amount_input, whole};
use crate::widgets::{button, clear, column, heading, icon, label, line, page_icon, primary};
use crate::{style, wake_gtk_thread};
use argvus_theme_selector::picker;
use argvus_wellness_client::{
  ClientEvent, ClientRequest, ClientWorker, Notice, Page, Session, format,
};
use argvus_wellness_core::model::Stage;
use argvus_wellness_core::paths::Paths;
use argvus_wellness_core::phrases;
use argvus_wellness_core::texts::Texts;
use argvus_wellness_ipc::{Occurrence, WaterEntry};
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::mpsc::Receiver;

/// Child of the stack that asks before removing something, or for an amount.
const DIALOG: &str = "dialog";

pub struct Ui {
  window: gtk::ApplicationWindow,
  texts: Texts,
  worker: ClientWorker,
  events: Receiver<ClientEvent>,
  session: RefCell<Session>,
  /// Setting changes not answered by the service yet.
  saving: Cell<u32>,
  page: Cell<Page>,
  sidebar: gtk::ListBox,
  stack: gtk::Stack,
  views: Vec<PageView>,
  dialog: gtk::Box,
  notice: gtk::Label,
  offer: gtk::Box,
  start_service: gtk::Button,
  pause: gtk::Button,
  state: gtk::Label,
  do_not_disturb: gtk::Label,
  reminder: ReminderBanner,
}

/// The reminder on screen, which can be answered here too.
struct ReminderBanner {
  root: gtk::Box,
  title: gtk::Label,
  body: gtk::Label,
  remaining: gtk::Label,
  start: gtk::Button,
  done: gtk::Button,
  snooze: gtk::Button,
}

impl Ui {
  pub fn build(
    application: &gtk::Application,
    texts: Texts,
  ) -> Result<Rc<Self>, Box<dyn std::error::Error>> {
    let (worker, events) = ClientWorker::spawn(Paths::from_environment()?, wake_gtk_thread)?;
    worker.send(ClientRequest::ReadAutostart);
    let window = gtk::ApplicationWindow::builder()
      .application(application)
      .title("ARGVUS Wellness")
      .decorated(false)
      .build();
    let toplevel: &gtk::Window = window.upcast_ref();
    picker::style_toplevel(toplevel, &texts.locale());
    let (width, height) = picker::APPLICATION_WINDOW_SIZE;
    toplevel.set_default_size(width, height);
    style::install(toplevel);
    let panel = picker::panel(toplevel, &texts.tr("app.title"));

    let ui = Rc::new_cyclic(|ui: &Weak<Self>| {
      let on_click = |request: fn(&Session) -> Option<ClientRequest>| {
        let ui = ui.clone();
        move || {
          if let Some(ui) = ui.upgrade() {
            let request = request(&ui.session.borrow());
            if let Some(request) = request {
              ui.send(request);
            }
          }
        }
      };
      let views: Vec<_> = Page::ALL
        .iter()
        .map(|page| pages::build(*page, &texts, ui))
        .collect();
      let stack = gtk::Stack::builder().hexpand(true).vexpand(true).build();
      for (page, view) in Page::ALL.iter().zip(&views) {
        stack.add_named(&view.root, Some(page.label_key()));
      }
      let dialog = column(16);
      dialog.set_valign(gtk::Align::Center);
      dialog.set_halign(gtk::Align::Center);
      stack.add_named(&dialog, Some(DIALOG));

      let offer = line(12);
      offer.append(&primary(button(
        &texts.tr("setting.autostart"),
        on_click(|_| Some(ClientRequest::SetAutostart(true))),
      )));
      offer.append(&button(
        &texts.tr("autostart.decline"),
        on_click(|_| Some(ClientRequest::DeclineAutostart)),
      ));
      Self {
        window,
        worker,
        events,
        session: RefCell::default(),
        saving: Cell::new(0),
        page: Cell::default(),
        sidebar: sidebar(&texts),
        stack,
        views,
        dialog,
        notice: gtk::Label::builder()
          .xalign(0.0)
          .wrap(true)
          .hexpand(true)
          .accessible_role(gtk::AccessibleRole::Alert)
          .build(),
        offer,
        start_service: button(
          &texts.tr("action.start_service"),
          on_click(|_| Some(ClientRequest::Refresh)),
        ),
        pause: button("", on_click(pause_or_resume)),
        state: label("", &["wellness-label"]),
        do_not_disturb: label("", &["detail"]),
        reminder: ReminderBanner::build([
          button(
            &texts.tr("action.start_break"),
            on_click(|session| active(session).map(|o| ClientRequest::StartBreak(o.module))),
          ),
          button(
            "",
            on_click(|session| active(session).map(|o| ClientRequest::Complete(o.id.clone()))),
          ),
          button(
            "",
            on_click(|session| active(session).map(|o| ClientRequest::Snooze(o.id.clone()))),
          ),
          button(
            &texts.tr("action.skip"),
            on_click(|session| active(session).map(|o| ClientRequest::Skip(o.id.clone()))),
          ),
        ]),
        texts,
      }
    });
    ui.fill(&panel);
    ui.connect_signals();
    ui.render();
    Ok(ui)
  }

  pub fn present(&self) {
    self.window.present();
    if let Some(row) = self.sidebar.selected_row() {
      row.grab_focus();
    }
  }

  fn fill(&self, panel: &gtk::Box) {
    if let Some(header) = panel.first_child().and_downcast::<gtk::Box>() {
      let space = line(0);
      space.set_hexpand(true);
      header.append(&space);
      header.append(&self.pause);
    }
    let notices = line(12);
    notices.append(&self.notice);
    notices.append(&self.offer);
    notices.append(&self.start_service);
    panel.append(&notices);
    panel.append(&self.reminder.root);

    let body = line(20);
    body.append(&self.sidebar);
    body.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    body.append(&self.stack);
    panel.append(&body);

    let state = line(24);
    self.state.set_hexpand(true);
    state.append(&self.state);
    state.append(&self.do_not_disturb);
    panel.append(&state);
    let hint = |key: &str| self.texts.tr(key);
    picker::footer(
      panel,
      &[
        ("Ctrl+1–5", &hint("hint.page")),
        ("Tab", &hint("hint.move")),
        ("Enter", &hint("hint.select")),
        ("Ctrl+P", &hint("hint.pause")),
        ("Esc", &hint("hint.quit")),
      ],
    );
  }

  fn connect_signals(self: &Rc<Self>) {
    let ui = Rc::downgrade(self);
    self.sidebar.connect_row_selected(move |_, row| {
      if let (Some(ui), Some(row)) = (ui.upgrade(), row)
        && let Some(page) = usize::try_from(row.index())
          .ok()
          .and_then(|index| Page::ALL.get(index))
      {
        ui.show_page(*page);
      }
    });
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let ui = Rc::downgrade(self);
    keys.connect_key_pressed(move |_, key, _, modifiers| {
      ui.upgrade().map_or(glib::Propagation::Proceed, |ui| {
        ui.key_pressed(key, modifiers)
      })
    });
    self.window.add_controller(keys);
    // The countdowns are drawn from absolute times, once a second.
    let ui = Rc::downgrade(self);
    glib::timeout_add_seconds_local(1, move || {
      let Some(ui) = ui.upgrade() else {
        return glib::ControlFlow::Break;
      };
      ui.render();
      glib::ControlFlow::Continue
    });
  }

  fn key_pressed(&self, key: gdk::Key, modifiers: gdk::ModifierType) -> glib::Propagation {
    let is_control = modifiers.contains(gdk::ModifierType::CONTROL_MASK);
    match key {
      gdk::Key::Escape => {
        if self.is_asking() {
          self.close_dialog();
        } else {
          self.window.close();
        }
      }
      gdk::Key::F5 => self.send(ClientRequest::Refresh),
      gdk::Key::p | gdk::Key::P if is_control => {
        let request = pause_or_resume(&self.session.borrow());
        if let Some(request) = request {
          self.send(request);
        }
      }
      _ if is_control => {
        let row = key
          .to_unicode()
          .and_then(|digit| digit.to_digit(10))
          .and_then(|digit| i32::try_from(digit).ok())
          .and_then(|digit| self.sidebar.row_at_index(digit - 1));
        let Some(row) = row else {
          return glib::Propagation::Proceed;
        };
        self.sidebar.select_row(Some(&row));
        row.grab_focus();
      }
      _ => return glib::Propagation::Proceed,
    }
    glib::Propagation::Stop
  }

  pub fn send(&self, request: ClientRequest) {
    if matches!(request, ClientRequest::ChangeSetting(..)) {
      self.saving.set(self.saving.get() + 1);
    }
    self.worker.send(request);
  }

  /// Whether the service still has to answer a change of the settings.
  pub fn is_saving(&self) -> bool {
    self.saving.get() > 0
  }

  /// Applies every queued worker event, then draws once.
  pub fn drain(&self) {
    let mut has_changed = false;
    while let Ok(event) = self.events.try_recv() {
      has_changed = true;
      if let ClientEvent::Done(request) | ClientEvent::Failed { request, .. } = &event
        && matches!(request, ClientRequest::ChangeSetting(..))
      {
        self.saving.set(self.saving.get().saturating_sub(1));
      }
      self.session.borrow_mut().apply(event);
    }
    if has_changed {
      self.render();
    }
  }

  // Pages -------------------------------------------------------------------

  fn show_page(&self, page: Page) {
    self.page.set(page);
    self.stack.set_visible_child_name(page.label_key());
    self.render();
  }

  fn is_asking(&self) -> bool {
    self.stack.visible_child_name().as_deref() == Some(DIALOG)
  }

  fn close_dialog(&self) {
    self.show_page(self.page.get());
    if let Some(row) = self.sidebar.selected_row() {
      row.grab_focus();
    }
  }

  pub fn ask_clear_data(self: &Rc<Self>) {
    self.ask(
      "data.clear_title",
      &self.texts.tr("data.clear_message"),
      "data.clear",
      ClientRequest::ClearData,
    );
  }

  pub fn ask_remove_entry(self: &Rc<Self>, entry: WaterEntry) {
    let message = self.texts.tr_args(
      "water.remove_message",
      [
        ("amount", phrases::millilitres(&self.texts, entry.amount_ml)),
        ("time", format::water_entry_time(&entry)),
      ],
    );
    self.ask(
      "water.remove_title",
      &message,
      "action.remove",
      ClientRequest::RemoveWater(entry.id),
    );
  }

  /// Asks before `request`, with the focus on Cancel.
  fn ask(self: &Rc<Self>, title: &str, message: &str, accept: &str, request: ClientRequest) {
    clear(&self.dialog);
    self.dialog.append(&heading(&self.texts.tr(title)));
    self.dialog.append(&label(message, &["detail"]));
    let ui = Rc::downgrade(self);
    let accept = button(&self.texts.tr(accept), move || {
      if let Some(ui) = ui.upgrade() {
        ui.send(request.clone());
        ui.close_dialog();
      }
    });
    accept.add_css_class("wellness-danger");
    let cancel = self.dialog_buttons(&accept);
    self.stack.set_visible_child_name(DIALOG);
    cancel.grab_focus();
  }

  pub fn edit_entry(self: &Rc<Self>, entry: WaterEntry) {
    clear(&self.dialog);
    self
      .dialog
      .append(&heading(&self.texts.tr("water.edit_title")));
    self
      .dialog
      .append(&label(&self.texts.tr("water.amount"), &["detail"]));
    let amount = amount_input(&self.texts);
    amount.set_value(f64::from(entry.amount_ml));
    self.dialog.append(&amount);
    let (ui, input) = (Rc::downgrade(self), amount.clone());
    let save = primary(button(&self.texts.tr("action.save"), move || {
      if let Some(ui) = ui.upgrade() {
        input.update();
        ui.send(ClientRequest::EditWater(entry.id, whole(&input)));
        ui.close_dialog();
      }
    }));
    let accept = save.clone();
    amount.connect_local("activate", false, move |_| {
      accept.emit_clicked();
      None
    });
    self.dialog_buttons(&save);
    self.stack.set_visible_child_name(DIALOG);
    amount.grab_focus();
  }

  /// Adds Cancel and `accept` to the dialog; returns Cancel.
  fn dialog_buttons(self: &Rc<Self>, accept: &gtk::Button) -> gtk::Button {
    let ui = Rc::downgrade(self);
    let cancel = button(&self.texts.tr("action.cancel"), move || {
      if let Some(ui) = ui.upgrade() {
        ui.close_dialog();
      }
    });
    let buttons = line(12);
    buttons.append(&cancel);
    buttons.append(accept);
    self.dialog.append(&buttons);
    cancel
  }

  // Rendering ---------------------------------------------------------------

  fn render(&self) {
    let session = self.session.borrow();
    let status = session.status.as_ref();
    let notice = session.notice();
    let is_error = matches!(notice, Some(Notice::Error(_)));
    let text = match notice {
      Some(Notice::Error(key) | Notice::Info(key)) => self.texts.tr(key),
      None => String::new(),
    };
    if self.notice.text() != text {
      self.notice.set_text(&text);
    }
    self.notice.set_visible(!text.is_empty());
    if is_error {
      self.notice.add_css_class("wellness-error");
    } else {
      self.notice.remove_css_class("wellness-error");
    }
    self
      .offer
      .set_visible(notice == Some(Notice::Info("autostart.offer")));
    self.start_service.set_visible(status.is_none());

    self.pause.set_visible(status.is_some());
    self.do_not_disturb.set_visible(status.is_some());
    self.state.set_text(&format::service(&self.texts, status));
    if let Some(status) = status {
      self.pause.set_label(&self.texts.tr(if status.is_paused {
        "action.resume"
      } else {
        "action.pause"
      }));
      self
        .do_not_disturb
        .set_text(&format::do_not_disturb(&self.texts, status));
    }
    self.reminder.update(&session, &self.texts);
    if let Some(view) = self.views.get(self.page.get().index()) {
      view.update(&session, &self.texts);
    }
  }
}

impl ReminderBanner {
  fn build([start, done, snooze, skip]: [gtk::Button; 4]) -> Self {
    let root = line(12);
    root.add_css_class("wellness-card");
    root.add_css_class("wellness-now");
    let words = column(4);
    words.set_hexpand(true);
    let title = heading("");
    let body = label("", &["detail"]);
    let remaining = label("", &["detail"]);
    words.append(&title);
    words.append(&body);
    words.append(&remaining);
    root.append(&words);
    done.add_css_class("wellness-primary");
    for button in [&start, &done, &snooze, &skip] {
      button.set_valign(gtk::Align::Center);
      root.append(button);
    }
    Self {
      root,
      title,
      body,
      remaining,
      start,
      done,
      snooze,
    }
  }

  fn update(&self, session: &Session, texts: &Texts) {
    let Some((status, active)) = session
      .status
      .as_ref()
      .and_then(|status| Some((status, status.active()?)))
    else {
      self.root.set_visible(false);
      return;
    };
    let words = phrases::reminder(texts, active.module, active.stage);
    self.title.set_text(&words.title);
    self.body.set_text(&words.body);
    let left = format::countdown(format::time_until(active.ends_unix_ms));
    self
      .remaining
      .set_text(&texts.tr_args("break.remaining", [("time", left)]));
    self
      .start
      .set_visible(active.module.has_break() && active.stage == Stage::Reminder);
    self
      .done
      .set_label(&phrases::done(texts, active.module, status.glass_ml));
    self
      .snooze
      .set_label(&phrases::snooze(texts, status.snooze_minutes));
    self.root.set_visible(true);
  }
}

fn active(session: &Session) -> Option<&Occurrence> {
  session.status.as_ref()?.active()
}

fn pause_or_resume(session: &Session) -> Option<ClientRequest> {
  Some(if session.status.as_ref()?.is_paused {
    ClientRequest::Resume
  } else {
    ClientRequest::Pause(0)
  })
}

fn sidebar(texts: &Texts) -> gtk::ListBox {
  let list = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Browse)
    .width_request(230)
    .build();
  list.update_property(&[gtk::accessible::Property::Label(&texts.tr("page.list"))]);
  for page in Page::ALL {
    let content = line(12);
    content.append(&icon(page_icon(page), 18));
    content.append(&label(&texts.tr(page.label_key()), &["row-title"]));
    list.append(&gtk::ListBoxRow::builder().child(&content).build());
  }
  list.select_row(list.row_at_index(0).as_ref());
  list
}
