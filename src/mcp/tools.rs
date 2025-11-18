//! MCP tool implementations for XML operations.

use crate::models::types::XPathResult;
use crate::models::xpath::evaluate_xpath;
use crate::readers::tree::TreeReader;
use crate::schema::{parse_xsd, validate_against_schema};
use crate::utils::XmlError;
use quick_xml::events::Event;
use quick_xml::{Reader, Writer};
use serde_json::{json, Value};
use std::path::PathBuf;

/// Execute XPath query on XML
pub fn xml_query(xml_source: &str, xpath: &str, format: Option<&str>) -> Result<String, XmlError> {
    // Parse XML with tree reader
    let reader = TreeReader::from_string(xml_source.to_string())?;

    // Evaluate XPath
    let result = evaluate_xpath(&reader, xpath)?;

    // Format result based on requested format
    let output = match format {
        Some("json") => format_result_json(&result)?,
        Some("xml") => format_result_xml(&result)?,
        Some("csv") => format_result_csv(&result)?,
        _ => format_result_text(&result)?,
    };

    Ok(output)
}

fn format_result_text(result: &XPathResult) -> Result<String, XmlError> {
    match result {
        XPathResult::NodeSet(nodes) => Ok(nodes
            .iter()
            .map(|node| node.to_string())
            .collect::<Vec<_>>()
            .join("\n")),
        XPathResult::String(s) => Ok(s.clone()),
        XPathResult::Number(n) => Ok(n.to_string()),
        XPathResult::Boolean(b) => Ok(b.to_string()),
    }
}

fn format_result_json(result: &XPathResult) -> Result<String, XmlError> {
    let output = match result {
        XPathResult::NodeSet(nodes) => json!({
            "type": "nodeset",
            "count": nodes.len(),
            "nodes": nodes.iter().map(|n| n.to_string()).collect::<Vec<_>>()
        }),
        XPathResult::String(s) => json!({
            "type": "string",
            "value": s
        }),
        XPathResult::Number(n) => json!({
            "type": "number",
            "value": n
        }),
        XPathResult::Boolean(b) => json!({
            "type": "boolean",
            "value": b
        }),
    };

    Ok(serde_json::to_string_pretty(&output)
        .map_err(|e| XmlError::Custom(format!("JSON serialization error: {}", e)))?)
}

fn format_result_xml(result: &XPathResult) -> Result<String, XmlError> {
    match result {
        XPathResult::NodeSet(nodes) => {
            let mut output = String::from("<?xml version=\"1.0\"?>\n<result count=\"");
            output.push_str(&nodes.len().to_string());
            output.push_str("\">\n");

            for node in nodes {
                output.push_str("  <node>");
                output.push_str(&node.to_string());
                output.push_str("</node>\n");
            }

            output.push_str("</result>");
            Ok(output)
        }
        XPathResult::String(s) => Ok(format!(
            "<?xml version=\"1.0\"?>\n<result type=\"string\">{}</result>",
            s
        )),
        XPathResult::Number(n) => Ok(format!(
            "<?xml version=\"1.0\"?>\n<result type=\"number\">{}</result>",
            n
        )),
        XPathResult::Boolean(b) => Ok(format!(
            "<?xml version=\"1.0\"?>\n<result type=\"boolean\">{}</result>",
            b
        )),
    }
}

fn format_result_csv(result: &XPathResult) -> Result<String, XmlError> {
    match result {
        XPathResult::NodeSet(nodes) => {
            let mut output = String::from("index,content\n");
            for (i, node) in nodes.iter().enumerate() {
                output.push_str(&format!(
                    "{},\"{}\"\n",
                    i,
                    node.to_string().replace('"', "\"\"")
                ));
            }
            Ok(output)
        }
        _ => Ok(format!("value\n\"{}\"\n", format_result_text(result)?)),
    }
}

/// Validate XML well-formedness
pub fn xml_validate(xml_source: &str) -> Result<Value, XmlError> {
    let mut reader = Reader::from_str(xml_source);
    reader.config_mut().trim_text(true);
    reader.config_mut().check_end_names = true;

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(e) => {
                return Ok(json!({
                    "valid": false,
                    "error": e.to_string(),
                    "message": "XML is not well-formed"
                }));
            }
        }
        buf.clear();
    }

    Ok(json!({
        "valid": true,
        "message": "XML is well-formed"
    }))
}

/// Format XML with pretty-printing
pub fn xml_format(
    xml_source: &str,
    indent_size: Option<usize>,
    use_tabs: Option<bool>,
) -> Result<String, XmlError> {
    let indent = indent_size.unwrap_or(2);
    let _tabs = use_tabs.unwrap_or(false);

    let mut reader = Reader::from_str(xml_source);
    reader.config_mut().trim_text(true);

    let mut writer = Writer::new_with_indent(Vec::new(), b' ', indent);

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Eof) => break,
            Ok(event) => {
                writer
                    .write_event(event)
                    .map_err(|e| XmlError::Custom(format!("Write error: {}", e)))?;
            }
            Err(e) => return Err(XmlError::Custom(format!("Parse error: {}", e))),
        }
        buf.clear();
    }

    String::from_utf8(writer.into_inner())
        .map_err(|e| XmlError::Custom(format!("UTF-8 error: {}", e)))
}

