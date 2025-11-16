//! LSP server command.

use anyhow::Result;
use tower_lsp::{LspService, Server};

use crate::lsp::XmlLspServer;

/// Start the LSP server.
///
/// This command starts an LSP (Language Server Protocol) server that provides
/// IDE integration for XML editing, including real-time validation, completion,
/// formatting, and navigation features.
///
/// # Transport
///
/// The server communicates via stdio (standard input/output) using the JSON-RPC
/// protocol. This is the standard transport mechanism for LSP servers.
///
/// # Usage
///
/// Configure your editor to start the LSP server with:
/// ```text
/// xml lsp --stdio
/// ```
///
/// # Examples
///
/// VSCode configuration (settings.json):
/// ```json
/// {
///   "xml.lsp.enabled": true,
///   "xml.lsp.command": "xml",
///   "xml.lsp.args": ["lsp", "--stdio"]
/// }
/// ```
///
/// Neovim configuration (init.lua):
/// ```lua
/// vim.lsp.start({
///   name = 'xml-lsp',
///   cmd = { 'xml', 'lsp', '--stdio' },
///   root_dir = vim.fn.getcwd(),
/// })
/// ```
pub async fn run_lsp_server() -> Result<()> {
    // Initialize logging for LSP server
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    log::info!("Starting XML LSP server");

    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(XmlLspServer::new);
    Server::new(stdin, stdout, socket).serve(service).await;

    log::info!("XML LSP server shutdown");

    Ok(())
}
