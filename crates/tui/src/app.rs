//! State and keys of the TUI.

use crate::rows::{self, Item, Row};
use argvus_tui::confirm::{ConfirmOutcome, ConfirmState};
use argvus_wellness_client::settings::{Change, Direction};
use argvus_wellness_client::{ClientRequest, Page, Session};
use argvus_wellness_core::texts::Texts;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

const HOUR_SECONDS: u32 = 3600;
/// Digits of the largest amount the service accepts.
const AMOUNT_DIGITS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
  Continue,
  Quit,
}

pub enum Screen {
  Main,
  Help,
  Confirm(Question, ConfirmState),
  Amount(AmountForm),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
  ClearData,
  RemoveEntry(i64),
}

/// Asks for an amount of water.
pub struct AmountForm {
  /// The entry to change; `None` adds one.
  pub entry: Option<i64>,
  pub text: String,
}

pub struct App {
  pub texts: Texts,
  pub session: Session,
  pub page: Page,
  pub screen: Screen,
  /// The chosen line. It stays chosen while other lines come and go; when it
  /// is no longer there the first one is.
  selected: Option<Item>,
  send: Box<dyn Fn(ClientRequest)>,
}

impl App {
  pub fn new(texts: Texts, send: impl Fn(ClientRequest) + 'static) -> Self {
    Self {
      texts,
      session: Session::default(),
      page: Page::default(),
      screen: Screen::Main,
      selected: None,
      send: Box::new(send),
    }
  }

  pub fn rows(&self) -> Vec<Row> {
    rows::of_page(self.page, &self.session, &self.texts)
  }

  /// The highlighted line among `rows`.
  pub fn selected(&self, rows: &[Row]) -> Option<Item> {
    let items = items(rows);
    self
      .selected
      .filter(|selected| items.contains(selected))
      .or_else(|| items.first().copied())
  }

