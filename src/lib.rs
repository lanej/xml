//! XML Command-Line Utility Library
//!
//! This library provides the core functionality for the `xml` CLI tool, including:
//! - XML parsing with multiple backends (quick-xml for streaming, roxmltree for XPath)
//! - XPath 1.0 query evaluation
//! - XML formatting and validation
//! - LSP (Language Server Protocol) server for IDE integration
//! - MCP (Model Context Protocol) server for AI assistant integration
//!
//! # Architecture
//!
//! The library follows a dual-library strategy for optimal performance:
//! - **Streaming operations** (view, format, validate): use quick-xml for constant memory usage
//! - **Tree-based operations** (XPath queries): use roxmltree for random access
//!
//! This separation is enforced through trait abstractions in the `models` module.

// Forbid unsafe code per Constitution Principle 1
#![forbid(unsafe_code)]

pub mod cli;
pub mod lsp;
pub mod mcp;
pub mod models;
pub mod readers;
pub mod schema;
pub mod utils;

// Re-export commonly used types
pub use models::{DocumentReader, NodeReader, NodeType, XPathResult};
pub use utils::{Result, XmlError};
