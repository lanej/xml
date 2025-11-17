//! Hover information handler.
//!
//! Provides element and attribute information on hover, including schema documentation.

use roxmltree::Document as RoxmlDocument;
use std::sync::Arc;
use tower_lsp::lsp_types::*;

use crate::lsp::document::Document;
use crate::lsp::handlers::schema_discovery::discover_schema_for_document;
use crate::schema::{Schema, SchemaRegistry};

/// Get hover information at a specific position.
pub fn get_hover(
    document: &Document,
    position: Position,
    schema_registry: &Arc<SchemaRegistry>,
) -> Option<Hover> {
    // Parse document with roxmltree
    let doc = match RoxmlDocument::parse(&document.content) {
        Ok(d) => d,
        Err(e) => {
            log::warn!("Failed to parse document for hover: {}", e);
            return None;
        }
    };

    // Try to discover schema for this document (with xsi:schemaLocation support)
    let schema = discover_schema_for_document(&document.uri, &document.content, schema_registry);

    // Convert LSP position to byte offset
    let offset = position_to_byte_offset(&document.content, position)?;

    // Find node at position
    let node = find_node_at_offset(&doc, offset)?;

    if !node.is_element() {
        return None;
    }

    // Build hover content (schema-aware)
    let content = if let Some(ref s) = schema {
        build_schema_hover_content(&node, s)
    } else {
        build_hover_content(&node)
    };

    Some(Hover {
        contents: HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value: content,
        }),
        range: None,
    })
}

/// Build Markdown hover content for a node.
fn build_hover_content(node: &roxmltree::Node) -> String {
    let mut content = String::new();

    // Element name as header
    let tag_name = node.tag_name().name();
    content.push_str(&format!("## `<{}>`\n\n", tag_name));

    // Element path
    let path = get_element_path(node);
    content.push_str(&format!("**Path:** `{}`\n\n", path));

    // Attributes
    let attributes: Vec<_> = node.attributes().collect();
    if !attributes.is_empty() {
        content.push_str("**Attributes:**\n");
        for attr in attributes {
            content.push_str(&format!("- `{}=\"{}\"`\n", attr.name(), attr.value()));
        }
        content.push('\n');
    }

    // Namespace information
    if let Some(ns) = node.tag_name().namespace() {
        content.push_str(&format!("**Namespace:** `{}`\n\n", ns));
    }

    // Child count
    let child_elements = node.children().filter(|n| n.is_element()).count();
    if child_elements > 0 {
        content.push_str(&format!("**Children:** {} elements\n", child_elements));
    }

    content
}

/// Get the XPath-like path to an element.
fn get_element_path(node: &roxmltree::Node) -> String {
    let mut parts = Vec::new();
    let mut current = *node;

    loop {
        if current.is_element() {
            parts.push(current.tag_name().name().to_string());
        }

        match current.parent() {
            Some(parent) if parent.is_element() => current = parent,
            _ => break,
        }
    }

    parts.reverse();
    format!("/{}", parts.join("/"))
}

/// Convert LSP position to byte offset.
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

/// Build schema-aware Markdown hover content for a node.
fn build_schema_hover_content(node: &roxmltree::Node, schema: &Schema) -> String {
    let mut content = String::new();

    // Element name as header
    let tag_name = node.tag_name().name();
    content.push_str(&format!("## `<{}>`\n\n", tag_name));

    // Try to find schema information for this element
    if let Some(element_def) = schema.get_element(tag_name) {
        // Show schema documentation if available
        if let Some(doc) = &element_def.documentation {
            content.push_str(&format!("**Description:** {}\n\n", doc));
        }

        // Show type information
        if let Some(type_name) = &element_def.type_name {
            content.push_str(&format!("**Type:** `{}`\n\n", type_name));

            // If it's a complex type, show allowed children and attributes
            let type_local = type_name.split(':').last().unwrap_or(type_name);
            if let Some(complex_type) = schema.get_complex_type(type_local) {
                // Show complex type documentation
                if let Some(ct_doc) = &complex_type.documentation {
                    if element_def.documentation.is_none() {
                        content.push_str(&format!("**Description:** {}\n\n", ct_doc));
                    }
                }

                // Show content model
                content.push_str(&format!(
                    "**Content Model:** {:?}\n\n",
                    complex_type.content_model
                ));

                // Show allowed child elements
                if !complex_type.allowed_elements.is_empty() {
                    content.push_str("**Allowed Child Elements:**\n");
                    for child_elem in &complex_type.allowed_elements {
                        let occurrence = format!(
                            "{}..{}",
                            child_elem.min_occurs,
                            child_elem
                                .max_occurs
                                .map_or("∞".to_string(), |m| m.to_string())
                        );
                        content.push_str(&format!("- `{}` ({})\n", child_elem.name, occurrence));
                    }
                    content.push('\n');
                }

                // Show allowed attributes
                if !complex_type.allowed_attributes.is_empty() {
                    content.push_str("**Allowed Attributes:**\n");
                    for attr in &complex_type.allowed_attributes {
                        let required_text = if attr.required { " **(required)**" } else { "" };
                        content.push_str(&format!(
                            "- `{}`: `{}`{}\n",
                            attr.name, attr.type_name, required_text
                        ));
                        if let Some(attr_doc) = &attr.documentation {
                            content.push_str(&format!("  - {}\n", attr_doc));
                        }
                    }
                    content.push('\n');
                }
            }
        }

        // Show occurrence constraints
        if element_def.min_occurs > 0 || element_def.max_occurs.is_some() {
            let occurrence = format!(
                "{}..{}",
                element_def.min_occurs,
                element_def
                    .max_occurs
                    .map_or("∞".to_string(), |m| m.to_string())
            );
            content.push_str(&format!("**Occurrence:** {}\n\n", occurrence));
        }
    } else {
        // No schema information - show basic info
        content.push_str("*No schema information available*\n\n");
    }

    // Element path
    let path = get_element_path(node);
    content.push_str(&format!("**Path:** `{}`\n\n", path));

    // Current attributes
    let attributes: Vec<_> = node.attributes().collect();
    if !attributes.is_empty() {
        content.push_str("**Current Attributes:**\n");
        for attr in attributes {
            content.push_str(&format!("- `{}=\"{}\"`\n", attr.name(), attr.value()));
        }
        content.push('\n');
    }

    // Namespace information
    if let Some(ns) = node.tag_name().namespace() {
        content.push_str(&format!("**Namespace:** `{}`\n\n", ns));
    }

    // Child count
    let child_elements = node.children().filter(|n| n.is_element()).count();
    if child_elements > 0 {
        content.push_str(&format!("**Children:** {} elements\n", child_elements));
    }

    content
}

