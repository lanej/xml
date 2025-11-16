//! Code completion handler.
//!
//! Provides basic completions for XML elements and attributes.

use roxmltree::Document as RoxmlDocument;
use std::collections::HashSet;
use tower_lsp::lsp_types::*;

use crate::lsp::document::Document;

/// Get completions at a specific position.
pub fn get_completions(document: &Document, position: Position) -> Option<Vec<CompletionItem>> {
    // Parse document with roxmltree (ignore errors for partial documents)
    let content = &document.content;
    
    // Analyze context around cursor
    let context = analyze_completion_context(content, position)?;

    match context {
        CompletionContext::ClosingTag(tag) => Some(get_closing_tag_completion(&tag)),
        CompletionContext::ElementName => Some(get_element_completions(content)),
        CompletionContext::AttributeName(element) => Some(get_attribute_completions(content, &element)),
        CompletionContext::None => None,
    }
}

#[derive(Debug)]
enum CompletionContext {
    ClosingTag(String),      // </ -> suggest closing tag
    ElementName,             // < -> suggest element names
    AttributeName(String),   // <element  -> suggest attributes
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

    elements.into_iter().map(|name| CompletionItem {
        label: name.clone(),
        kind: Some(CompletionItemKind::CLASS),
        detail: Some("XML element".to_string()),
        insert_text: Some(format!("{}>\n  $1\n</{}>", name, name)),
        insert_text_format: Some(InsertTextFormat::SNIPPET),
        ..Default::default()
    }).collect()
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

    attributes.into_iter().map(|name| CompletionItem {
        label: name.clone(),
        kind: Some(CompletionItemKind::PROPERTY),
        detail: Some("Attribute".to_string()),
        insert_text: Some(format!("{}=\"$1\"", name)),
        insert_text_format: Some(InsertTextFormat::SNIPPET),
        ..Default::default()
    }).collect()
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
