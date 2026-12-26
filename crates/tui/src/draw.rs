//! Rendering of the TUI.

use crate::app::{AmountForm, App, Question, Screen};
use crate::rows::{Item, Row};
use argvus_theme::Theme;
use argvus_tui::chrome::{centered, draw_help, draw_live_header, draw_too_small};
use argvus_tui::confirm::{ConfirmDialog, ConfirmState, draw_confirm};
use argvus_tui::picker::{self, footer};
use argvus_tui::text::display_width;
use argvus_wellness_client::{Notice, Page, format};
use argvus_wellness_core::phrases;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap};

/// Width from which the pages are a sidebar; below it they are tabs.
const SIDEBAR_FROM: u16 = 90;
const SIDEBAR_WIDTH: u16 = 26;
/// The content does not spread over a very wide terminal.
const CONTENT_WIDTH: u16 = 84;
const LABEL_WIDTH: usize = 24;
const BAR_WIDTH: usize = 20;

pub fn draw(frame: &mut Frame, app: &App, theme: &Theme) {
  let area = frame.area();
  frame.render_widget(Block::new().bg(theme.background).fg(theme.foreground), area);
  let texts = &app.texts;
  if area.width < argvus_tui::MIN_WIDTH || area.height < argvus_tui::MIN_HEIGHT {
    draw_too_small(
      frame,
      area,
      theme,
      &texts.tr("tui.too_small"),
      &texts.tr("tui.minimum"),
      &texts.tr("tui.current"),
    );
    return;
  }
  let [header, notice, body, footer_area] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Length(1),
    Constraint::Fill(1),
    Constraint::Length(2),
  ])
  .areas(area.inner(Margin::new(1, 0)));
  let state = format::service(texts, app.session.status.as_ref());
  draw_live_header(frame, header, theme, &texts.tr("app.title"), Some(&state));
  draw_notice(frame, notice, app, theme);

  let content = if body.width >= SIDEBAR_FROM {
    let [sidebar, _, content] = Layout::horizontal([
      Constraint::Length(SIDEBAR_WIDTH),
      Constraint::Length(2),
      Constraint::Fill(1),
    ])
    .areas(body);
    draw_sidebar(frame, sidebar, app, theme);
    content
  } else {
    let [tabs, _, content] = Layout::vertical([
      Constraint::Length(1),
      Constraint::Length(1),
      Constraint::Fill(1),
    ])
    .areas(body);
    draw_tabs(frame, tabs, app, theme);
    content
  };
  draw_rows(frame, content, app, theme);
  draw_footer(frame, footer_area, app, theme);

  match &app.screen {
    Screen::Main => {}
    Screen::Help => draw_help(frame, area, theme, &texts.tr("tui.help"), &help(app)),
    Screen::Confirm(question, state) => draw_question(frame, area, app, theme, *question, state),
    Screen::Amount(form) => draw_amount(frame, area, app, theme, form),
  }
}

/// A problem, an offer, or do not disturb while it holds the reminders.
fn draw_notice(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let texts = &app.texts;
  let (text, color) = match app.session.notice() {
    Some(Notice::Error(key)) => (texts.tr(key), theme.error),
    Some(Notice::Info(key)) => (texts.tr(key), theme.accent),
    None => match &app.session.status {
      Some(status) if status.is_quiet => (format::do_not_disturb(texts, status), theme.warning),
      _ => return,
    },
  };
  frame.render_widget(
    Paragraph::new(text).fg(color),
    area.inner(Margin::new(1, 0)),
  );
}

fn draw_sidebar(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let rows = Page::ALL.map(|page| Line::from(app.texts.tr(page.label_key())));
  picker::results(frame, area, theme, rows, Some(app.page.index()));
}

/// The tabs, starting later when the current one would not fit.
fn draw_tabs(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let labels = Page::ALL.map(|page| app.texts.tr(page.label_key()));
  let current = app.page.index();
  // Every label has one space on each side and two between it and the next.
  let end: usize = labels[..=current]
    .iter()
    .map(|label| display_width(label) + 4)
    .sum();
  let hidden = end.saturating_sub(usize::from(area.width));
  frame.render_widget(
    Paragraph::new(picker::tabs(theme, labels, current))
      .scroll((0, u16::try_from(hidden).unwrap_or(0))),
    area,
  );
}

