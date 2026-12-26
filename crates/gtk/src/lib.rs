//! GTK 4 window and reminder overlay of ARGVUS Wellness.
//!
//! The window is a regular application window themed with the shared ARGVUS
//! picker frame. The overlay is a process of its own, started by the service.
//! Everything they show comes from `argvus-wellness-client`.

mod overlay;
mod pages;
mod style;
mod ui;
mod widgets;

use argvus_wellness_core::APPLICATION_ID;
use argvus_wellness_core::texts::Texts;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;

pub use overlay::run as run_overlay;

thread_local! {
  /// Runs on the GTK thread when the client worker queued events.
  static EVENT_HANDLER: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
}

/// Called by the worker threads: hands the wake-up to the GTK thread.
fn wake_gtk_thread() {
  glib::MainContext::default().invoke(|| {
    let handler = EVENT_HANDLER.with(|slot| slot.borrow().clone());
    if let Some(handler) = handler {
      handler();
    }
  });
}

fn on_events(handler: impl Fn() + 'static) {
  EVENT_HANDLER.with(|slot| *slot.borrow_mut() = Some(Rc::new(handler)));
}

/// Opens the window and returns when it closes.
pub fn run() -> ExitCode {
  let application = gtk::Application::builder()
    .application_id(APPLICATION_ID)
    .build();
  application.connect_activate(|application| {
    // A second launch raises the open window instead of opening another one.
    if let Some(window) = application.active_window() {
      window.present();
      return;
    }
    match ui::Ui::build(application, load_texts()) {
      Ok(ui) => {
        let handler = Rc::clone(&ui);
        on_events(move || handler.drain());
        ui.present();
      }
      Err(error) => {
        log::error!("cannot start: {error}");
        application.quit();
      }
    }
  });
  run_application(&application)
}

/// The texts, with the widgets set to their direction.
fn load_texts() -> Texts {
  let texts = Texts::load();
  if texts.is_right_to_left() {
    gtk::Widget::set_default_direction(gtk::TextDirection::Rtl);
  }
  texts
}

fn run_application(application: &impl IsA<gio::Application>) -> ExitCode {
  // The command line was parsed already; GTK must not read it again.
  if application.run_with_args::<&str>(&[]) == glib::ExitCode::SUCCESS {
    ExitCode::SUCCESS
  } else {
    ExitCode::FAILURE
  }
}
