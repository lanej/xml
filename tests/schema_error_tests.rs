//! Error handling tests for XSD schema support
//!
//! Tests edge cases, error conditions, and robustness of schema parsing and validation.
//!
//! Per plan.md Phase 4, should include:
//! - Malformed XSD files
//! - Missing required XSD elements
//! - Circular schema imports
//! - Invalid xsi:schemaLocation
//! - Namespace mismatches
//! - Unsupported XSD features
//! - Large XSD files
//! - Concurrent access
//! - Missing documentation (should not error)

use std::fs;
use std::io::Write;
use std::sync::Arc;
use std::thread;
use tempfile::{NamedTempFile, TempDir};
use xml::schema::{parse_xsd, validate_against_schema, SchemaRegistry};

#[test]
fn test_malformed_xsd_invalid_xml() {
    // XSD file with malformed XML (unclosed tag)
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"
</xs:schema>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    let result = parse_xsd(schema_file.path());
    assert!(result.is_err(), "Should fail to parse malformed XSD");
    assert!(result.unwrap_err().to_string().contains("error"));
}

#[test]
fn test_missing_schema_root() {
    // XSD file without xs:schema root element
    let xsd = r#"<?xml version="1.0"?>
<xs:element xmlns:xs="http://www.w3.org/2001/XMLSchema" name="root" type="xs:string"/>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    let result = parse_xsd(schema_file.path());
    // Parser should handle this gracefully - either parse what it can or error
    // Either outcome is acceptable as long as it doesn't panic
    let _ = result;
}

#[test]
fn test_schema_file_not_found() {
    use std::path::PathBuf;
    let nonexistent = PathBuf::from("/nonexistent/path/schema.xsd");

    let result = parse_xsd(&nonexistent);
    assert!(result.is_err(), "Should fail for non-existent file");
    let error_msg = result.unwrap_err().to_string();
    assert!(
        error_msg.contains("not found") || error_msg.contains("No such file"),
        "Error should mention file not found: {}",
        error_msg
    );
}

#[test]
fn test_empty_schema_file() {
    let xsd = "";

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    let result = parse_xsd(schema_file.path());
    assert!(result.is_err(), "Should fail for empty XSD file");
}

#[test]
fn test_schema_with_no_documentation() {
    // Valid schema with no xs:annotation or xs:documentation
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    let result = parse_xsd(schema_file.path());
    assert!(result.is_ok(), "Should parse schema without documentation");

    let schema = result.unwrap();
    let root_elem = schema.get_element("root");
    assert!(root_elem.is_some());
    // Documentation should be None, not an error
    assert!(root_elem.unwrap().documentation.is_none());
}

#[test]
fn test_namespace_mismatch_validation() {
    // Schema with targetNamespace
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
           targetNamespace="http://example.com/books">
  <xs:element name="book" type="xs:string"/>
</xs:schema>"#;

    // XML without namespace
    let xml = r#"<?xml version="1.0"?>
<book>Test</book>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    let schema = parse_xsd(schema_file.path()).unwrap();
    let result = validate_against_schema(xml, &schema);

    // Validation should complete without panic
    // Namespace handling is Phase 1 limitation - may pass or fail
    assert!(result.is_ok(), "Validation should not panic on namespace mismatch");
}

#[test]
fn test_large_schema_file() {
    // Create a large XSD with many elements (stress test)
    let mut xsd = String::from(
        r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="catalog" type="CatalogType"/>
  <xs:complexType name="CatalogType">
    <xs:sequence>
"#,
    );

    // Add 1000 element definitions
    for i in 0..1000 {
        xsd.push_str(&format!(
            "      <xs:element name=\"item{}\" type=\"xs:string\" minOccurs=\"0\"/>\n",
            i
        ));
    }

    xsd.push_str(
        r#"    </xs:sequence>
  </xs:complexType>
</xs:schema>"#,
    );

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    // Should parse without crash or excessive memory usage
    let result = parse_xsd(schema_file.path());
    assert!(result.is_ok(), "Should handle large schema files");

    let schema = result.unwrap();
    assert!(schema.complex_types.len() > 0);
}

#[test]
fn test_concurrent_schema_registry_access() {
    // Test thread safety of SchemaRegistry
    let temp_dir = TempDir::new().unwrap();

    // Create multiple schema files
    let mut schema_files = Vec::new();
    for i in 0..5 {
        let xsd = format!(
            r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="element{}" type="xs:string"/>
</xs:schema>"#,
            i
        );

        let schema_path = temp_dir.path().join(format!("schema{}.xsd", i));
        fs::write(&schema_path, xsd).unwrap();
        schema_files.push(schema_path);
    }

    let registry = Arc::new(SchemaRegistry::new());

    // Spawn multiple threads to parse schemas concurrently
    let mut handles = vec![];
    for (i, path) in schema_files.iter().enumerate() {
        let registry_clone = Arc::clone(&registry);
        let path_clone = path.clone();

        let handle = thread::spawn(move || {
            for _ in 0..10 {
                let result = registry_clone.parse_and_cache(&path_clone);
                assert!(
                    result.is_ok(),
                    "Thread {} should successfully parse schema",
                    i
                );
            }
        });
        handles.push(handle);
    }

    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }

    // All schemas should be cached
    for path in &schema_files {
        assert!(registry.get_cached(path).is_some());
    }
}

