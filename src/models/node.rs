//! Node reader abstraction for XML nodes
//!
//! This module defines traits for reading XML nodes in a tree structure.
//! Used primarily by the roxmltree-based reader for XPath queries.

use super::types::NodeType;

/// Trait for reading XML nodes
///
/// Provides access to node properties, attributes, and tree navigation.
pub trait NodeReader {
    /// Get the type of this node
    fn node_type(&self) -> NodeType;

    /// Get the name of this node (for element nodes)
    ///
    /// Returns `None` for non-element nodes (text, comment, etc.)
    fn name(&self) -> Option<&str>;

    /// Get the text value of this node
    ///
    /// For element nodes, returns the concatenated text of all child text nodes.
    /// For text nodes, returns the text content.
    fn value(&self) -> Option<&str>;

    /// Get all attributes of this node as (name, value) pairs
    ///
    /// Only element nodes have attributes. Returns empty vec for other node types.
    fn attributes(&self) -> Vec<(&str, &str)>;

    /// Get the namespace URI of this node (if any)
    fn namespace_uri(&self) -> Option<&str>;

    /// Serialize this node to a string
    fn to_string(&self) -> String;
}