/// Get XML document structure
pub fn xml_get_structure(xml_source: &str) -> Result<Value, XmlError> {
    let reader = TreeReader::from_string(xml_source.to_string())?;

    // Get root element from the document
    let root_element = reader.document().root_element();

    fn build_structure(node: &roxmltree::Node) -> Value {
        let mut obj = json!({
            "type": "element",
            "name": node.tag_name().name()
        });

        // Add attributes
        let attrs: Vec<_> = node.attributes().collect();
        if !attrs.is_empty() {
            let mut attrs_obj = serde_json::Map::new();
            for attr in attrs {
                attrs_obj.insert(
                    attr.name().to_string(),
                    Value::String(attr.value().to_string()),
                );
            }
            obj["attributes"] = Value::Object(attrs_obj);
        }

        // Add children
        let children_values: Vec<Value> = node
            .children()
            .filter_map(|child| {
                if child.is_element() {
                    Some(build_structure(&child))
                } else if child.is_text() {
                    let text = child.text().unwrap_or("");
                    if !text.trim().is_empty() {
                        Some(json!({
                            "type": "text",
                            "content": text
                        }))
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .collect();

        if !children_values.is_empty() {
            obj["children"] = json!(children_values);
        }

        obj
    }

    let structure = build_structure(&root_element);

    Ok(json!({
        "root": structure
    }))
}

/// Validate XML against XSD schema
pub fn xml_validate_schema(xml_source: &str, schema_path: Option<&str>) -> Result<Value, XmlError> {
    // Determine schema path
    let schema_path_buf = if let Some(path) = schema_path {
        PathBuf::from(path)
    } else {
        return Err(XmlError::Custom(
            "schema_path is required for schema validation".to_string(),
        ));
    };

    // Parse schema
    let schema = parse_xsd(&schema_path_buf).map_err(|e| {
        XmlError::Custom(format!("Failed to parse schema at {:?}: {}", schema_path_buf, e))
    })?;

    // Validate XML against schema
    let result = validate_against_schema(xml_source, &schema).map_err(|e| {
        XmlError::Custom(format!("Validation error: {}", e))
    })?;

    // Convert validation result to JSON
    if result.valid {
        Ok(json!({
            "valid": true,
            "message": "XML is valid according to schema"
        }))
    } else {
        let errors: Vec<Value> = result
            .errors
            .iter()
            .map(|err| {
                json!({
                    "line": err.line,
                    "column": err.column,
                    "element": err.element,
                    "message": err.message,
                    "constraint": err.constraint
                })
            })
            .collect();

        Ok(json!({
            "valid": false,
            "errors": errors,
            "message": format!("XML is NOT valid according to schema ({} errors found)", errors.len())
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xml_validate_valid() {
        let xml = "<root><child>text</child></root>";
        let result = xml_validate(xml).unwrap();
        assert_eq!(result["valid"], true);
    }

    #[test]
    fn test_xml_validate_invalid() {
        // This XML has mismatched closing tags
        let xml = "<root><child>text</root>";
        let result = xml_validate(xml).unwrap();
        assert_eq!(result["valid"], false);
    }

    #[test]
    fn test_xml_format() {
        let xml = "<root><child>text</child></root>";
        let result = xml_format(xml, Some(2), Some(false)).unwrap();
        assert!(result.contains("<child>"));
    }

    #[test]
    fn test_xml_get_structure() {
        let xml = r#"<root id="1"><child>text</child></root>"#;
        let result = xml_get_structure(xml).unwrap();
        assert_eq!(result["root"]["type"], "element");
        assert_eq!(result["root"]["name"], "root");
    }

    #[test]
    fn test_xml_query() {
        let xml = "<root><title>Test</title></root>";
        let result = xml_query(xml, "//title", None).unwrap();
        assert!(result.contains("Test"));
    }

    #[test]
    fn test_xml_validate_schema_valid() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        // Create a simple XSD schema
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

        let xml = r#"<?xml version="1.0"?>
<root>test</root>"#;

        let mut schema_file = NamedTempFile::new().unwrap();
        schema_file.write_all(xsd.as_bytes()).unwrap();
        schema_file.flush().unwrap();

        let result = xml_validate_schema(xml, Some(schema_file.path().to_str().unwrap())).unwrap();
        assert_eq!(result["valid"], true);
    }

    #[test]
    fn test_xml_validate_schema_invalid() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        // Create XSD with required attribute
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:attribute name="isbn" type="xs:string" use="required"/>
  </xs:complexType>
</xs:schema>"#;

        // XML without required attribute
        let xml = r#"<?xml version="1.0"?>
<book>test</book>"#;

        let mut schema_file = NamedTempFile::new().unwrap();
        schema_file.write_all(xsd.as_bytes()).unwrap();
        schema_file.flush().unwrap();

        let result = xml_validate_schema(xml, Some(schema_file.path().to_str().unwrap())).unwrap();
        assert_eq!(result["valid"], false);
        assert!(result["errors"].is_array());
    }
}
