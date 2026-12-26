//! The reminder card and the full-screen break.
//!
//! The process shows whatever the service has on screen and exits when that
//! is answered, here or anywhere else. It never takes the keyboard by itself:
//! typing in another window must not answer a reminder. Only a break the user
//! just started is given the keyboard, and Escape always leaves it.

use crate::widgets::{APPLICATION_ICON, button, column, icon, label, line, module_icon, primary};
use crate::{load_texts, on_events, run_application, style, wake_gtk_thread};
use argvus_theme_selector::picker;
use argvus_wellness_client::{ClientEvent, ClientRequest, ClientWorker, format};
use argvus_wellness_core::APPLICATION_ID;
use argvus_wellness_core::model::Stage;
use argvus_wellness_core::paths::Paths;
use argvus_wellness_core::phrases;
use argvus_wellness_core::texts::Texts;
use argvus_wellness_ipc::{Occurrence, Status};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, LayerShell};
use std::cell::{Cell, RefCell};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

const NAMESPACE: &str = "argvus-wellness";
const CARD_WIDTH: i32 = 540;
const CARD_MARGIN: i32 = 24;
const RING_SIZE: i32 = 260;
const RING_WIDTH: f64 = 10.0;
/// How often the ring moves. The numbers change once a second.
const FRAME: Duration = Duration::from_millis(100);

/// Shows the current occurrence. Fails when nothing could be shown, and the
/// service then uses a notification.
pub fn run() -> ExitCode {
  // Not unique: the service starts one at a time and knows when it ends.
  let application = gtk::Application::builder()
    .application_id(format!("{APPLICATION_ID}.Overlay"))
    .flags(gio::ApplicationFlags::NON_UNIQUE)
    .build();
  let has_failed = Rc::new(Cell::new(false));
  let failed = Rc::clone(&has_failed);
  application.connect_activate(move |application| {
    if let Err(error) = Overlay::start(application, Rc::clone(&failed)) {
      log::error!("cannot start: {error}");
      failed.set(true);
      application.quit();
    }
  });
  let code = run_application(&application);
  if has_failed.get() {
    ExitCode::FAILURE
  } else {
    code
  }
}

struct Overlay {
  application: gtk::Application,
  texts: Texts,
  worker: ClientWorker,
  events: Receiver<ClientEvent>,
  shown: RefCell<Option<Shown>>,
  has_failed: Rc<Cell<bool>>,
}

/// The windows of one occurrence.
struct Shown {
  occurrence: Occurrence,
  windows: Vec<gtk::Window>,
}

impl Overlay {
  fn start(
    application: &gtk::Application,
    has_failed: Rc<Cell<bool>>,
  ) -> Result<(), Box<dyn std::error::Error>> {
    let (worker, events) = ClientWorker::spawn(Paths::from_environment()?, wake_gtk_thread)?;
    let overlay = Rc::new(Self {
      application: application.clone(),
      texts: load_texts(),
      worker,
      events,
      shown: RefCell::default(),
      has_failed,
    });
    let handler = Rc::clone(&overlay);
    on_events(move || handler.drain());
    // The monitors of a break change with the cable.
    if let Some(display) = gdk::Display::default() {
      let watcher = Rc::downgrade(&overlay);
      display.monitors().connect_items_changed(move |_, _, _, _| {
        if let Some(overlay) = watcher.upgrade() {
          overlay.monitors_changed();
        }
      });
    }
    // There is no window until the service answered.
    let hold = application.hold();
    let keeper = Rc::clone(&overlay);
    application.connect_shutdown(move |_| {
      let _ = (&hold, &keeper);
    });
    Ok(())
  }

  fn drain(self: &Rc<Self>) {
    while let Ok(event) = self.events.try_recv() {
      match event {
        ClientEvent::Status(status) => self.show(&status),
        ClientEvent::Stopped => self.application.quit(),
        ClientEvent::Failed { request, .. } => {
          if self.shown.borrow().is_none() {
            self.has_failed.set(true);
            self.application.quit();
          } else {
            log::warn!("the service refused {request:?}");
          }
        }
        _ => {}
      }
    }
  }

  fn show(self: &Rc<Self>, status: &Status) {
    let Some(active) = status.active() else {
      self.application.quit();
      return;
    };
    if self
      .shown
      .borrow()
      .as_ref()
      .is_some_and(|shown| shown.occurrence == *active)
    {
      return;
    }
    let window = match active.stage {
      Stage::Reminder => self.card(active, status),
      Stage::Break => self.full_screen(active, status),
    };
    let previous = self.shown.replace(Some(Shown {
      occurrence: active.clone(),
      windows: vec![window.clone()],
    }));
    window.present();
    if let Some(previous) = previous {
      for window in previous.windows {
        window.destroy();
      }
    }
  }

