//! What the shared picker frame does not style, in the colors of the ARGVUS
//! theme that the terminal interface uses too.

use argvus_theme::Theme;
use gtk::prelude::*;
use ratatui::style::Color;

pub fn install(window: &impl IsA<gtk::Widget>) {
  let theme = Theme::load();
  let accent = css_color(theme.accent);
  let on_accent = css_color(theme.selected_foreground);
  let error = css_color(theme.error);
  let warning = css_color(theme.warning);
  let radius = if theme.rounded_corners { "8px" } else { "0" };
  let css = format!(
    "
    .argvus-picker .wellness-heading {{ font-size: 18px; font-weight: bold; }}
    .argvus-picker .wellness-card {{ background: alpha(currentColor, .06); border: 1px solid alpha(currentColor, .16); border-radius: {radius}; padding: 16px; }}
    .argvus-picker .wellness-card.wellness-now {{ border-color: {accent}; }}
    .argvus-picker .wellness-label {{ color: {accent}; }}
    .argvus-picker .wellness-value {{ font-size: 30px; font-weight: bold; }}
    .argvus-picker .wellness-error {{ color: {error}; }}
    .argvus-picker .wellness-warning {{ color: {warning}; }}
    .argvus-picker button.wellness-button {{ background: alpha(currentColor, .08); background-image: none; box-shadow: none; color: inherit; border: 1px solid alpha(currentColor, .22); border-radius: {radius}; padding: 8px 16px; }}
    .argvus-picker button.wellness-button:hover {{ background: alpha(currentColor, .15); }}
    .argvus-picker button.wellness-button.wellness-primary {{ background: {accent}; color: {on_accent}; border-color: {accent}; }}
    .argvus-picker button.wellness-button.wellness-danger {{ color: {error}; }}
    .argvus-picker button.wellness-button:focus-visible, .argvus-picker button.wellness-close:focus-visible {{ outline: 2px solid {accent}; outline-offset: 2px; }}
    .argvus-picker button.wellness-close {{ background: transparent; background-image: none; box-shadow: none; border: none; color: inherit; padding: 4px; min-width: 24px; min-height: 24px; }}
    .argvus-picker levelbar.wellness-bar trough {{ background: alpha(currentColor, .14); border: none; border-radius: {radius}; min-height: 6px; padding: 0; }}
    .argvus-picker levelbar.wellness-bar block.filled {{ background: {accent}; border: none; border-radius: {radius}; }}
    .argvus-picker levelbar.wellness-bar block.empty {{ background: transparent; border: none; }}
    .argvus-picker switch:checked {{ background: {accent}; }}
    .argvus-picker spinbutton, .argvus-picker dropdown > button {{ background: alpha(currentColor, .06); background-image: none; box-shadow: none; color: inherit; border: 1px solid alpha(currentColor, .22); border-radius: {radius}; }}
    .argvus-picker spinbutton text {{ color: inherit; }}
    .argvus-picker spinbutton button {{ background: transparent; background-image: none; border: none; color: inherit; }}
    .argvus-picker spinbutton:focus-within, .argvus-picker dropdown > button:focus-visible, .argvus-picker switch:focus-visible {{ outline: 2px solid {accent}; outline-offset: 1px; }}
    .argvus-picker .wellness-ring {{ color: {accent}; }}
    .argvus-picker .wellness-ring-time {{ font-size: 52px; font-weight: bold; }}
    .argvus-picker .wellness-break-title {{ font-size: 34px; font-weight: bold; }}
    .argvus-picker .wellness-break-body {{ font-size: 19px; }}
    "
  );
  let provider = gtk::CssProvider::new();
  provider.load_from_string(&css);
  gtk::style_context_add_provider_for_display(
    &window.display(),
    &provider,
    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
  );
}

/// A theme color for CSS. Themes give RGB; anything else follows the text.
fn css_color(color: Color) -> String {
  match color {
    Color::Rgb(red, green, blue) => format!("#{red:02x}{green:02x}{blue:02x}"),
    _ => "currentColor".to_owned(),
  }
}
