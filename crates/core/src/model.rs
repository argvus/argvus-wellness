//! The words of the domain, shared by the rules, the storage and D-Bus.
//!
//! Enums travel over D-Bus and into SQLite as their kebab-case names, so
//! reordering variants never changes stored data.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use zvariant::Type;

/// A kind of reminder.
#[derive(
  Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Type,
)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum Module {
  Eye,
  Hydration,
  Movement,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown name {0:?}")]
pub struct UnknownName(pub String);

impl Module {
  pub const ALL: [Self; 3] = [Self::Eye, Self::Hydration, Self::Movement];

  pub const fn name(self) -> &'static str {
    match self {
      Self::Eye => "eye",
      Self::Hydration => "hydration",
      Self::Movement => "movement",
    }
  }

  /// Whether the module has a timed break. Drinking water has none.
  pub const fn has_break(self) -> bool {
    !matches!(self, Self::Hydration)
  }

  /// Whether being away from the computer does what the reminder asks for.
  pub const fn is_satisfied_by_absence(self) -> bool {
    self.has_break()
  }
}

impl fmt::Display for Module {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.name())
  }
}

impl FromStr for Module {
  type Err = UnknownName;

  fn from_str(name: &str) -> Result<Self, Self::Err> {
    Self::ALL
      .into_iter()
      .find(|module| module.name() == name)
      .ok_or_else(|| UnknownName(name.to_owned()))
  }
}

/// How a reminder ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
  Completed,
  Snoozed,
  Skipped,
  /// Nobody answered. Not the same as skipping on purpose.
  Expired,
}

impl Outcome {
  pub const ALL: [Self; 4] = [Self::Completed, Self::Snoozed, Self::Skipped, Self::Expired];

  pub const fn name(self) -> &'static str {
    match self {
      Self::Completed => "completed",
      Self::Snoozed => "snoozed",
      Self::Skipped => "skipped",
      Self::Expired => "expired",
    }
  }
}

/// How reminders appear.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum Delivery {
  /// A desktop notification.
  Gentle,
  /// A floating card.
  #[default]
  Overlay,
  /// Eye and movement breaks open full screen at once. Water uses the card.
  Immersive,
}

impl Delivery {
  pub const ALL: [Self; 3] = [Self::Gentle, Self::Overlay, Self::Immersive];

  pub const fn name(self) -> &'static str {
    match self {
      Self::Gentle => "gentle",
      Self::Overlay => "overlay",
      Self::Immersive => "immersive",
    }
  }
}

/// What the active occurrence is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
  /// Asks for an answer.
  Reminder,
  /// A break is counting down.
  Break,
}

/// Where the timer of a module is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum TimerState {
  /// The module is turned off.
  Off,
  Counting,
  /// Frozen by the user's pause.
  Held,
  /// Due, but another reminder, a pause or do not disturb holds it back.
  Waiting,
  /// Its reminder or break is on screen.
  Active,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn names_match_the_serialized_form() {
    for module in Module::ALL {
      let json = serde_json::to_string(&module).unwrap();
      assert_eq!(json, format!("\"{module}\""));
      assert_eq!(module.name().parse(), Ok(module));
    }
    for outcome in Outcome::ALL {
      let json = serde_json::to_string(&outcome).unwrap();
      assert_eq!(json, format!("\"{}\"", outcome.name()));
    }
    for delivery in Delivery::ALL {
      let json = serde_json::to_string(&delivery).unwrap();
      assert_eq!(json, format!("\"{}\"", delivery.name()));
    }
    assert!("water".parse::<Module>().is_err());
  }
}
