//! Small widgets shared by the pages and the overlay.

use argvus_wellness_client::Page;
use argvus_wellness_core::model::Module;
use gtk::prelude::*;

pub const APPLICATION_ICON: &str = "org.argvus.Wellness-symbolic";

pub const fn module_icon(module: Module) -> &'static str {
  match module {
    Module::Eye => "argvus-wellness-eye-symbolic",
    Module::Hydration => "argvus-wellness-hydration-symbolic",
    Module::Movement => "argvus-wellness-movement-symbolic",
  }
}

pub const fn page_icon(page: Page) -> &'static str {
  match page {
    Page::Overview => APPLICATION_ICON,
    Page::Module(module) => module_icon(module),
    Page::Settings => "emblem-system-symbolic",
  }
}

pub fn label(text: &str, classes: &[&str]) -> gtk::Label {
  gtk::Label::builder()
    .label(text)
    .xalign(0.0)
    .wrap(true)
    .css_classes(classes.to_vec())
    .build()
}

pub fn heading(text: &str) -> gtk::Label {
  let label = label(text, &["wellness-heading"]);
  label.set_accessible_role(gtk::AccessibleRole::Heading);
  label
}

pub fn icon(name: &str, pixels: i32) -> gtk::Image {
  gtk::Image::builder()
    .icon_name(name)
    .pixel_size(pixels)
    .css_classes(["row-icon"])
    .build()
}

pub fn button(text: &str, on_click: impl Fn() + 'static) -> gtk::Button {
  let button = gtk::Button::builder()
    .label(text)
    .css_classes(["wellness-button"])
    .build();
  button.connect_clicked(move |_| on_click());
  button
}

pub fn primary(button: gtk::Button) -> gtk::Button {
  button.add_css_class("wellness-primary");
  button
}

/// A bar. What it measures is always written beside it too, so it says
/// nothing to a screen reader.
pub fn bar() -> gtk::LevelBar {
  gtk::LevelBar::builder()
    .min_value(0.0)
    .max_value(1.0)
    .css_classes(["wellness-bar"])
    .accessible_role(gtk::AccessibleRole::Presentation)
    .build()
}

pub fn column(spacing: i32) -> gtk::Box {
  gtk::Box::new(gtk::Orientation::Vertical, spacing)
}

pub fn line(spacing: i32) -> gtk::Box {
  gtk::Box::new(gtk::Orientation::Horizontal, spacing)
}

pub fn clear(container: &gtk::Box) {
  while let Some(child) = container.first_child() {
    container.remove(&child);
  }
}
