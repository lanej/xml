//! Command-line interface implementation
//!
//! This module contains all CLI command implementations:
//! - `view` - Display XML documents
//! - `format` - Format/pretty-print XML
//! - `validate` - Validate XML well-formedness
//! - `query` - Execute XPath queries (Phase 2)

pub mod args;
pub mod commands;

pub use args::{Cli, Commands};
