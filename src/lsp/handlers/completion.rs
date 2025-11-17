//! Code completion handler.
//!
//! Provides schema-aware completions for XML elements and attributes.

use roxmltree::Document as RoxmlDocument;
use std::collections::HashSet;
use std::sync::Arc;
use tower_lsp::lsp_types::*;

use crate::lsp::document::Document;
use crate::lsp::handlers::schema_discovery::discover_schema_for_document;
use crate::schema::{Schema, SchemaRegistry};

/// Get completions at a specific position.
pub fn get_completions(
    document: &Document,
    position: Position,
    schema_registry: &Arc<SchemaRegistry>,
) -> Option<Vec<CompletionItem>> {
    // Parse document with roxmltree (ignore errors for partial documents)
    let content = &document.content;

    // Try to discover schema for this document (with xsi:schemaLocation support)
    let schema = discover_schema_for_document(&document.uri, content, schema_registry);

    // Analyze context around cursor
    let context = analyze_completion_context(content, position)?;

    match context {
        CompletionContext::ClosingTag(tag) => Some(get_closing_tag_completion(&tag)),
        CompletionContext::ElementName => {
            if let Some(ref s) = schema {
                Some(get_schema_element_completions(content, s, position))
            } else {
                Some(get_element_completions(content))
            }
        }
        CompletionContext::AttributeName(element) => {
            if let Some(ref s) = schema {
                Some(get_schema_attribute_completions(&element, s))
            } else {
                Some(get_attribute_completions(content, &element))
            }
        }
        CompletionContext::None => None,
    }
}

#[derive(Debug)]
enum CompletionContext {
    ClosingTag(String),    // </ -> suggest closing tag
    ElementName,           // < -> suggest element names
    AttributeName(String), // <element  -> suggest attributes
    None,
}

/// Analyze the context to determine what kind of completion to provide.
fn analyze_completion_context(content: &str, position: Position) -> Option<CompletionContext> {
    // Get the line content up to cursor
    let lines: Vec<&str> = content.lines().collect();
    if position.line as usize >= lines.len() {
        return None;
    }

    let line = lines[position.line as usize];
    let char_pos = position.character as usize;
    if char_pos > line.len() {
        return None;
    }

    let before_cursor = &line[..char_pos];

    // Check for closing tag context: </
    if before_cursor.ends_with("</") {
        // Find the most recent unclosed tag
        if let Some(tag) = find_unclosed_tag(content, position) {
            return Some(CompletionContext::ClosingTag(tag));
        }
    }

    // Check for element name context: <
    if before_cursor.ends_with('<') && !before_cursor.ends_with("</") {
        return Some(CompletionContext::ElementName);
    }

    // Check for attribute context: <element |
    if let Some(element) = find_current_element(before_cursor) {
        return Some(CompletionContext::AttributeName(element));
    }

    Some(CompletionContext::None)
}

/// Find the most recent unclosed tag.
fn find_unclosed_tag(content: &str, _position: Position) -> Option<String> {
    // Simple implementation: find last opening tag
    // In production, this would need proper XML parsing
    let re = regex::Regex::new(r"<(\w+)[^>]*>").ok()?;

    if let Some(cap) = re.captures_iter(content).last() {
        return Some(cap[1].to_string());
    }

    None
}

/// Find the element name in the current tag.
fn find_current_element(line: &str) -> Option<String> {
    // Look for pattern: <element ...cursor
    let re = regex::Regex::new(r"<(\w+)\s+[^>]*$").ok()?;

    if let Some(cap) = re.captures(line) {
        return Some(cap[1].to_string());
    }

    None
}

/// Get closing tag completion.
fn get_closing_tag_completion(tag: &str) -> Vec<CompletionItem> {
    vec![CompletionItem {
        label: format!("{}>", tag),
        kind: Some(CompletionItemKind::SNIPPET),
        detail: Some("Close tag".to_string()),
        insert_text: Some(format!("{}>", tag)),
        insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
        ..Default::default()
    }]
}

