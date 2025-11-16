//! Hover information handler.
//!
//! Provides element and attribute information on hover.

use roxmltree::Document as RoxmlDocument;
use tower_lsp::lsp_types::*;

use crate::lsp::document::Document;

/// Get hover information at a specific position.
pub fn get_hover(document: &Document, position: Position) -> Option<Hover> {
    // Parse document with roxmltree
    let doc = match RoxmlDocument::parse(&document.content) {
        Ok(d) => d,
        Err(e) => {
            log::warn!("Failed to parse document for hover: {}", e);
            return None;
        }
    };

    // Convert LSP position to byte offset
    let offset = position_to_byte_offset(&document.content, position)?;

    // Find node at position
    let node = find_node_at_offset(&doc, offset)?;

    if !node.is_element() {
        return None;
    }

    // Build hover content
    let content = build_hover_content(&node);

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

/// Find the XML node at a specific byte offset.
fn find_node_at_offset<'a>(doc: &'a RoxmlDocument, offset: usize) -> Option<roxmltree::Node<'a, 'a>> {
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

    #[test]
    fn test_get_hover_element() {
        let doc = Document {
            uri: "file:///test.xml".parse().unwrap(),
            content: r#"<root>
  <section id="intro">
    <title>Test</title>
  </section>
</root>"#.to_string(),
            version: 1,
        };

        // Hover over "section" element (line 1, after whitespace)
        let position = Position { line: 1, character: 4 };
        let hover = get_hover(&doc, position).unwrap();

        if let HoverContents::Markup(markup) = hover.contents {
            assert!(markup.value.contains("section"));
            assert!(markup.value.contains("id=\"intro\""));
        } else {
            panic!("Expected Markup hover contents");
        }
    }

    #[test]
    fn test_get_element_path() {
        let xml = r#"<root><section><title>Test</title></section></root>"#;
        let doc = RoxmlDocument::parse(xml).unwrap();
        
        let root = doc.root_element();
        let section = root.first_element_child().unwrap();
        let title = section.first_element_child().unwrap();

        assert_eq!(get_element_path(&title), "/root/section/title");
    }

    #[test]
    fn test_position_to_byte_offset() {
        let content = "hello\nworld";
        assert_eq!(position_to_byte_offset(content, Position { line: 0, character: 0 }), Some(0));
        assert_eq!(position_to_byte_offset(content, Position { line: 1, character: 0 }), Some(6));
    }
}