  /// Draws a break again on the monitors there are now.
  fn monitors_changed(self: &Rc<Self>) {
    let is_break = self
      .shown
      .borrow()
      .as_ref()
      .is_some_and(|shown| shown.occurrence.stage == Stage::Break);
    if is_break && let Some(shown) = self.shown.take() {
      for window in shown.windows {
        window.destroy();
      }
      self.worker.send(ClientRequest::Refresh);
    }
  }

  // The card ----------------------------------------------------------------

  fn card(self: &Rc<Self>, active: &Occurrence, status: &Status) -> gtk::Window {
    let window = self.window(active);
    window.set_default_size(CARD_WIDTH, -1);
    window.set_resizable(false);
    if window.is_layer_window() {
      window.set_exclusive_zone(0);
      for edge in [Edge::Top, Edge::Right] {
        window.set_anchor(edge, true);
        window.set_margin(edge, CARD_MARGIN);
      }
    }
    let panel = column(14);
    panel.add_css_class("panel");
    panel.set_size_request(CARD_WIDTH, -1);

    let header = line(8);
    header.append(&icon(APPLICATION_ICON, 18));
    let name = label(&self.texts.tr("app.name"), &["detail"]);
    name.set_hexpand(true);
    header.append(&name);
    let close = self.action("", ClientRequest::Skip(active.id.clone()));
    close.set_icon_name("window-close-symbolic");
    close.set_css_classes(&["wellness-close"]);
    let skip = self.texts.tr("action.skip");
    close.set_tooltip_text(Some(&skip));
    close.update_property(&[gtk::accessible::Property::Label(&skip)]);
    header.append(&close);
    panel.append(&header);

    let body = line(16);
    body.append(&icon(module_icon(active.module), 40));
    body.append(&self.words(active, "wellness-heading", "detail"));
    panel.append(&body);

    let buttons = gtk::FlowBox::builder()
      .selection_mode(gtk::SelectionMode::None)
      .column_spacing(8)
      .row_spacing(8)
      .max_children_per_line(4)
      .build();
    let mut actions = Vec::new();
    if active.module.has_break() {
      actions.push(primary(self.action(
        &self.texts.tr("action.start_break"),
        ClientRequest::StartBreak(active.module),
      )));
    }
    let done = self.action(
      &phrases::done(&self.texts, active.module, status.glass_ml),
      ClientRequest::Complete(active.id.clone()),
    );
    if actions.is_empty() {
      done.add_css_class("wellness-primary");
    }
    actions.push(done);
    actions.push(self.action(
      &phrases::snooze(&self.texts, status.snooze_minutes),
      ClientRequest::Snooze(active.id.clone()),
    ));
    actions.push(self.action(&skip, ClientRequest::Skip(active.id.clone())));
    for action in &actions {
      buttons.insert(action, -1);
      // The button takes the focus, not the cell around it.
      if let Some(cell) = action.parent() {
        cell.set_focusable(false);
      }
    }
    panel.append(&buttons);
    window.set_child(Some(&panel));
    if let Some(first) = actions.first() {
      GtkWindowExt::set_focus(&window, Some(first));
    }
    window
  }

  // The break ---------------------------------------------------------------

  /// The break, on the monitor the compositor gives it: the one in use.
  fn full_screen(self: &Rc<Self>, active: &Occurrence, status: &Status) -> gtk::Window {
    let window = self.window(active);
    picker::fullscreen_backdrop(&window, &self.break_content(active, status));
    if !window.is_layer_window() {
      window.fullscreen();
      return window;
    }
    if active.is_manual {
      window.set_keyboard_mode(KeyboardMode::Exclusive);
    }
    let overlay = Rc::downgrade(self);
    window.connect_realize(move |window| {
      let overlay = overlay.clone();
      let is_covered = Cell::new(false);
      if let Some(surface) = window.surface() {
        surface.connect_enter_monitor(move |_, monitor| {
          if let Some(overlay) = overlay.upgrade()
            && !is_covered.replace(true)
          {
            overlay.cover_other_monitors(monitor);
          }
        });
      }
    });
    window
  }

  /// An empty backdrop on every monitor but `current`.
  fn cover_other_monitors(self: &Rc<Self>, current: &gdk::Monitor) {
    let Some(display) = gdk::Display::default() else {
      return;
    };
    let mut shown = self.shown.borrow_mut();
    let Some(shown) = shown.as_mut() else {
      return;
    };
    for monitor in display.monitors().iter::<gdk::Monitor>().flatten() {
      if monitor != *current {
        let backdrop = self.window(&shown.occurrence);
        backdrop.set_keyboard_mode(KeyboardMode::None);
        backdrop.set_monitor(Some(&monitor));
        picker::fullscreen_backdrop(&backdrop, &column(0));
        backdrop.present();
        shown.windows.push(backdrop);
      }
    }
  }

