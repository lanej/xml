//! XML reader implementations
//!
//! This module provides different XML reader implementations optimized for specific use cases:
//! - `quick` - Streaming reader using quick-xml for constant memory usage (view, format, validate)
//! - `tree` - Tree-based reader using roxmltree for XPath queries (query command)
//!
//! The dual-library strategy follows Constitution Principle 2: Performance Through Specialization.

pub mod quick;
pub mod tree;
