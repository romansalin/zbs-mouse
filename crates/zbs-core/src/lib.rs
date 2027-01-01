//! No OS hooks here. The caller owns device selection, focus and delivery.
mod config;
mod mapping;
mod router;

pub use config::{COMMON, ConfigFile, Configuration, Mouse, Profile};
pub use mapping::{Action, Binding, Control, Modifier, Shortcut};
pub use router::{Decision, Phase, Router};