fn draw_rows(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let area = Rect {
    width: area.width.min(CONTENT_WIDTH),
    ..area
  };
  let rows = app.rows();
  let selected = app.selected(&rows);
  let chosen = rows
    .iter()
    .position(|row| matches!(row, Row::Item { item, .. } if Some(*item) == selected))
    .unwrap_or(0);
  let height = usize::from(area.height);
  // Keeps the lines around the chosen one in view, and the top when it fits.
  let first = (chosen + height / 2 + 1)
    .saturating_sub(height)
    .min(rows.len().saturating_sub(height));
  let width = usize::from(area.width);
  let lines: Vec<_> = rows
    .iter()
    .skip(first)
    .take(height)
    .map(|row| row_line(row, selected, width, theme))
    .collect();
  frame.render_widget(Paragraph::new(lines), area);
}

fn row_line(row: &Row, selected: Option<Item>, width: usize, theme: &Theme) -> Line<'static> {
  match row {
    Row::Blank => Line::default(),
    Row::Heading(text) => Line::styled(format!("  {text}"), Style::new().fg(theme.accent).bold()),
    Row::Text(text) => Line::styled(format!("  {text}"), Style::new().fg(theme.muted)),
    Row::Meter {
      label,
      fraction,
      value,
    } => {
      let mut spans = vec![Span::raw(format!("  {}", padded(label, LABEL_WIDTH)))];
      let filled = bar_cells(fraction.unwrap_or(0.0));
      if fraction.is_some() {
        spans.push(Span::styled(
          "━".repeat(filled),
          Style::new().fg(theme.accent),
        ));
        spans.push(Span::styled(
          "─".repeat(BAR_WIDTH - filled),
          Style::new().fg(theme.border),
        ));
      } else {
        spans.push(Span::raw(" ".repeat(BAR_WIDTH)));
      }
      spans.push(Span::styled(
        format!("  {value}"),
        Style::new().fg(theme.foreground).bold(),
      ));
      Line::from(spans)
    }
    Row::Item { item, label, value } => {
      let is_selected = Some(*item) == selected;
      let marker = if is_selected { "› " } else { "  " };
      let used = display_width(marker) + display_width(value) + 1;
      let line = format!(
        "{marker}{}{value} ",
        padded(label, width.saturating_sub(used))
      );
      let style = if is_selected {
        picker::selected(theme)
      } else {
        Style::new().fg(theme.foreground)
      };
      Line::styled(line, style)
    }
  }
}

#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  clippy::cast_precision_loss,
  reason = "a fraction from 0 to 1 of a small constant"
)]
fn bar_cells(fraction: f64) -> usize {
  ((fraction * BAR_WIDTH as f64).round() as usize).min(BAR_WIDTH)
}

/// `text` filled with spaces up to `width` terminal columns.
fn padded(text: &str, width: usize) -> String {
  let missing = width.saturating_sub(display_width(text)).max(1);
  format!("{text}{}", " ".repeat(missing))
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let hint = |key: &str| app.texts.tr(key);
  let hints = match app.screen {
    Screen::Main => vec![
      ("Tab", hint("hint.page")),
      ("↑ ↓", hint("hint.move")),
      ("← →", hint("hint.change")),
      ("Enter", hint("hint.select")),
      ("?", hint("hint.help")),
      ("Q", hint("hint.quit")),
    ],
    Screen::Help => vec![("Esc", hint("hint.back"))],
    Screen::Confirm(..) | Screen::Amount(_) => {
      vec![("Enter", hint("hint.select")), ("Esc", hint("hint.back"))]
    }
  };
  let hints: Vec<_> = hints
    .iter()
    .map(|(key, label)| (*key, label.as_str()))
    .collect();
  footer(frame, area, theme, &hints);
}

fn help(app: &App) -> Vec<String> {
  [
    ("Tab, Shift+Tab, 1-5", "hint.page"),
    ("↑ ↓, j k", "hint.move"),
    ("← →, h l", "hint.change"),
    ("Enter, Space", "hint.select"),
    ("P", "hint.pause"),
    ("Del, D", "hint.remove"),
    ("F5", "hint.refresh"),
    ("Q, Esc", "hint.quit"),
  ]
  .map(|(keys, label)| format!("{}{}", padded(keys, 22), app.texts.tr(label)))
  .to_vec()
}

