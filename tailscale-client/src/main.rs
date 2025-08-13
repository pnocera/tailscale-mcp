//! tailscale-client
//!
//! 
//! Version: 0.1.0

use tailscale_client::cli;
use tailscale_client::infrastructure::error::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Delegate to CLI module for all command handling
    cli::execute().await?;
    Ok(())
}