#[test]
fn test_schema_cache_invalidation() {
    let temp_dir = TempDir::new().unwrap();

    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

    let schema_path = temp_dir.path().join("test.xsd");
    fs::write(&schema_path, xsd).unwrap();

    let registry = SchemaRegistry::new();

    // Parse and cache
    let result1 = registry.parse_and_cache(&schema_path);
    assert!(result1.is_ok());
    assert!(registry.get_cached(&schema_path).is_some());

    // Invalidate
    registry.invalidate(&schema_path);
    assert!(registry.get_cached(&schema_path).is_none());

    // Parse again - should work
    let result2 = registry.parse_and_cache(&schema_path);
    assert!(result2.is_ok());
}

#[test]
fn test_unsupported_xsd_features_graceful() {
    // XSD 1.1 features or complex features we don't support yet
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
  <!-- This is a simple schema, but we test graceful handling -->
  <xs:group name="testGroup">
    <xs:sequence>
      <xs:element name="item" type="xs:string"/>
    </xs:sequence>
  </xs:group>
</xs:schema>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    // Should parse and ignore unsupported features
    let result = parse_xsd(schema_file.path());
    assert!(result.is_ok(), "Should handle schemas with unsupported features gracefully");
}

#[test]
fn test_validation_with_malformed_xml() {
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

    let xml = r#"<?xml version="1.0"?>
<root>
  <unclosed>
</root>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    let schema = parse_xsd(schema_file.path()).unwrap();
    let result = validate_against_schema(xml, &schema);

    assert!(result.is_err(), "Should fail to validate malformed XML");
}

#[test]
fn test_multiple_complex_types() {
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="library" type="LibraryType"/>

  <xs:complexType name="LibraryType">
    <xs:sequence>
      <xs:element name="book" type="BookType" maxOccurs="unbounded"/>
    </xs:sequence>
  </xs:complexType>

  <xs:complexType name="BookType">
    <xs:sequence>
      <xs:element name="title" type="xs:string"/>
      <xs:element name="author" type="AuthorType"/>
    </xs:sequence>
  </xs:complexType>

  <xs:complexType name="AuthorType">
    <xs:sequence>
      <xs:element name="name" type="xs:string"/>
      <xs:element name="born" type="xs:integer"/>
    </xs:sequence>
  </xs:complexType>
</xs:schema>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    let result = parse_xsd(schema_file.path());
    assert!(result.is_ok(), "Should parse schema with multiple complex types");

    let schema = result.unwrap();
    assert_eq!(schema.complex_types.len(), 3);
    assert!(schema.get_complex_type("LibraryType").is_some());
    assert!(schema.get_complex_type("BookType").is_some());
    assert!(schema.get_complex_type("AuthorType").is_some());
}

#[test]
fn test_schema_with_imports() {
    // Schema with xs:import (Phase 1 limitation - may not fully support)
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:import namespace="http://example.com/other" schemaLocation="other.xsd"/>
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    // Should not crash when encountering imports
    let result = parse_xsd(schema_file.path());
    // Either parses successfully or errors gracefully
    match result {
        Ok(_) => {} // Success
        Err(e) => {
            // Should be a graceful error, not a panic
            assert!(!e.to_string().is_empty());
        }
    }
}

#[test]
fn test_validation_error_details() {
    // Verify that validation errors include proper details
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:sequence>
      <xs:element name="title" type="xs:string"/>
    </xs:sequence>
    <xs:attribute name="isbn" type="xs:string" use="required"/>
  </xs:complexType>
</xs:schema>"#;

    let xml = r#"<?xml version="1.0"?>
<book>
  <title>Test</title>
  <extra>Not allowed</extra>
</book>"#;

    let mut schema_file = NamedTempFile::new().unwrap();
    schema_file.write_all(xsd.as_bytes()).unwrap();
    schema_file.flush().unwrap();

    let schema = parse_xsd(schema_file.path()).unwrap();
    let result = validate_against_schema(xml, &schema).unwrap();

    assert_eq!(result.valid, false);
    assert!(!result.errors.is_empty());

    // Check error has required fields
    let first_error = &result.errors[0];
    assert!(first_error.line > 0);
    // column is u32, always >= 0, so just verify it exists
    let _ = first_error.column;
    assert!(!first_error.element.is_empty());
    assert!(!first_error.message.is_empty());
    assert!(!first_error.constraint.is_empty());
}