fn draw_question(
  frame: &mut Frame,
  area: Rect,
  app: &App,
  theme: &Theme,
  question: Question,
  state: &ConfirmState,
) {
  let texts = &app.texts;
  let (title, message, confirm) = match question {
    Question::ClearData => (
      texts.tr("data.clear_title"),
      texts.tr("data.clear_message"),
      texts.tr("data.clear"),
    ),
    Question::RemoveEntry(id) => {
      let entry = app.session.water.iter().find(|entry| entry.id == id);
      let message = entry.map_or_else(String::new, |entry| {
        texts.tr_args(
          "water.remove_message",
          [
            ("amount", phrases::millilitres(texts, entry.amount_ml)),
            ("time", format::water_entry_time(entry)),
          ],
        )
      });
      (
        texts.tr("water.remove_title"),
        message,
        texts.tr("action.remove"),
      )
    }
  };
  draw_confirm(
    frame,
    area,
    theme,
    ConfirmDialog {
      title: &title,
      message: &message,
      confirm: &confirm,
      cancel: &texts.tr("action.cancel"),
      danger: true,
      deadline: None,
    },
    state,
  );
}

fn draw_amount(frame: &mut Frame, area: Rect, app: &App, theme: &Theme, form: &AmountForm) {
  let title = app.texts.tr(if form.entry.is_some() {
    "water.edit_title"
  } else {
    "water.add_other"
  });
  let popup = centered(area, 46, 5);
  frame.render_widget(Clear, popup);
  let block = Block::new()
    .borders(Borders::ALL)
    .border_type(if theme.rounded_corners {
      BorderType::Rounded
    } else {
      BorderType::Plain
    })
    .border_style(Style::new().fg(theme.border_active))
    .title(format!(" {title} "))
    .style(Style::new().fg(theme.foreground).bg(theme.background));
  let lines = vec![
    Line::styled(app.texts.tr("water.amount"), Style::new().fg(theme.muted)),
    Line::from(vec![
      Span::raw(form.text.clone()).bold(),
      Span::styled("▏", Style::new().fg(theme.accent)),
    ]),
  ];
  frame.render_widget(
    Paragraph::new(lines).wrap(Wrap { trim: true }).block(block),
    popup,
  );
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::app::tests::{app, occurrence, status};
  use argvus_wellness_client::ClientEvent;
  use argvus_wellness_core::model::Module;
  use ratatui::Terminal;
  use ratatui::backend::TestBackend;

  fn screen(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
      .draw(|frame| draw(frame, app, &Theme::load_for_theme_name("argvus")))
      .unwrap();
    terminal.backend().to_string()
  }

  #[test]
  fn every_page_draws_in_every_size() {
    let (mut app, _) = app();
    for page in Page::ALL {
      app.page = page;
      let title = app.texts.tr(page.label_key());
      for (width, height) in [(60, 18), (80, 24), (89, 30), (120, 40), (250, 70)] {
        assert!(
          screen(&app, width, height).contains(&title),
          "{page:?} at {width}x{height}"
        );
      }
      for (width, height) in [(1, 1), (59, 18), (60, 17)] {
        screen(&app, width, height);
      }
    }
  }

  #[test]
  fn a_bar_always_has_its_value_in_words() {
    let (mut app, _) = app();
    app.page = Page::Module(Module::Hydration);
    let text = screen(&app, 80, 24);
    let line = text.lines().find(|line| line.contains('━')).unwrap();
    assert!(line.contains("10:00"), "{line}");
    assert!(text.contains("1200 / 2000 ml"));
  }

  #[test]
  fn the_chosen_line_is_always_in_view() {
    let (mut app, _) = app();
    app.page = Page::Settings;
    for _ in 0..30 {
      app.key(crossterm::event::KeyCode::Down.into());
      assert!(screen(&app, 60, 18).contains('›'));
    }
  }

  #[test]
  fn a_reminder_and_the_dialogs_are_drawn() {
    let (mut app, _) = app();
    let mut with_reminder = status();
    with_reminder.active.push(occurrence());
    app
      .session
      .apply(ClientEvent::Status(Box::new(with_reminder)));
    assert!(screen(&app, 80, 24).contains(&app.texts.tr("reminder.eye.title")));
    for (screen_state, key) in [
      (
        Screen::Confirm(Question::RemoveEntry(7), ConfirmState::new()),
        "water.remove_title",
      ),
      (Screen::Help, "hint.refresh"),
      (
        Screen::Amount(AmountForm {
          entry: None,
          text: "12".to_owned(),
        }),
        "water.amount",
      ),
    ] {
      app.screen = screen_state;
      assert!(screen(&app, 80, 24).contains(&app.texts.tr(key)), "{key}");
    }
  }
}