  pub fn key(&mut self, key: KeyEvent) -> Flow {
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
      return Flow::Quit;
    }
    match &mut self.screen {
      Screen::Main => return self.main_key(key.code),
      Screen::Help => self.screen = Screen::Main,
      Screen::Confirm(question, state) => {
        let question = *question;
        match state.handle(key.code) {
          ConfirmOutcome::Pending => {}
          ConfirmOutcome::Cancelled => self.screen = Screen::Main,
          ConfirmOutcome::Confirmed => {
            self.screen = Screen::Main;
            (self.send)(match question {
              Question::ClearData => ClientRequest::ClearData,
              Question::RemoveEntry(id) => ClientRequest::RemoveWater(id),
            });
          }
        }
      }
      Screen::Amount(form) => match key.code {
        KeyCode::Esc => self.screen = Screen::Main,
        KeyCode::Backspace => drop(form.text.pop()),
        KeyCode::Char(digit) if digit.is_ascii_digit() && form.text.len() < AMOUNT_DIGITS => {
          form.text.push(digit);
        }
        KeyCode::Enter => self.save_amount(),
        _ => {}
      },
    }
    Flow::Continue
  }

  fn save_amount(&mut self) {
    let Screen::Amount(form) = &self.screen else {
      return;
    };
    // The service checks the limits; nothing typed keeps the form open.
    let Ok(amount) = form.text.parse() else {
      return;
    };
    (self.send)(match form.entry {
      Some(id) => ClientRequest::EditWater(id, amount),
      None => ClientRequest::AddWater(amount),
    });
    self.screen = Screen::Main;
  }

  fn main_key(&mut self, key: KeyCode) -> Flow {
    match key {
      KeyCode::Char('q' | 'Q') | KeyCode::Esc => return Flow::Quit,
      KeyCode::Char('?') | KeyCode::F(1) => self.screen = Screen::Help,
      KeyCode::Tab => self.page = self.page.next(),
      KeyCode::BackTab => self.page = self.page.previous(),
      KeyCode::F(5) => (self.send)(ClientRequest::Refresh),
      KeyCode::Char('p' | 'P') => self.toggle_pause(),
      KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
      KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
      KeyCode::Left | KeyCode::Char('h') => self.step(Direction::Down),
      KeyCode::Right | KeyCode::Char('l') => self.step(Direction::Up),
      KeyCode::Enter | KeyCode::Char(' ') => self.activate(),
      KeyCode::Delete | KeyCode::Char('d') => {
        if let Some(Item::Entry(id)) = self.selected(&self.rows()) {
          self.screen = Screen::Confirm(Question::RemoveEntry(id), ConfirmState::new());
        }
      }
      KeyCode::Char(digit) => {
        let page = digit
          .to_digit(10)
          .and_then(|digit| usize::try_from(digit).ok()?.checked_sub(1))
          .and_then(|index| Page::ALL.get(index));
        if let Some(page) = page {
          self.page = *page;
        }
      }
      _ => {}
    }
    Flow::Continue
  }

  fn move_selection(&mut self, offset: isize) {
    let rows = self.rows();
    let items = items(&rows);
    let index = self
      .selected(&rows)
      .and_then(|selected| items.iter().position(|item| *item == selected))
      .unwrap_or(0);
    let last = items.len().saturating_sub(1);
    self.selected = items
      .get(index.saturating_add_signed(offset).min(last))
      .copied();
  }

  fn step(&mut self, direction: Direction) {
    match self.selected(&self.rows()) {
      Some(Item::Setting(setting)) => {
        (self.send)(ClientRequest::ChangeSetting(
          setting,
          Change::Step(direction),
        ));
      }
      Some(Item::Autostart) => self.activate(),
      _ => {}
    }
  }

  fn activate(&mut self) {
    let Some(item) = self.selected(&self.rows()) else {
      return;
    };
    let status = self.session.status.as_ref();
    let occurrence = status
      .and_then(|status| status.active())
      .map(|active| active.id.clone());
    let request = match item {
      Item::Done => occurrence.map(ClientRequest::Complete),
      Item::Snooze => occurrence.map(ClientRequest::Snooze),
      Item::Skip => occurrence.map(ClientRequest::Skip),
      Item::StartBreak(module) => Some(ClientRequest::StartBreak(module)),
      Item::AddGlass => status.map(|status| ClientRequest::AddWater(status.glass_ml)),
      Item::PauseHour => Some(ClientRequest::Pause(HOUR_SECONDS)),
      Item::Autostart => {
        let is_enabled = self.session.autostart.is_enabled == Some(true);
        Some(ClientRequest::SetAutostart(!is_enabled))
      }
      Item::DeclineAutostart => Some(ClientRequest::DeclineAutostart),
      Item::StartService => Some(ClientRequest::Refresh),
      Item::TogglePause => return self.toggle_pause(),
      Item::Setting(_) => return self.step(Direction::Up),
      Item::AddOther => {
        self.screen = Screen::Amount(AmountForm {
          entry: None,
          text: String::new(),
        });
        return;
      }
      Item::Entry(id) => {
        let amount = self.session.water.iter().find(|entry| entry.id == id);
        self.screen = Screen::Amount(AmountForm {
          entry: Some(id),
          text: amount.map_or_else(String::new, |entry| entry.amount_ml.to_string()),
        });
        return;
      }
      Item::ClearData => {
        self.screen = Screen::Confirm(Question::ClearData, ConfirmState::new());
        return;
      }
    };
    if let Some(request) = request {
      (self.send)(request);
    }
  }

  fn toggle_pause(&mut self) {
    if let Some(status) = &self.session.status {
      (self.send)(if status.is_paused {
        ClientRequest::Resume
      } else {
        ClientRequest::Pause(0)
      });
    }
  }
}

fn items(rows: &[Row]) -> Vec<Item> {
  rows
    .iter()
    .filter_map(|row| match row {
      Row::Item { item, .. } => Some(*item),
      _ => None,
    })
    .collect()
}

#[cfg(test)]
pub mod tests {
  use super::*;
  use argvus_wellness_client::ClientEvent;
  use argvus_wellness_client::settings::Setting;
  use argvus_wellness_core::config::Config;
  use argvus_wellness_core::model::{Delivery, Module, Stage, TimerState};
  use argvus_wellness_ipc::{ModuleStatus, Occurrence, Problem, Status, WaterEntry};
  use std::cell::RefCell;
  use std::rc::Rc;

