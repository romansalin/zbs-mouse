//! No OS hooks here. The caller owns device selection, focus and delivery.
mod config;
mod mapping;
mod router;

pub use config::{
    COMMON, ConfigError, ConfigFile, Configuration, Mouse, Profile, folded_name, valid_name,
};
pub use mapping::{Action, Binding, Control, Modifier, Shortcut};
pub use router::{Decision, Phase, Router};
