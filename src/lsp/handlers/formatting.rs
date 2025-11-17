//! Document formatting handler.
//!
//! Provides XML pretty-printing using the same logic as the CLI format command.

use quick_xml::events::Event;
use quick_xml::{Reader, Writer};
use std::io::Cursor;
use tower_lsp::lsp_types::*;

use crate::lsp::config::LspConfig;
use crate::lsp::document::Document;

/// Format an XML document and return text edits.
///
/// Uses quick-xml to reformat the document with configurable indentation.
pub fn format_document(document: &Document, config: &LspConfig) -> Option<Vec<TextEdit>> {
    // Format the XML content
    let formatted = match format_xml_string(&document.content, config.format.indent_size, true) {
        Ok(s) => s,
        Err(e) => {
            log::warn!("Failed to format document {}: {}", document.uri, e);
            return None;
        }
    };

    // Create a single TextEdit that replaces the entire document
    let start = Position {
        line: 0,
        character: 0,
    };

    // Calculate end position
    let line_count = document.content.lines().count() as u32;
    let last_line_len = document
        .content
        .lines()
        .last()
        .map(|l| l.len() as u32)
        .unwrap_or(0);
    let end = Position {
        line: line_count.saturating_sub(1),
        character: last_line_len,
    };

    Some(vec![TextEdit {
        range: Range { start, end },
        new_text: formatted,
    }])
}

/// Format XML string with pretty-printing.
///
/// This is a simplified version of the CLI format_xml function that works with strings.
fn format_xml_string(content: &str, indent: usize, trim: bool) -> Result<String, String> {
    let cursor = Cursor::new(content.as_bytes());
    let mut xml_reader = Reader::from_reader(cursor);
    xml_reader.config_mut().trim_text(trim);

    let mut writer = Writer::new_with_indent(Vec::new(), b' ', indent);
    let mut buf = Vec::new();

    loop {
        match xml_reader.read_event_into(&mut buf) {
            Ok(Event::Eof) => break,
            Ok(event) => {
                writer
                    .write_event(event)
                    .map_err(|e| format!("Write error: {}", e))?;
            }
            Err(e) => {
                return Err(format!(
                    "Parse error at position {}: {}",
                    xml_reader.buffer_position(),
                    e
                ));
            }
        }
        buf.clear();
    }

    let result = writer.into_inner();
    Ok(String::from_utf8_lossy(&result).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_xml_string_simple() {
        let xml = r#"<?xml version="1.0"?><root><child>text</child></root>"#;
        let result = format_xml_string(xml, 2, true).unwrap();

        assert!(result.contains("<root>"));
        assert!(result.contains("  <child>"));
    }

    #[test]
    fn test_format_document() {
        let doc = Document {
            uri: "file:///test.xml".parse().unwrap(),
            content: "<root><child>text</child></root>".to_string(),
            version: 1,
        };

        let config = LspConfig::default();
        let edits = format_document(&doc, &config).unwrap();

        assert_eq!(edits.len(), 1);
        assert!(edits[0].new_text.contains("  <child>"));
    }

    #[test]
    fn test_format_document_malformed() {
        let doc = Document {
            uri: "file:///test.xml".parse().unwrap(),
            content: "<root><child".to_string(),
            version: 1,
        };

        let config = LspConfig::default();
        let result = format_document(&doc, &config);

        // Should return None for malformed XML
        assert!(result.is_none());
    }
}
