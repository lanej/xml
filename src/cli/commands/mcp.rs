//! MCP (Model Context Protocol) server command implementation.

use crate::mcp::run_mcp_server;
use crate::utils::Result;

/// Run the MCP server
pub async fn run_mcp() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    log::info!("Starting XML MCP server");

    run_mcp_server()
        .await
        .map_err(|e| crate::utils::XmlError::custom(e.to_string()))
}
