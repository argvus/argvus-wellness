//! The pages of the window and the TUI.

use crate::format::module_key;
use argvus_wellness_core::model::Module;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Page {
  #[default]
  Overview,
  Module(Module),
  Settings,
}

impl Page {
  pub const ALL: [Self; 5] = [
    Self::Overview,
    Self::Module(Module::Eye),
    Self::Module(Module::Hydration),
    Self::Module(Module::Movement),
    Self::Settings,
  ];

  pub const fn label_key(self) -> &'static str {
    match self {
      Self::Overview => "page.overview",
      Self::Module(module) => module_key(module),
      Self::Settings => "page.settings",
    }
  }

  pub fn index(self) -> usize {
    Self::ALL.iter().position(|page| *page == self).unwrap_or(0)
  }

  pub fn next(self) -> Self {
    Self::ALL[(self.index() + 1) % Self::ALL.len()]
  }

  pub fn previous(self) -> Self {
    Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
  }
}
