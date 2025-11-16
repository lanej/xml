//! MCP (Model Context Protocol) server implementation.
//!
//! This module provides an MCP server that exposes XML manipulation tools
//! to AI assistants and other MCP clients.

#![forbid(unsafe_code)]

pub mod protocol;
pub mod server;
pub mod tools;

pub use server::run_mcp_server;