  pub fn status() -> Status {
    Status {
      is_paused: false,
      paused_until_unix_ms: 0,
      is_quiet: false,
      delivery: Delivery::Overlay,
      modules: Module::ALL
        .into_iter()
        .map(|module| ModuleStatus {
          module,
          state: TimerState::Held,
          due_unix_ms: 0,
          left_ms: 600_000,
          completed_today: 2,
        })
        .collect(),
      active: Vec::new(),
      water_today_ml: 1200,
      water_goal_ml: 2000,
      glass_ml: 250,
      snooze_minutes: 5,
      config_revision: 1,
      water_revision: 1,
      problem: Problem::None,
      problem_detail: String::new(),
    }
  }

  pub fn occurrence() -> Occurrence {
    Occurrence {
      id: "id".to_owned(),
      module: Module::Eye,
      stage: Stage::Reminder,
      is_manual: false,
      ends_unix_ms: 0,
      length_ms: 120_000,
    }
  }

  type Sent = Rc<RefCell<Vec<ClientRequest>>>;

  pub fn app() -> (App, Sent) {
    let sent = Sent::default();
    let outbox = Rc::clone(&sent);
    let mut app = App::new(Texts::load(), move |request| {
      outbox.borrow_mut().push(request);
    });
    app.session.apply(ClientEvent::Status(Box::new(status())));
    app.session.apply(ClientEvent::Config(Config::default()));
    app.session.apply(ClientEvent::Water(vec![WaterEntry {
      id: 7,
      amount_ml: 200,
      at_unix_ms: 0,
    }]));
    (app, sent)
  }

  fn press(app: &mut App, keys: &[KeyCode]) -> Flow {
    keys.iter().fold(Flow::Continue, |_, key| {
      app.key(KeyEvent::new(*key, KeyModifiers::NONE))
    })
  }

  #[test]
  fn a_setting_moves_with_the_arrows() {
    let (mut app, sent) = app();
    app.page = Page::Module(Module::Eye);
    press(&mut app, &[KeyCode::Down, KeyCode::Down, KeyCode::Right]);
    assert_eq!(
      sent.borrow().as_slice(),
      [ClientRequest::ChangeSetting(
        Setting::IntervalMinutes(Module::Eye),
        Change::Step(Direction::Up)
      )]
    );
  }

  #[test]
  fn an_entry_is_edited_and_removed_only_after_confirming() {
    let (mut app, sent) = app();
    app.page = Page::Module(Module::Hydration);
    app.selected = Some(Item::Entry(7));
    press(
      &mut app,
      &[
        KeyCode::Enter,
        KeyCode::Backspace,
        KeyCode::Char('x'),
        KeyCode::Char('5'),
        KeyCode::Enter,
      ],
    );
    press(&mut app, &[KeyCode::Delete, KeyCode::Enter]);
    assert_eq!(sent.borrow().as_slice(), [ClientRequest::EditWater(7, 205)]);
    press(&mut app, &[KeyCode::Delete, KeyCode::Up, KeyCode::Enter]);
    assert_eq!(sent.borrow().last(), Some(&ClientRequest::RemoveWater(7)));
  }

  #[test]
  fn the_reminder_on_screen_can_be_answered_from_every_page() {
    for page in Page::ALL {
      let (mut app, sent) = app();
      let mut with_reminder = status();
      with_reminder.active.push(occurrence());
      app
        .session
        .apply(ClientEvent::Status(Box::new(with_reminder)));
      app.page = page;
      press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
      assert_eq!(
        sent.borrow().as_slice(),
        [ClientRequest::Complete("id".to_owned())]
      );
    }
  }

  #[test]
  fn letters_work_and_escape_quits_only_from_the_main_screen() {
    let (mut app, sent) = app();
    press(&mut app, &[KeyCode::Char('p')]);
    assert_eq!(sent.borrow().as_slice(), [ClientRequest::Pause(0)]);
    assert_eq!(
      press(&mut app, &[KeyCode::Char('?'), KeyCode::Esc]),
      Flow::Continue
    );
    assert_eq!(press(&mut app, &[KeyCode::Esc]), Flow::Quit);
  }
}
