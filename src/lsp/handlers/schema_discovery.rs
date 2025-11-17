//! Schema discovery utilities for LSP.
//!
//! Provides functions to discover and load XSD schemas for XML documents.

use roxmltree::Document as RoxmlDocument;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tower_lsp::lsp_types::Url;

use crate::schema::{Schema, SchemaRegistry};

/// Discover the schema file for a document.
///
/// Tries to find the schema using:
/// 1. xsi:schemaLocation attribute in the document root
/// 2. xsi:noNamespaceSchemaLocation attribute in the document root
/// 3. File name inference (.xml -> .xsd)
pub fn discover_schema_for_document(
    uri: &Url,
    content: &str,
    schema_registry: &Arc<SchemaRegistry>,
) -> Option<Arc<Schema>> {
    // Convert URI to file path
    let path = PathBuf::from(uri.path());
    let base_dir = path.parent()?;

    // Try xsi:schemaLocation and xsi:noNamespaceSchemaLocation
    if let Ok(doc) = RoxmlDocument::parse(content) {
        let root = doc.root_element();

        // Check xsi:noNamespaceSchemaLocation (simpler, for documents without namespaces)
        if let Some(schema_loc) = root.attribute((
            "http://www.w3.org/2001/XMLSchema-instance",
            "noNamespaceSchemaLocation",
        )) {
            let schema_path = base_dir.join(schema_loc);
            if schema_path.exists() {
                if let Ok(schema) = schema_registry.parse_and_cache(&schema_path) {
                    return Some(schema);
                }
            }
        }

        // Check xsi:schemaLocation (pairs of namespace URI + schema location)
        if let Some(schema_loc) = root.attribute((
            "http://www.w3.org/2001/XMLSchema-instance",
            "schemaLocation",
        )) {
            // schemaLocation contains space-separated pairs: namespace_uri schema_uri
            let parts: Vec<&str> = schema_loc.split_whitespace().collect();
            // Take the second element (the schema URI) if available
            if parts.len() >= 2 {
                let schema_uri = parts[1];
                let schema_path = base_dir.join(schema_uri);
                if schema_path.exists() {
                    if let Ok(schema) = schema_registry.parse_and_cache(&schema_path) {
                        return Some(schema);
                    }
                }
            }
        }
    }

    // Fallback: Try to infer schema file from XML file (.xml -> .xsd)
    let mut schema_path = path.clone();
    schema_path.set_extension("xsd");

    if schema_path.exists() {
        if let Ok(schema) = schema_registry.parse_and_cache(&schema_path) {
            return Some(schema);
        }
    }

    None
}

/// Discover schema from a file path (used for CLI operations).
pub fn discover_schema_from_path(
    xml_path: &Path,
    schema_registry: &Arc<SchemaRegistry>,
) -> Option<Arc<Schema>> {
    // Try to read the XML file
    if let Ok(content) = std::fs::read_to_string(xml_path) {
        // Create a file:// URL for the document
        let url = Url::from_file_path(xml_path).ok()?;
        discover_schema_for_document(&url, &content, schema_registry)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discover_schema_by_file_extension() {
        // Create temporary schema registry
        let registry = Arc::new(SchemaRegistry::new());

        // Test with examples/books.xml (should find examples/books.xsd)
        let xml_path = std::fs::canonicalize("examples/books.xml");
        if let Ok(absolute_path) = xml_path {
            if absolute_path.exists() {
                let url = Url::from_file_path(&absolute_path).unwrap();
                let content = std::fs::read_to_string(&absolute_path).unwrap();

                let schema = discover_schema_for_document(&url, &content, &registry);
                assert!(schema.is_some(), "Should discover schema for books.xml");
            }
        }
    }

    #[test]
    fn test_discover_schema_with_xsi_no_namespace() {
        let registry = Arc::new(SchemaRegistry::new());

        // Create XML with xsi:noNamespaceSchemaLocation
        let xml = r#"<?xml version="1.0"?>
<root xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
      xsi:noNamespaceSchemaLocation="simple.xsd">
  <child>test</child>
</root>"#;

        let url = Url::parse("file:///home/vagrant/src/xml/examples/test.xml").unwrap();
        let schema = discover_schema_for_document(&url, xml, &registry);

        // Schema should be discovered if simple.xsd exists in examples/
        if PathBuf::from("examples/simple.xsd").exists() {
            assert!(
                schema.is_some(),
                "Should discover schema via xsi:noNamespaceSchemaLocation"
            );
        }
    }
}