/// Get element name completions from document.
fn get_element_completions(content: &str) -> Vec<CompletionItem> {
    let mut elements = HashSet::new();

    // Extract all element names from the document
    if let Ok(doc) = RoxmlDocument::parse(content) {
        collect_elements(&doc.root(), &mut elements);
    }

    elements
        .into_iter()
        .map(|name| CompletionItem {
            label: name.clone(),
            kind: Some(CompletionItemKind::CLASS),
            detail: Some("XML element".to_string()),
            insert_text: Some(format!("{}>\n  $1\n</{}>", name, name)),
            insert_text_format: Some(InsertTextFormat::SNIPPET),
            ..Default::default()
        })
        .collect()
}

/// Collect all element names from the document.
fn collect_elements(node: &roxmltree::Node, elements: &mut HashSet<String>) {
    if node.is_element() {
        elements.insert(node.tag_name().name().to_string());
    }

    for child in node.children() {
        collect_elements(&child, elements);
    }
}

/// Get attribute completions for an element.
fn get_attribute_completions(content: &str, element: &str) -> Vec<CompletionItem> {
    let mut attributes = HashSet::new();

    // Extract all attributes used with this element in the document
    if let Ok(doc) = RoxmlDocument::parse(content) {
        collect_attributes_for_element(&doc.root(), element, &mut attributes);
    }

    // Always suggest common attributes
    for common in ["id", "class", "name"] {
        attributes.insert(common.to_string());
    }

    attributes
        .into_iter()
        .map(|name| CompletionItem {
            label: name.clone(),
            kind: Some(CompletionItemKind::PROPERTY),
            detail: Some("Attribute".to_string()),
            insert_text: Some(format!("{}=\"$1\"", name)),
            insert_text_format: Some(InsertTextFormat::SNIPPET),
            ..Default::default()
        })
        .collect()
}

/// Collect all attributes for a specific element.
fn collect_attributes_for_element(
    node: &roxmltree::Node,
    element: &str,
    attributes: &mut HashSet<String>,
) {
    if node.is_element() && node.tag_name().name() == element {
        for attr in node.attributes() {
            attributes.insert(attr.name().to_string());
        }
    }

    for child in node.children() {
        collect_attributes_for_element(&child, element, attributes);
    }
}

/// Get schema-aware element completions.
///
/// This function provides completions based on the schema definition,
/// showing only elements that are valid in the current context.
fn get_schema_element_completions(
    content: &str,
    schema: &Schema,
    position: Position,
) -> Vec<CompletionItem> {
    let mut completions = Vec::new();

    // Parse document to find parent element
    let parent_element = if let Ok(doc) = RoxmlDocument::parse(content) {
        find_parent_element_at_position(&doc, position)
    } else {
        None
    };

    if let Some(parent_name) = parent_element {
        // Find the complex type for this parent element
        if let Some(element_def) = schema.get_element(&parent_name) {
            if let Some(type_name) = &element_def.type_name {
                // Strip namespace prefix for lookup
                let type_local = type_name.split(':').last().unwrap_or(type_name);
                if let Some(complex_type) = schema.get_complex_type(type_local) {
                    // Add completions for allowed child elements
                    for child_elem in &complex_type.allowed_elements {
                        let detail = if child_elem.min_occurs > 0 {
                            format!(
                                "Required element ({}..{})",
                                child_elem.min_occurs,
                                child_elem
                                    .max_occurs
                                    .map_or("∞".to_string(), |m| m.to_string())
                            )
                        } else {
                            format!(
                                "Optional element ({}..{})",
                                child_elem.min_occurs,
                                child_elem
                                    .max_occurs
                                    .map_or("∞".to_string(), |m| m.to_string())
                            )
                        };

                        completions.push(CompletionItem {
                            label: child_elem.name.clone(),
                            kind: Some(CompletionItemKind::CLASS),
                            detail: Some(detail),
                            documentation: child_elem.documentation.as_ref().map(|doc| {
                                Documentation::MarkupContent(MarkupContent {
                                    kind: MarkupKind::Markdown,
                                    value: doc.clone(),
                                })
                            }),
                            insert_text: Some(format!(
                                "{}>\n  $1\n</{}>",
                                child_elem.name, child_elem.name
                            )),
                            insert_text_format: Some(InsertTextFormat::SNIPPET),
                            ..Default::default()
                        });
                    }

                    return completions;
                }
            }
        }
    } else {
        // At root level - suggest global elements
        for (name, elem_def) in schema.global_elements.iter() {
            let detail = "Root element".to_string();

            completions.push(CompletionItem {
                label: name.clone(),
                kind: Some(CompletionItemKind::CLASS),
                detail: Some(detail),
                documentation: elem_def.documentation.as_ref().map(|doc| {
                    Documentation::MarkupContent(MarkupContent {
                        kind: MarkupKind::Markdown,
                        value: doc.clone(),
                    })
                }),
                insert_text: Some(format!("{}>\n  $1\n</{}>", name, name)),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                ..Default::default()
            });
        }

        return completions;
    }

    // Fallback to document-based completions if schema doesn't help
    get_element_completions(content)
}

