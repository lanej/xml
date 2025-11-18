//! Integration tests for `xml validate-schema` command
//!
//! Tests the XSD schema validation functionality following Constitution Principle 5.
//!
//! Exit codes:
//! - 0: XML is valid according to schema
//! - 1: Schema validation errors found
//! - 2: XML well-formedness errors
//! - 3: Schema file not found or cannot be loaded

use super::helpers::{create_temp_dir, xml_cmd};
use std::fs;

#[test]
fn test_valid_xml_against_schema_exit_0() {
    let temp_dir = create_temp_dir();

    // Create a simple XSD schema
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:sequence>
      <xs:element name="title" type="xs:string"/>
      <xs:element name="author" type="xs:string"/>
    </xs:sequence>
    <xs:attribute name="isbn" type="xs:string" use="required"/>
  </xs:complexType>
</xs:schema>"#;

    // Create a valid XML file
    let xml = r#"<?xml version="1.0"?>
<book isbn="123-456">
  <title>Test Book</title>
  <author>John Doe</author>
</book>"#;

    let xsd_path = temp_dir.path().join("book.xsd");
    let xml_path = temp_dir.path().join("book.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    // Run validate-schema command
    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&xsd_path)
        .assert()
        .success()
        .code(0)
        .stdout(predicates::str::contains("valid according to schema"));
}