  fn break_content(self: &Rc<Self>, active: &Occurrence, status: &Status) -> gtk::Box {
    let content = column(28);
    content.set_halign(gtk::Align::Center);
    content.set_valign(gtk::Align::Center);
    content.append(&countdown_ring(active));
    let words = self.words(active, "wellness-break-title", "wellness-break-body");
    words.set_halign(gtk::Align::Center);
    let mut child = words.first_child();
    while let Some(widget) = child {
      widget.set_halign(gtk::Align::Center);
      child = widget.next_sibling();
    }
    content.append(&words);
    let buttons = line(12);
    buttons.set_halign(gtk::Align::Center);
    buttons.append(&self.action(
      &phrases::snooze(&self.texts, status.snooze_minutes),
      ClientRequest::Snooze(active.id.clone()),
    ));
    buttons.append(&self.action(
      &self.texts.tr("action.done"),
      ClientRequest::Complete(active.id.clone()),
    ));
    buttons.append(&self.action(
      &self.texts.tr("action.skip"),
      ClientRequest::Skip(active.id.clone()),
    ));
    content.append(&buttons);
    content
  }

  // Shared ------------------------------------------------------------------

  /// A themed surface above the other windows, or an ordinary window where
  /// the compositor has no layer-shell. Closing it or Escape skips.
  fn window(self: &Rc<Self>, active: &Occurrence) -> gtk::Window {
    let window = picker::window(NAMESPACE, &self.texts.tr("app.name"), &self.texts.locale());
    window.set_application(Some(&self.application));
    if window.is_layer_window() {
      window.set_keyboard_mode(KeyboardMode::OnDemand);
    }
    style::install(&window);
    let overlay = Rc::downgrade(self);
    let id = active.id.clone();
    let skip = move || {
      if let Some(overlay) = overlay.upgrade() {
        overlay.worker.send(ClientRequest::Skip(id.clone()));
      }
    };
    let on_close = skip.clone();
    window.connect_close_request(move |_| {
      on_close();
      glib::Propagation::Stop
    });
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, key, _, _| {
      if key == gdk::Key::Escape {
        skip();
        return glib::Propagation::Stop;
      }
      glib::Propagation::Proceed
    });
    window.add_controller(keys);
    window
  }

  fn action(self: &Rc<Self>, text: &str, request: ClientRequest) -> gtk::Button {
    let overlay = Rc::downgrade(self);
    button(text, move || {
      if let Some(overlay) = overlay.upgrade() {
        overlay.worker.send(request.clone());
      }
    })
  }

  fn words(&self, active: &Occurrence, title: &str, body: &str) -> gtk::Box {
    let words = phrases::reminder(&self.texts, active.module, active.stage);
    let column = column(4);
    column.set_accessible_role(gtk::AccessibleRole::Alert);
    column.append(&label(&words.title, &[title]));
    column.append(&label(&words.body, &[body]));
    column
  }
}

/// The time left, in a ring that empties.
fn countdown_ring(active: &Occurrence) -> gtk::Overlay {
  let (ends, length) = (
    active.ends_unix_ms,
    Duration::from_millis(active.length_ms.max(1)),
  );
  let ring = gtk::DrawingArea::builder()
    .content_width(RING_SIZE)
    .content_height(RING_SIZE)
    .css_classes(["wellness-ring"])
    .accessible_role(gtk::AccessibleRole::Presentation)
    .build();
  ring.set_draw_func(move |area, context, width, height| {
    let left = format::time_until(ends).as_secs_f64() / length.as_secs_f64();
    let color = area.color();
    let (red, green, blue) = (
      f64::from(color.red()),
      f64::from(color.green()),
      f64::from(color.blue()),
    );
    let center = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    let radius = center.0.min(center.1) - RING_WIDTH;
    let start = -std::f64::consts::FRAC_PI_2;
    context.set_line_width(RING_WIDTH);
    for (opacity, turns) in [(0.2, 1.0), (1.0, left.clamp(0.0, 1.0))] {
      context.set_source_rgba(red, green, blue, opacity);
      context.arc(
        center.0,
        center.1,
        radius,
        start,
        start + turns * std::f64::consts::TAU,
      );
      if let Err(error) = context.stroke() {
        log::debug!("cannot draw the ring: {error}");
      }
      context.new_path();
    }
  });
  let time = gtk::Label::builder()
    .css_classes(["wellness-ring-time"])
    .accessible_role(gtk::AccessibleRole::Timer)
    .build();
  let show_time = move |label: &gtk::Label| {
    let text = format::countdown(format::time_until(ends));
    if label.text() != text {
      label.set_text(&text);
    }
  };
  show_time(&time);
  let (weak_ring, weak_time) = (ring.downgrade(), time.downgrade());
  glib::timeout_add_local(FRAME, move || {
    let (Some(ring), Some(time)) = (weak_ring.upgrade(), weak_time.upgrade()) else {
      return glib::ControlFlow::Break;
    };
    ring.queue_draw();
    show_time(&time);
    glib::ControlFlow::Continue
  });
  let overlay = gtk::Overlay::builder()
    .child(&ring)
    .halign(gtk::Align::Center)
    .build();
  overlay.add_overlay(&time);
  overlay
}