/// Get schema-aware attribute completions.
///
/// This function provides completions based on the schema definition,
/// showing only attributes that are valid for the element and marking
/// required vs optional attributes.
fn get_schema_attribute_completions(element: &str, schema: &Schema) -> Vec<CompletionItem> {
    let mut completions = Vec::new();

    // Find the element definition
    if let Some(element_def) = schema.get_element(element) {
        if let Some(type_name) = &element_def.type_name {
            // Strip namespace prefix for lookup
            let type_local = type_name.split(':').last().unwrap_or(type_name);
            if let Some(complex_type) = schema.get_complex_type(type_local) {
                // Add completions for allowed attributes
                for attr_def in &complex_type.allowed_attributes {
                    let detail = if attr_def.required {
                        "Required attribute".to_string()
                    } else {
                        "Optional attribute".to_string()
                    };

                    let mut label = attr_def.name.clone();
                    if attr_def.required {
                        label.push_str(" (required)");
                    }

                    completions.push(CompletionItem {
                        label,
                        kind: Some(CompletionItemKind::PROPERTY),
                        detail: Some(detail),
                        documentation: attr_def.documentation.as_ref().map(|doc| {
                            Documentation::MarkupContent(MarkupContent {
                                kind: MarkupKind::Markdown,
                                value: doc.clone(),
                            })
                        }),
                        insert_text: Some(format!("{}=\"$1\"", attr_def.name)),
                        insert_text_format: Some(InsertTextFormat::SNIPPET),
                        // Mark required attributes with higher priority
                        sort_text: if attr_def.required {
                            Some(format!("0_{}", attr_def.name))
                        } else {
                            Some(format!("1_{}", attr_def.name))
                        },
                        ..Default::default()
                    });
                }

                return completions;
            }
        }
    }

    // Fallback: no schema info for this element
    vec![]
}

/// Find the parent element at a specific position in the document.
fn find_parent_element_at_position(doc: &RoxmlDocument, position: Position) -> Option<String> {
    // Convert position to byte offset (approximate)
    let offset = position_to_byte_offset(doc.input_text(), position)?;

    // Find the element containing this position
    let node = find_element_at_offset(&doc.root(), offset)?;

    // Return the parent element name if it's an element
    if node.is_element() {
        Some(node.tag_name().name().to_string())
    } else {
        None
    }
}

/// Find the element node at a specific byte offset.
fn find_element_at_offset<'a>(
    node: &roxmltree::Node<'a, 'a>,
    offset: usize,
) -> Option<roxmltree::Node<'a, 'a>> {
    let range = node.range();
    if offset < range.start || offset >= range.end {
        return None;
    }

    // Check children first (most specific match)
    for child in node.children().filter(|n| n.is_element()) {
        if let Some(found) = find_element_at_offset(&child, offset) {
            return Some(found);
        }
    }

    // Return this node if it's an element
    if node.is_element() {
        Some(*node)
    } else {
        None
    }
}

