//! Diagnostic and validation handlers.
//!
//! Provides well-formedness validation using quick-xml and publishes diagnostics to the client.

use quick_xml::Reader;
use tower_lsp::lsp_types::*;
use tower_lsp::Client;

use crate::lsp::document::Document;

/// Validate XML well-formedness and return diagnostics.
///
/// Uses quick-xml to parse the document and convert errors to LSP Diagnostic messages.
pub fn validate_xml(document: &Document) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut reader = Reader::from_str(&document.content);
    reader.config_mut().trim_text(true);

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(quick_xml::events::Event::Eof) => break,
            Ok(_) => {}
            Err(e) => {
                // Convert quick-xml error to LSP diagnostic
                let diagnostic = convert_error_to_diagnostic(&e, &document.content);
                diagnostics.push(diagnostic);
                break; // Stop on first error
            }
        }
        buf.clear();
    }

    diagnostics
}

/// Convert quick-xml error to LSP Diagnostic.
fn convert_error_to_diagnostic(error: &quick_xml::Error, _content: &str) -> Diagnostic {
    // Extract error message
    let message = format!("XML parsing error: {}", error);

    // For now, use a simple position - in a full implementation we'd parse the error
    // message to extract line/column information
    let position = Position {
        line: 0,
        character: 0,
    };

    Diagnostic {
        range: Range {
            start: position,
            end: Position {
                line: position.line,
                character: position.character + 10, // Approximate range
            },
        },
        severity: Some(DiagnosticSeverity::ERROR),
        code: None,
        code_description: None,
        source: Some("xml-lsp".to_string()),
        message,
        related_information: None,
        tags: None,
        data: None,
    }
}

// Helper function removed - will be implemented later when we add proper error position tracking

/// Publish diagnostics to the client.
pub async fn publish_diagnostics(client: &Client, uri: Url, diagnostics: Vec<Diagnostic>) {
    client.publish_diagnostics(uri, diagnostics, None).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_xml() {
        let doc = Document {
            uri: "file:///test.xml".parse().unwrap(),
            content: "<root><child>text</child></root>".to_string(),
            version: 1,
        };

        let diagnostics = validate_xml(&doc);
        assert_eq!(diagnostics.len(), 0, "Valid XML should have no diagnostics");
    }

    #[test]
    fn test_unclosed_tag() {
        let doc = Document {
            uri: "file:///test.xml".parse().unwrap(),
            content: "<root><child>text</root>".to_string(),
            version: 1,
        };

        let diagnostics = validate_xml(&doc);
        assert!(
            diagnostics.len() > 0,
            "Unclosed tag should produce diagnostic"
        );
        assert_eq!(diagnostics[0].severity, Some(DiagnosticSeverity::ERROR));
    }

    #[test]
    fn test_invalid_syntax() {
        let doc = Document {
            uri: "file:///test.xml".parse().unwrap(),
            content: "<root><child".to_string(),
            version: 1,
        };

        let diagnostics = validate_xml(&doc);
        assert!(
            diagnostics.len() > 0,
            "Invalid syntax should produce diagnostic"
        );
    }
}
