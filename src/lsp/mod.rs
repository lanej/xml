//! LSP (Language Server Protocol) server implementation for XML editing.
//!
//! This module provides LSP server functionality for XML files, enabling IDE integration
//! with features like real-time validation, completion, formatting, and navigation.
//!
//! # Architecture
//!
//! The LSP server is built on tower-lsp and uses:
//! - Async/await with tokio runtime
//! - DashMap for concurrent document storage
//! - Shared XML infrastructure from CLI (quick-xml, roxmltree)
//! - Debounced parsing (500ms) to prevent excessive work
//!
//! # Modules
//!
//! - `server`: Main LSP backend implementation
//! - `handlers`: LSP request/notification handlers
//! - `document`: Document state management
//! - `config`: Configuration system
//! - `utils`: LSP utilities (position conversion, etc.)

#![forbid(unsafe_code)]

pub mod config;
pub mod document;
pub mod handlers;
pub mod server;
pub mod utils;

pub use server::XmlLspServer;