/// Convert LSP position to approximate byte offset.
fn position_to_byte_offset(content: &str, position: Position) -> Option<usize> {
    let mut current_line = 0;
    let mut current_character = 0;

    for (offset, ch) in content.char_indices() {
        if current_line == position.line && current_character == position.character {
            return Some(offset);
        }

        if ch == '\n' {
            current_line += 1;
            current_character = 0;
        } else {
            current_character += ch.len_utf16() as u32;
        }
    }

    // Handle end of file
    if current_line == position.line && current_character == position.character {
        Some(content.len())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::NamedTempFile;

    #[test]
    fn test_closing_tag_completion() {
        let completions = get_closing_tag_completion("root");
        assert_eq!(completions.len(), 1);
        assert_eq!(completions[0].label, "root>");
    }

    #[test]
    fn test_element_completions() {
        let xml = "<root><child></child><item></item></root>";
        let completions = get_element_completions(xml);

        assert!(completions.len() >= 2);
        let labels: Vec<_> = completions.iter().map(|c| c.label.as_str()).collect();
        assert!(labels.contains(&"root"));
        assert!(labels.contains(&"child"));
    }

    #[test]
    fn test_attribute_completions() {
        let xml = r#"<root><section id="test" class="intro"></section></root>"#;
        let completions = get_attribute_completions(xml, "section");

        assert!(completions.len() >= 2);
        let labels: Vec<_> = completions.iter().map(|c| c.label.as_str()).collect();
        assert!(labels.contains(&"id"));
        assert!(labels.contains(&"class"));
    }

    #[test]
    fn test_schema_aware_element_completions() {
        // Create a simple XSD schema
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="catalog" type="CatalogType"/>
  <xs:complexType name="CatalogType">
    <xs:sequence>
      <xs:element name="book" type="xs:string" minOccurs="0" maxOccurs="unbounded"/>
      <xs:element name="magazine" type="xs:string" minOccurs="0" maxOccurs="unbounded"/>
    </xs:sequence>
  </xs:complexType>
</xs:schema>"#;

        let mut schema_file = NamedTempFile::new().unwrap();
        use std::io::Write;
        schema_file.write_all(xsd.as_bytes()).unwrap();
        schema_file.flush().unwrap();

        // Parse schema
        let registry = Arc::new(SchemaRegistry::new());
        let schema = registry.parse_and_cache(schema_file.path()).unwrap();

        // Test completions for root level
        let xml = "";
        let completions = get_schema_element_completions(
            xml,
            &schema,
            Position {
                line: 0,
                character: 0,
            },
        );

        // Should suggest "catalog" as root element
        assert_eq!(completions.len(), 1);
        assert_eq!(completions[0].label, "catalog");
        assert!(completions[0].detail.is_some());
    }

    #[test]
    fn test_schema_aware_attribute_completions() {
        // Create XSD with attributes
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:attribute name="isbn" type="xs:string" use="required"/>
    <xs:attribute name="edition" type="xs:string"/>
  </xs:complexType>
</xs:schema>"#;

        let mut schema_file = NamedTempFile::new().unwrap();
        use std::io::Write;
        schema_file.write_all(xsd.as_bytes()).unwrap();
        schema_file.flush().unwrap();

        // Parse schema
        let registry = Arc::new(SchemaRegistry::new());
        let schema = registry.parse_and_cache(schema_file.path()).unwrap();

        // Test attribute completions
        let completions = get_schema_attribute_completions("book", &schema);

        // Should have 2 attributes
        assert_eq!(completions.len(), 2);

        // Check that isbn is marked as required
        let isbn = completions
            .iter()
            .find(|c| c.label.contains("isbn"))
            .unwrap();
        assert!(isbn.label.contains("(required)"));
        assert_eq!(isbn.detail.as_deref(), Some("Required attribute"));

        // Check that edition is optional
        let edition = completions
            .iter()
            .find(|c| c.label.contains("edition"))
            .unwrap();
        assert!(!edition.label.contains("(required)"));
    }

    #[test]
    fn test_schema_discovery_from_document() {
        // Create temporary directory
        let temp_dir = tempfile::tempdir().unwrap();

        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

        let xml = r#"<?xml version="1.0"?>
<root>test</root>"#;

        // Create XSD file
        let xsd_path = temp_dir.path().join("test.xsd");
        fs::write(&xsd_path, xsd).unwrap();

        // Create matching XML file
        let xml_path = temp_dir.path().join("test.xml");
        fs::write(&xml_path, xml).unwrap();

        let registry = Arc::new(SchemaRegistry::new());
        let url = Url::from_file_path(&xml_path).unwrap();

        // Test schema discovery
        let schema = discover_schema_for_document(&url, xml, &registry);
        assert!(schema.is_some(), "Should discover schema by file extension");
    }
}
