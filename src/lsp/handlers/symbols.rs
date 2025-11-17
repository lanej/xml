//! Document symbols and folding range handlers.
//!
//! Provides document outline and navigation features.

use roxmltree::Document as RoxmlDocument;
use tower_lsp::lsp_types::*;

use crate::lsp::document::Document;

/// Get document symbols for outline view.
///
/// Returns a hierarchical tree of symbols representing the XML structure.
pub fn get_document_symbols(document: &Document) -> Option<Vec<DocumentSymbol>> {
    // Parse document with roxmltree
    let doc = match RoxmlDocument::parse(&document.content) {
        Ok(d) => d,
        Err(e) => {
            log::warn!("Failed to parse document for symbols: {}", e);
            return None;
        }
    };

    let root = doc.root_element();
    let mut symbols = Vec::new();

    // Build symbol tree from XML tree
    if let Some(symbol) = build_symbol(&root, &document.content) {
        symbols.push(symbol);
    }

    Some(symbols)
}

/// Build a DocumentSymbol from an XML node.
#[allow(deprecated)]
fn build_symbol(node: &roxmltree::Node, content: &str) -> Option<DocumentSymbol> {
    if !node.is_element() {
        return None;
    }

    // Get element name
    let tag_name = node.tag_name().name();

    // Build name with attributes (e.g., "section [id=intro]")
    let mut name = tag_name.to_string();
    let attributes: Vec<String> = node
        .attributes()
        .map(|attr| format!("{}={}", attr.name(), attr.value()))
        .collect();
    if !attributes.is_empty() {
        name.push_str(" [");
        name.push_str(&attributes.join(", "));
        name.push(']');
    }

    // Calculate range
    let range = node_to_range(node, content);

    // Recursively build children
    let children: Vec<DocumentSymbol> = node
        .children()
        .filter_map(|child| build_symbol(&child, content))
        .collect();

    Some(DocumentSymbol {
        name,
        detail: Some(tag_name.to_string()),
        kind: SymbolKind::OBJECT, // XML elements as objects
        tags: None,
        deprecated: None,
        range,
        selection_range: range, // Same as range for now
        children: if children.is_empty() {
            None
        } else {
            Some(children)
        },
    })
}

/// Convert roxmltree node range to LSP Range.
fn node_to_range(node: &roxmltree::Node, content: &str) -> Range {
    // roxmltree provides byte ranges
    let start_pos = node.range().start;
    let end_pos = node.range().end;

    let start = byte_offset_to_position(content, start_pos);
    let end = byte_offset_to_position(content, end_pos);

    Range { start, end }
}

/// Convert byte offset to LSP Position.
fn byte_offset_to_position(content: &str, offset: usize) -> Position {
    let mut line = 0;
    let mut character = 0;

    for (i, ch) in content.char_indices() {
        if i >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            character = 0;
        } else {
            character += ch.len_utf16() as u32;
        }
    }

    Position { line, character }
}

/// Get folding ranges for code folding.
pub fn get_folding_ranges(document: &Document) -> Option<Vec<FoldingRange>> {
    // Parse document with roxmltree
    let doc = match RoxmlDocument::parse(&document.content) {
        Ok(d) => d,
        Err(e) => {
            log::warn!("Failed to parse document for folding: {}", e);
            return None;
        }
    };

    let root = doc.root_element();
    let mut ranges = Vec::new();

    // Build folding ranges from XML tree
    build_folding_ranges(&root, &document.content, &mut ranges);

    Some(ranges)
}

/// Build folding ranges recursively.
fn build_folding_ranges(node: &roxmltree::Node, content: &str, ranges: &mut Vec<FoldingRange>) {
    if !node.is_element() {
        return;
    }

    // Get node range
    let start_pos = byte_offset_to_position(content, node.range().start);
    let end_pos = byte_offset_to_position(content, node.range().end);

    // Only create folding range if element spans multiple lines
    if end_pos.line > start_pos.line {
        ranges.push(FoldingRange {
            start_line: start_pos.line,
            start_character: Some(start_pos.character),
            end_line: end_pos.line,
            end_character: Some(end_pos.character),
            kind: Some(FoldingRangeKind::Region),
            collapsed_text: None,
        });
    }

    // Recursively process children
    for child in node.children() {
        build_folding_ranges(&child, content, ranges);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_document_symbols() {
        let doc = Document {
            uri: "file:///test.xml".parse().unwrap(),
            content: r#"<root>
  <section id="intro">
    <title>Introduction</title>
  </section>
</root>"#
                .to_string(),
            version: 1,
        };

        let symbols = get_document_symbols(&doc).unwrap();
        assert_eq!(symbols.len(), 1);
        assert_eq!(symbols[0].name, "root");

        // Check children
        let children = symbols[0].children.as_ref().unwrap();
        assert_eq!(children.len(), 1);
        assert!(children[0].name.contains("section"));
        assert!(children[0].name.contains("id=intro"));
    }

    #[test]
    fn test_get_folding_ranges() {
        let doc = Document {
            uri: "file:///test.xml".parse().unwrap(),
            content: r#"<root>
  <child>text</child>
</root>"#
                .to_string(),
            version: 1,
        };

        let ranges = get_folding_ranges(&doc).unwrap();
        // Should have folding ranges for root and child elements
        assert!(ranges.len() >= 1);
    }

    #[test]
    fn test_byte_offset_to_position() {
        let content = "hello\nworld";
        assert_eq!(
            byte_offset_to_position(content, 0),
            Position {
                line: 0,
                character: 0
            }
        );
        assert_eq!(
            byte_offset_to_position(content, 6),
            Position {
                line: 1,
                character: 0
            }
        );
    }
}
