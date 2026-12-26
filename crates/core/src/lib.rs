//! Shared core of ARGVUS Wellness.
//!
//! Owns the rules: which reminder is due, when, and what each answer does.
//! [`scheduler::Scheduler`] is a pure state machine that receives the clock
//! readings, so every rule is tested without waiting. The configuration, the
//! XDG locations and the translated texts live here too. Nothing in this crate
//! talks to D-Bus, SQLite or a toolkit.

pub mod atomic;
pub mod config;
pub mod model;
pub mod paths;
pub mod phrases;
pub mod scheduler;
pub mod texts;
pub mod timers;

/// Application ID of the GTK window and the desktop entry.
pub const APPLICATION_ID: &str = "org.argvus.Wellness";

/// i18n domain: the catalogs are `<locale>/wellness.json`.
pub const I18N_DOMAIN: &str = "wellness";

/// The systemd user unit of the service.
pub const SERVICE_UNIT: &str = "argvus-wellness.service";

/// Version of this build.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
