//! Core library of UniInstall. It never prints: front-ends (CLI, TUI) own all output.

pub mod distro;
pub mod error;

pub use distro::{DistroFamily, OsRelease};
pub use error::{Error, Result};
