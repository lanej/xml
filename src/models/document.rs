//! Document reader abstraction for XML documents
//!
//! This module defines the `DocumentReader` trait which abstracts over different XML parsing libraries.
//! This allows us to use quick-xml for streaming operations and roxmltree for XPath queries without
//! exposing library implementation details to the CLI layer.

use super::types::XPathResult;
use crate::utils::Result;

/// Trait for reading XML documents
///
/// Implementations provide access to the document structure and metadata.
/// This trait is implemented by both streaming (quick-xml) and tree-based (roxmltree) readers.
pub trait DocumentReader {
    /// Get the XML version (usually "1.0" or "1.1")
    fn version(&self) -> &str;

    /// Get the character encoding (e.g., "UTF-8", "UTF-16")
    fn encoding(&self) -> &str;

    /// Evaluate an XPath 1.0 expression on the document
    ///
    /// # Arguments
    ///
    /// * `xpath` - The XPath expression to evaluate
    ///
    /// # Returns
    ///
    /// An `XPathResult` containing the query result (node-set, string, number, or boolean)
    ///
    /// # Errors
    ///
    /// Returns an error if the XPath expression is invalid or evaluation fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let result = reader.evaluate_xpath("//book/title")?;
    /// match result {
    ///     XPathResult::NodeSet(nodes) => println!("Found {} titles", nodes.len()),
    ///     _ => unreachable!(),
    /// }
    /// ```
    fn evaluate_xpath(&self, xpath: &str) -> Result<XPathResult>;

    /// Get the root element name (if available)
    fn root_element_name(&self) -> Option<String>;
}
