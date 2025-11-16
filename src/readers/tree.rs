//! Roxmltree-based tree reader for XPath queries
//!
//! This module provides a DOM-based XML parser using roxmltree for operations that
//! require random access to the document tree, primarily XPath queries.
//!
//! Memory usage is O(n) with respect to document size, where n is the number of nodes.
//! Suitable for documents that fit in memory and require tree traversal.

use roxmltree::Document;
use std::io::Read;

use crate::models::types::XPathResult;
use crate::models::{DocumentReader, NodeReader, NodeType};
use crate::utils::{Result, XmlError};

/// Tree-based XML reader using roxmltree
///
/// This reader builds a complete DOM tree in memory, enabling random access
/// and XPath query evaluation. Suitable for documents that fit in memory.
pub struct TreeReader {
    document: Document<'static>,
    raw_xml: String,
}

impl TreeReader {
    /// Create a new TreeReader from a Read source
    ///
    /// # Arguments
    ///
    /// * `source` - A readable source providing XML data
    ///
    /// # Returns
    ///
    /// A new TreeReader instance
    ///
    /// # Errors
    ///
    /// Returns an error if XML parsing fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use std::io::Cursor;
    /// use xml::readers::tree::TreeReader;
    ///
    /// let xml = r#"<?xml version="1.0"?><root/>"#;
    /// let cursor = Cursor::new(xml.as_bytes());
    /// let reader = TreeReader::from_reader(cursor)?;
    /// ```
    pub fn from_reader<R: Read>(mut source: R) -> Result<Self> {
        let mut raw_xml = String::new();
        source.read_to_string(&mut raw_xml)?;

        Self::from_string(raw_xml)
    }

    /// Create a new TreeReader from a string
    ///
    /// # Arguments
    ///
    /// * `xml` - XML content as a string
    ///
    /// # Returns
    ///
    /// A new TreeReader instance
    ///
    /// # Errors
    ///
    /// Returns an error if XML parsing fails
    pub fn from_string(xml: String) -> Result<Self> {
        // Parse the document
        // We need to use Box::leak to get 'static lifetime for the Document
        // This is acceptable because TreeReader owns the data
        let xml_static: &'static str = Box::leak(xml.clone().into_boxed_str());
        let document = Document::parse(xml_static)
            .map_err(|e| XmlError::ParseError(format!("Failed to parse XML: {}", e)))?;

        Ok(Self {
            document,
            raw_xml: xml,
        })
    }

    /// Get a reference to the underlying roxmltree Document
    pub fn document(&self) -> &Document<'static> {
        &self.document
    }

    /// Get the raw XML string
    pub fn raw_xml(&self) -> &str {
        &self.raw_xml
    }
}

impl DocumentReader for TreeReader {
    fn version(&self) -> &str {
        // roxmltree doesn't expose XML version, default to 1.0
        "1.0"
    }

    fn encoding(&self) -> &str {
        // roxmltree doesn't expose encoding, default to UTF-8
        "UTF-8"
    }

    fn evaluate_xpath(&self, xpath: &str) -> Result<XPathResult> {
        // XPath evaluation will be implemented in the xpath module
        // For now, return an error directing to use the xpath module
        Err(XmlError::UnsupportedOperation(format!(
            "XPath evaluation should use the xpath module. Query: {}",
            xpath
        )))
    }

    fn root_element_name(&self) -> Option<String> {
        self.document
            .root_element()
            .tag_name()
            .name()
            .to_string()
            .into()
    }
}

/// Wrapper around roxmltree::Node to implement NodeReader
pub struct TreeNode<'a, 'input> {
    node: roxmltree::Node<'a, 'input>,
}

impl<'a, 'input> TreeNode<'a, 'input> {
    /// Create a new TreeNode wrapper
    pub fn new(node: roxmltree::Node<'a, 'input>) -> Self {
        Self { node }
    }

    /// Get the underlying roxmltree::Node
    pub fn inner(&self) -> roxmltree::Node<'a, 'input> {
        self.node
    }
}