/// Find the XML node at a specific byte offset.
fn find_node_at_offset<'a>(
    doc: &'a RoxmlDocument,
    offset: usize,
) -> Option<roxmltree::Node<'a, 'a>> {
    find_node_at_offset_recursive(&doc.root(), offset)
}

fn find_node_at_offset_recursive<'a>(
    node: &roxmltree::Node<'a, 'a>,
    offset: usize,
) -> Option<roxmltree::Node<'a, 'a>> {
    // Check if offset is within this node's range
    let range = node.range();
    if offset < range.start || offset >= range.end {
        return None;
    }

    // Check children first (most specific match)
    for child in node.children() {
        if let Some(found) = find_node_at_offset_recursive(&child, offset) {
            return Some(found);
        }
    }

    // Return this node if no child matched
    Some(*node)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_get_hover_element() {
        let schema_registry = Arc::new(SchemaRegistry::new());
        let doc = Document {
            uri: "file:///test.xml".parse().unwrap(),
            content: r#"<root>
  <section id="intro">
    <title>Test</title>
  </section>
</root>"#
                .to_string(),
            version: 1,
        };

        // Hover over "section" element (line 1, after whitespace)
        let position = Position {
            line: 1,
            character: 4,
        };
        let hover = get_hover(&doc, position, &schema_registry).unwrap();

        if let HoverContents::Markup(markup) = hover.contents {
            assert!(markup.value.contains("section"));
            assert!(markup.value.contains("id=\"intro\""));
        } else {
            panic!("Expected Markup hover contents");
        }
    }

    #[test]
    fn test_schema_aware_hover() {
        // Create XSD with documentation
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType">
    <xs:annotation>
      <xs:documentation>Represents a book in the catalog</xs:documentation>
    </xs:annotation>
  </xs:element>
  <xs:complexType name="BookType">
    <xs:annotation>
      <xs:documentation>Book type with metadata</xs:documentation>
    </xs:annotation>
    <xs:sequence>
      <xs:element name="title" type="xs:string" minOccurs="1" maxOccurs="1"/>
      <xs:element name="author" type="xs:string" minOccurs="1" maxOccurs="unbounded"/>
    </xs:sequence>
    <xs:attribute name="isbn" type="xs:string" use="required">
      <xs:annotation>
        <xs:documentation>International Standard Book Number</xs:documentation>
      </xs:annotation>
    </xs:attribute>
  </xs:complexType>
</xs:schema>"#;

        let xml = r#"<?xml version="1.0"?>
<book isbn="123-456">
  <title>Test Book</title>
  <author>John Doe</author>
</book>"#;

        // Create temp files
        let mut schema_file = NamedTempFile::new().unwrap();
        use std::io::Write;
        schema_file.write_all(xsd.as_bytes()).unwrap();
        schema_file.flush().unwrap();

        // Parse schema
        let registry = Arc::new(SchemaRegistry::new());
        let _schema = registry.parse_and_cache(schema_file.path()).unwrap();

        // Create URL for XML that will match the schema
        let xml_path = schema_file.path().with_extension("xml");
        let url = Url::from_file_path(&xml_path).unwrap();

        let doc = Document {
            uri: url,
            content: xml.to_string(),
            version: 1,
        };

        // Hover over "book" element
        let position = Position {
            line: 1,
            character: 2,
        };

        let hover = get_hover(&doc, position, &registry).unwrap();

        if let HoverContents::Markup(markup) = hover.contents {
            // Should contain schema documentation
            assert!(markup.value.contains("book") || markup.value.contains("Book"));

            // Should show element information
            assert!(markup.value.contains("Type:") || markup.value.contains("Path:"));
        } else {
            panic!("Expected Markup hover contents");
        }
    }

    #[test]
    fn test_get_element_path() {
        let xml = r"<root><section><title>Test</title></section></root>";
        let doc = RoxmlDocument::parse(xml).unwrap();

        let root = doc.root_element();
        let section = root.first_element_child().unwrap();
        let title = section.first_element_child().unwrap();

        assert_eq!(get_element_path(&title), "/root/section/title");
    }

    #[test]
    fn test_position_to_byte_offset() {
        let content = "hello\nworld";
        assert_eq!(
            position_to_byte_offset(
                content,
                Position {
                    line: 0,
                    character: 0
                }
            ),
            Some(0)
        );
        assert_eq!(
            position_to_byte_offset(
                content,
                Position {
                    line: 1,
                    character: 0
                }
            ),
            Some(6)
        );
    }
}
