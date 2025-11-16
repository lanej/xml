//! Core data models and abstractions
//!
//! This module contains traits and types that abstract over different XML parsing libraries,
//! enabling the dual-library strategy (quick-xml for streaming, roxmltree for XPath queries).

pub mod document;
pub mod node;
pub mod types;
pub mod xpath;

pub use document::DocumentReader;
pub use node::NodeReader;
pub use types::{NodeType, XPathResult};