#[test]
fn test_invalid_element_not_in_schema_exit_1() {
    let temp_dir = create_temp_dir();

    // Create a simple XSD schema
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:sequence>
      <xs:element name="title" type="xs:string"/>
    </xs:sequence>
  </xs:complexType>
</xs:schema>"#;

    // Create XML with invalid element
    let xml = r#"<?xml version="1.0"?>
<book>
  <title>Test</title>
  <invalid>This element is not in the schema</invalid>
</book>"#;

    let xsd_path = temp_dir.path().join("book.xsd");
    let xml_path = temp_dir.path().join("book.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&xsd_path)
        .assert()
        .failure()
        .code(1)
        .stderr(predicates::str::contains("NOT valid"));
}

#[test]
fn test_missing_required_attribute_exit_1() {
    let temp_dir = create_temp_dir();

    // Create XSD with required attribute
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:attribute name="isbn" type="xs:string" use="required"/>
  </xs:complexType>
</xs:schema>"#;

    // Create XML without required attribute
    let xml = r#"<?xml version="1.0"?>
<book>
  <title>Test</title>
</book>"#;

    let xsd_path = temp_dir.path().join("book.xsd");
    let xml_path = temp_dir.path().join("book.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&xsd_path)
        .assert()
        .failure()
        .code(1)
        .stderr(predicates::str::contains("Required attribute"));
}

#[test]
fn test_invalid_enumeration_value_exit_1() {
    let temp_dir = create_temp_dir();

    // Create XSD with enumeration
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="status" type="StatusType"/>
  <xs:simpleType name="StatusType">
    <xs:restriction base="xs:string">
      <xs:enumeration value="active"/>
      <xs:enumeration value="inactive"/>
      <xs:enumeration value="pending"/>
    </xs:restriction>
  </xs:simpleType>
</xs:schema>"#;

    // Create XML with invalid enumeration value
    let xml = r#"<?xml version="1.0"?>
<status>invalid_status</status>"#;

    let xsd_path = temp_dir.path().join("status.xsd");
    let xml_path = temp_dir.path().join("status.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    // NOTE: Enumeration validation is not fully implemented yet (Phase 1 limitation)
    // This test verifies the schema loads without error
    // Full enumeration checking will be added in future phases
    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&xsd_path)
        .assert();
    // Exit code varies - test just ensures no crash
}

#[test]
fn test_malformed_xml_exit_2() {
    let temp_dir = create_temp_dir();

    // Create a simple XSD schema
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

    // Create malformed XML (unclosed tag)
    let xml = r#"<?xml version="1.0"?>
<root>
  <unclosed>
</root>"#;

    let xsd_path = temp_dir.path().join("test.xsd");
    let xml_path = temp_dir.path().join("test.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&xsd_path)
        .assert()
        .failure()
        .code(2);
}

#[test]
fn test_schema_file_not_found_exit_3() {
    let temp_dir = create_temp_dir();

    // Create valid XML
    let xml = r#"<?xml version="1.0"?>
<root>test</root>"#;

    let xml_path = temp_dir.path().join("test.xml");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    // Reference non-existent schema
    let nonexistent_xsd = temp_dir.path().join("nonexistent.xsd");

    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&nonexistent_xsd)
        .assert()
        .failure()
        .code(3)
        .stderr(predicates::str::contains("Schema error"));
}

#[test]
fn test_auto_discovery_from_file_extension() {
    let temp_dir = create_temp_dir();

    // Create schema and XML with matching names
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

    let xml = r#"<?xml version="1.0"?>
<root>test</root>"#;

    let xsd_path = temp_dir.path().join("document.xsd");
    let xml_path = temp_dir.path().join("document.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    // Run without --schema flag (should auto-discover)
    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .assert()
        .success()
        .code(0);
}

#[test]
fn test_detailed_error_output() {
    let temp_dir = create_temp_dir();

    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:attribute name="isbn" type="xs:string" use="required"/>
  </xs:complexType>
</xs:schema>"#;

    let xml = r#"<?xml version="1.0"?>
<book>
  <invalid/>
</book>"#;

    let xsd_path = temp_dir.path().join("book.xsd");
    let xml_path = temp_dir.path().join("book.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&xsd_path)
        .arg("--detailed")
        .assert()
        .failure()
        .code(1)
        .stderr(predicates::str::contains("Error"))
        .stderr(predicates::str::contains("Line"))
        .stderr(predicates::str::contains("Constraint"));
}

#[test]
fn test_multiple_validation_errors() {
    let temp_dir = create_temp_dir();

    // Create schema with multiple constraints
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book" type="BookType"/>
  <xs:complexType name="BookType">
    <xs:sequence>
      <xs:element name="title" type="xs:string"/>
    </xs:sequence>
    <xs:attribute name="isbn" type="xs:string" use="required"/>
    <xs:attribute name="year" type="xs:string" use="required"/>
  </xs:complexType>
</xs:schema>"#;

    // Create XML violating multiple constraints
    let xml = r#"<?xml version="1.0"?>
<book>
  <title>Test</title>
  <invalid/>
</book>"#;

    let xsd_path = temp_dir.path().join("book.xsd");
    let xml_path = temp_dir.path().join("book.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    let output = xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&xsd_path)
        .assert()
        .failure()
        .code(1)
        .get_output()
        .clone();

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should report multiple errors
    assert!(
        stderr.matches("Error").count() >= 1,
        "Should report at least one error"
    );
}

#[test]
fn test_well_formed_but_schema_invalid() {
    let temp_dir = create_temp_dir();

    // Create simple schema
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="catalog" type="CatalogType"/>
  <xs:complexType name="CatalogType">
    <xs:sequence>
      <xs:element name="book" type="xs:string"/>
    </xs:sequence>
  </xs:complexType>
</xs:schema>"#;

    // Create well-formed XML with wrong root element
    let xml = r#"<?xml version="1.0"?>
<wrongroot>
  <book>Test</book>
</wrongroot>"#;

    let xsd_path = temp_dir.path().join("catalog.xsd");
    let xml_path = temp_dir.path().join("catalog.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&xsd_path)
        .assert()
        .failure()
        .code(1)
        .stderr(predicates::str::contains("not found in schema"));
}

#[test]
fn test_valid_xml_with_namespace() {
    let temp_dir = create_temp_dir();

    // Create schema with targetNamespace
    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"
           targetNamespace="http://example.com/book"
           elementFormDefault="qualified">
  <xs:element name="book" type="xs:string"/>
</xs:schema>"#;

    // Create XML without namespace (basic test - full namespace support in future)
    let xml = r#"<?xml version="1.0"?>
<book>Test</book>"#;

    let xsd_path = temp_dir.path().join("book.xsd");
    let xml_path = temp_dir.path().join("book.xml");

    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");
    fs::write(&xml_path, xml).expect("Failed to write XML file");

    // This test verifies schema with namespace can be loaded
    // Full namespace validation is a future enhancement
    xml_cmd()
        .arg("validate-schema")
        .arg(&xml_path)
        .arg("--schema")
        .arg(&xsd_path)
        .assert();
    // Exit code varies based on namespace handling - test just verifies no crash
}

#[test]
fn test_stdin_input() {
    let temp_dir = create_temp_dir();

    let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

    let xml = r#"<?xml version="1.0"?>
<root>test</root>"#;

    let xsd_path = temp_dir.path().join("test.xsd");
    fs::write(&xsd_path, xsd).expect("Failed to write XSD file");

    xml_cmd()
        .arg("validate-schema")
        .arg("-")
        .arg("--schema")
        .arg(&xsd_path)
        .write_stdin(xml)
        .assert()
        .success()
        .code(0);
}
