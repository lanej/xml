//! LSP request and notification handlers.
//!
//! This module contains handlers for LSP protocol requests and notifications:
//! - `lifecycle`: Server initialization and shutdown
//! - `text_sync`: Document synchronization (didOpen, didChange, etc.)
//! - `diagnostics`: Validation and error reporting
//! - `formatting`: Document formatting
//! - `symbols`: Document outline and navigation
//! - `folding`: Code folding ranges
//! - `hover`: Hover information provider
//! - `completion`: Auto-completion provider
//! - `schema_discovery`: Schema discovery utilities

pub mod completion;
pub mod diagnostics;
pub mod formatting;
pub mod hover;
pub mod schema_discovery;
pub mod symbols;
pub mod text_sync;