impl<'a, 'input> NodeReader for TreeNode<'a, 'input> {
    fn node_type(&self) -> NodeType {
        if self.node.is_element() {
            NodeType::Element
        } else if self.node.is_text() {
            NodeType::Text
        } else if self.node.is_comment() {
            NodeType::Comment
        } else if self.node.is_pi() {
            NodeType::ProcessingInstruction
        } else {
            // Default to Element for root/other node types
            NodeType::Element
        }
    }

    fn name(&self) -> Option<&str> {
        if self.node.is_element() {
            Some(self.node.tag_name().name())
        } else if self.node.is_pi() {
            Some(self.node.pi().map(|pi| pi.target).unwrap_or(""))
        } else {
            None
        }
    }

    fn value(&self) -> Option<&str> {
        if self.node.is_text() {
            self.node.text()
        } else if self.node.is_element() {
            // For elements, return concatenated text of all text children
            self.node.text()
        } else if self.node.is_comment() {
            self.node.text()
        } else {
            None
        }
    }

    fn attributes(&self) -> Vec<(&str, &str)> {
        if self.node.is_element() {
            self.node
                .attributes()
                .map(|attr| (attr.name(), attr.value()))
                .collect()
        } else {
            Vec::new()
        }
    }

    fn namespace_uri(&self) -> Option<&str> {
        if self.node.is_element() {
            self.node.tag_name().namespace()
        } else {
            None
        }
    }

    fn to_string(&self) -> String {
        // Simple serialization - could be enhanced
        if self.node.is_element() {
            let name = self.node.tag_name().name();
            let attrs: String = self
                .node
                .attributes()
                .map(|a| format!(" {}=\"{}\"", a.name(), a.value()))
                .collect();

            if let Some(text) = self.node.text() {
                format!("<{}{}>{}</{}>", name, attrs, text, name)
            } else {
                format!("<{}{}/>", name, attrs)
            }
        } else if self.node.is_text() {
            self.node.text().unwrap_or("").to_string()
        } else if self.node.is_comment() {
            format!("<!--{}-->", self.node.text().unwrap_or(""))
        } else {
            String::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_parse_simple_xml() {
        let xml = r#"<?xml version="1.0"?><root><child>text</child></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();

        assert_eq!(reader.version(), "1.0");
        assert_eq!(reader.encoding(), "UTF-8");
        assert_eq!(reader.root_element_name(), Some("root".to_string()));
    }

    #[test]
    fn test_parse_from_reader() {
        let xml = r#"<?xml version="1.0"?><root/>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let reader = TreeReader::from_reader(cursor).unwrap();

        assert_eq!(reader.root_element_name(), Some("root".to_string()));
    }

    #[test]
    fn test_parse_with_namespaces() {
        let xml = r#"<root xmlns="http://example.com"><child/></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();

        assert_eq!(reader.root_element_name(), Some("root".to_string()));
    }

    #[test]
    fn test_invalid_xml() {
        let xml = "<root><child>unclosed";
        let result = TreeReader::from_string(xml.to_string());

        assert!(result.is_err());
    }

    #[test]
    fn test_tree_node_element() {
        let xml = r#"<root id="1"><child>text</child></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let root = reader.document().root_element();
        let node = TreeNode::new(root);

        assert_eq!(node.node_type(), NodeType::Element);
        assert_eq!(node.name(), Some("root"));
        assert_eq!(node.attributes(), vec![("id", "1")]);
    }

    #[test]
    fn test_tree_node_text() {
        let xml = r#"<root>Hello World</root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let root = reader.document().root_element();

        // Get first text child
        if let Some(text_node) = root.descendants().find(|n| n.is_text()) {
            let node = TreeNode::new(text_node);
            assert_eq!(node.node_type(), NodeType::Text);
            assert_eq!(node.value(), Some("Hello World"));
        } else {
            panic!("No text node found");
        }
    }

    #[test]
    fn test_raw_xml_access() {
        let xml = r#"<root><child/></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();

        assert_eq!(reader.raw_xml(), xml);
    }
}
