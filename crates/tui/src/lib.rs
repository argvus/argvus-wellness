//! Terminal interface of ARGVUS Wellness.
//!
//! Same state, actions and settings as the GTK window (they come from
//! `argvus-wellness-client`), drawn with the shared ARGVUS Ratatui chrome.

mod app;
mod draw;
mod rows;

use app::{App, Flow};
use argvus_theme::LiveTheme;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use argvus_wellness_client::{ClientRequest, ClientWorker};
use argvus_wellness_core::paths::Paths;
use argvus_wellness_core::texts::Texts;
use crossterm::event::{self, Event, KeyEventKind};
use std::time::{Duration, Instant};

/// How long the loop waits for a key before it checks the service events.
const TICK: Duration = Duration::from_millis(100);
/// How often the countdowns are drawn again.
const SECOND: Duration = Duration::from_secs(1);

/// Runs the TUI until the user quits.
pub fn run() -> std::io::Result<()> {
  let paths = Paths::from_environment().map_err(std::io::Error::other)?;
  // The loop polls the event queue every tick, so the worker needs no wake-up.
  let (worker, events) = ClientWorker::spawn(paths, || {})?;
  worker.send(ClientRequest::ReadAutostart);
  let mut app = App::new(Texts::load(), move |request| worker.send(request));
  let mut theme = LiveTheme::default();
  install_panic_hook();
  let mut guard = TerminalGuard::new()?;
  let mut drawn_at: Option<Instant> = None;
  loop {
    while let Ok(event) = events.try_recv() {
      app.session.apply(event);
      drawn_at = None;
    }
    if theme.refresh() || drawn_at.is_none_or(|drawn| drawn.elapsed() >= SECOND) {
      guard
        .terminal_mut()
        .draw(|frame| draw::draw(frame, &app, &theme))?;
      drawn_at = Some(Instant::now());
    }
    if !event::poll(TICK)? {
      continue;
    }
    match event::read()? {
      Event::Key(key) if key.kind != KeyEventKind::Release => {
        if app.key(key) == Flow::Quit {
          return Ok(());
        }
      }
      Event::Resize(..) => {}
      _ => continue,
    }
    drawn_at = None;
  }
}
