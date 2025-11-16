//! XPath evaluation support
//!
//! This module provides XPath 1.0 query evaluation using sxd-xpath on roxmltree documents.

use sxd_document::parser;
use sxd_xpath::{Context, Factory, Value as XPathValue};

use crate::models::types::XPathResult;
use crate::readers::tree::TreeReader;
use crate::utils::{Result, XmlError};

/// Evaluate an XPath expression on an XML document
///
/// # Arguments
///
/// * `reader` - The TreeReader containing the parsed XML document
/// * `xpath_expr` - The XPath expression to evaluate
///
/// # Returns
///
/// An `XPathResult` containing the query result
///
/// # Errors
///
/// Returns an error if the XPath expression is invalid or evaluation fails
///
/// # Examples
///
/// ```ignore
/// use xml::readers::tree::TreeReader;
/// use xml::models::xpath::evaluate_xpath;
///
/// let xml = r#"<root><item>1</item><item>2</item></root>"#;
/// let reader = TreeReader::from_string(xml.to_string())?;
/// let result = evaluate_xpath(&reader, "//item")?;
/// ```
pub fn evaluate_xpath(reader: &TreeReader, xpath_expr: &str) -> Result<XPathResult> {
    // Parse the XML with sxd-document
    let package = parser::parse(reader.raw_xml())
        .map_err(|e| XmlError::ParseError(format!("Failed to parse XML for XPath: {}", e)))?;

    let document = package.as_document();

    // Create XPath factory and compile expression
    let factory = Factory::new();
    let xpath = factory
        .build(xpath_expr)
        .map_err(|e| XmlError::InvalidXPath(format!("Invalid XPath expression: {}", e)))?
        .ok_or_else(|| XmlError::InvalidXPath("Failed to compile XPath expression".to_string()))?;

    // Create evaluation context
    let context = Context::new();

    // Evaluate the XPath
    let value = xpath
        .evaluate(&context, document.root())
        .map_err(|e| XmlError::XPath(format!("XPath evaluation failed: {}", e)))?;

    // Convert sxd-xpath::Value to our XPathResult
    convert_xpath_value(value)
}

/// Convert sxd-xpath Value to XPathResult
fn convert_xpath_value(value: XPathValue) -> Result<XPathResult> {
    match value {
        XPathValue::Nodeset(nodeset) => {
            let nodes: Vec<String> = nodeset
                .document_order()
                .iter()
                .map(|node| node_to_string(*node))
                .collect();
            Ok(XPathResult::NodeSet(nodes))
        }
        XPathValue::Boolean(b) => Ok(XPathResult::Boolean(b)),
        XPathValue::Number(n) => Ok(XPathResult::Number(n)),
        XPathValue::String(s) => Ok(XPathResult::String(s)),
    }
}

/// Convert an sxd-xpath node to a string representation
fn node_to_string(node: sxd_xpath::nodeset::Node) -> String {
    use sxd_xpath::nodeset::Node;

    match node {
        Node::Root(_) => String::from("<root>"),
        Node::Element(elem) => {
            let name = elem.name().local_part();

            // Get attributes
            let attrs: Vec<String> = elem
                .attributes()
                .into_iter()
                .map(|attr| format!(" {}=\"{}\"", attr.name().local_part(), attr.value()))
                .collect();
            let attrs_str = attrs.join("");

            // Get text content
            if let Some(text) = get_element_text(elem) {
                format!("<{}{}>{}</{}>", name, attrs_str, text, name)
            } else {
                format!("<{}{}/>", name, attrs_str)
            }
        }
        Node::Attribute(attr) => {
            format!("{}=\"{}\"", attr.name().local_part(), attr.value())
        }
        Node::Text(text) => text.text().to_string(),
        Node::Comment(comment) => format!("<!--{}-->", comment.text()),
        Node::ProcessingInstruction(pi) => {
            if let Some(value) = pi.value() {
                format!("<?{} {}?>", pi.target(), value)
            } else {
                format!("<?{}?>", pi.target())
            }
        }
        Node::Namespace(ns) => {
            let prefix = ns.prefix();
            if prefix.is_empty() {
                format!("xmlns=\"{}\"", ns.uri())
            } else {
                format!("xmlns:{}=\"{}\"", prefix, ns.uri())
            }
        }
    }
}

/// Get text content from an element
fn get_element_text(elem: sxd_document::dom::Element) -> Option<String> {
    let children = elem.children();
    let text_nodes: Vec<String> = children
        .iter()
        .filter_map(|child| {
            if let sxd_document::dom::ChildOfElement::Text(text) = child {
                Some(text.text().to_string())
            } else {
                None
            }
        })
        .collect();

    if text_nodes.is_empty() {
        None
    } else {
        Some(text_nodes.join(""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xpath_simple_element() {
        let xml = r#"<root><item>test</item></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let result = evaluate_xpath(&reader, "//item").unwrap();

        match result {
            XPathResult::NodeSet(nodes) => {
                assert_eq!(nodes.len(), 1);
                assert!(nodes[0].contains("item"));
                assert!(nodes[0].contains("test"));
            }
            _ => panic!("Expected NodeSet"),
        }
    }

    #[test]
    fn test_xpath_multiple_elements() {
        let xml = r#"<root><item>1</item><item>2</item><item>3</item></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let result = evaluate_xpath(&reader, "//item").unwrap();

        match result {
            XPathResult::NodeSet(nodes) => {
                assert_eq!(nodes.len(), 3);
            }
            _ => panic!("Expected NodeSet"),
        }
    }

    #[test]
    fn test_xpath_string_result() {
        let xml = r#"<root><name>John</name></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let result = evaluate_xpath(&reader, "string(//name)").unwrap();

        match result {
            XPathResult::String(s) => {
                assert_eq!(s, "John");
            }
            _ => panic!("Expected String"),
        }
    }

    #[test]
    fn test_xpath_number_result() {
        let xml = r#"<root><item>1</item><item>2</item></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let result = evaluate_xpath(&reader, "count(//item)").unwrap();

        match result {
            XPathResult::Number(n) => {
                assert_eq!(n, 2.0);
            }
            _ => panic!("Expected Number"),
        }
    }

    #[test]
    fn test_xpath_boolean_result() {
        let xml = r#"<root><item>test</item></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let result = evaluate_xpath(&reader, "boolean(//item)").unwrap();

        match result {
            XPathResult::Boolean(b) => {
                assert!(b);
            }
            _ => panic!("Expected Boolean"),
        }
    }

    #[test]
    fn test_xpath_with_attributes() {
        let xml = r#"<root><item id="1">first</item><item id="2">second</item></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let result = evaluate_xpath(&reader, "//item[@id='1']").unwrap();

        match result {
            XPathResult::NodeSet(nodes) => {
                assert_eq!(nodes.len(), 1);
                assert!(nodes[0].contains("id=\"1\""));
                assert!(nodes[0].contains("first"));
            }
            _ => panic!("Expected NodeSet"),
        }
    }

    #[test]
    fn test_xpath_invalid_expression() {
        let xml = r#"<root/>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let result = evaluate_xpath(&reader, "///invalid");

        assert!(result.is_err());
    }

    #[test]
    fn test_xpath_empty_nodeset() {
        let xml = r#"<root><item>test</item></root>"#;
        let reader = TreeReader::from_string(xml.to_string()).unwrap();
        let result = evaluate_xpath(&reader, "//nonexistent").unwrap();

        match result {
            XPathResult::NodeSet(nodes) => {
                assert_eq!(nodes.len(), 0);
            }
            _ => panic!("Expected NodeSet"),
        }
    }
}
