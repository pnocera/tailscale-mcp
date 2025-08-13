//! User interface layer for tailscale-client
//!
//! Contains different user interface implementations.

pub mod headless;
pub mod repl;

// Re-export main types
pub use headless::{HeadlessRunner, ServerStatus, ExitCode};