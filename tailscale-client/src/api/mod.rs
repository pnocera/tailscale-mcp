//! API layer for tailscale-client
//!
//! Contains data transfer objects (DTOs) and external API definitions.

pub mod resource;

// Re-export main types
pub use resource::{ResourceContent, ResourceInfo};