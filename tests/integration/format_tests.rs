//! Integration tests for the `xml format` command
//!
//! Tests follow Constitution Principle 5: minimum 3 integration tests per command
//! covering happy path, error conditions, and edge cases.

use super::helpers::*;
use predicates::prelude::*;
use std::fs;

#[test]
fn test_format_simple_xml_to_stdout() {
    let xml = r#"<?xml version="1.0"?><root><child>text</child></root>"#;

    xml_cmd()
        .arg("format")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<root>\n  <child>"))
        .stdout(predicate::str::contains("text</child>"));
}

#[test]
fn test_format_with_custom_indent() {
    let xml = r#"<root><child>text</child></root>"#;

    xml_cmd()
        .arg("format")
        .arg("-w")
        .arg("4")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<root>\n    <child>"));
}

#[test]
fn test_format_already_formatted() {
    let xml = load_fixture("simple.xml");

    xml_cmd()
        .arg("format")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<root>"))
        .stdout(predicate::str::contains("<child>"));
}

#[test]
fn test_format_complex_xml() {
    let xml = load_fixture("complex.xml");

    xml_cmd()
        .arg("format")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<bookstore>"))
        .stdout(predicate::str::contains("  <book"));
}

#[test]
fn test_format_to_file() {
    let xml = r#"<root><child>text</child></root>"#;
    let temp_dir = create_temp_dir();
    let output_path = temp_dir.path().join("output.xml");

    xml_cmd()
        .arg("format")
        .arg("--output")
        .arg(&output_path)
        .write_stdin(xml)
        .assert()
        .success();

    assert_file_exists_and_not_empty(&output_path);

    let content = fs::read_to_string(&output_path).unwrap();
    assert!(content.contains("<root>"));
    assert!(content.contains("  <child>"));
}

#[test]
fn test_format_in_place() {
    let xml = r#"<root><child>text</child></root>"#;
    let temp = create_temp_xml(xml);

    xml_cmd()
        .arg("format")
        .arg("--in-place")
        .arg(temp.path())
        .assert()
        .success();

    let content = fs::read_to_string(temp.path()).unwrap();
    assert!(content.contains("<root>\n  <child>"));
}

#[test]
fn test_format_in_place_without_file_fails() {
    let xml = r#"<root><child>text</child></root>"#;

    xml_cmd()
        .arg("format")
        .arg("--in-place")
        .write_stdin(xml)
        .assert()
        .failure()
        .stderr(predicate::str::contains("Cannot use --in-place with stdin"));
}

#[test]
fn test_format_in_place_and_output_conflicts() {
    let temp = create_temp_xml("<root/>");
    let output_path = "/tmp/output.xml";

    xml_cmd()
        .arg("format")
        .arg("--in-place")
        .arg("--output")
        .arg(output_path)
        .arg(temp.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Cannot use both --in-place and --output",
        ));
}

#[test]
fn test_format_preserves_declaration() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?><root><child>text</child></root>"#;

    xml_cmd()
        .arg("format")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<?xml version=\"1.0\""));
}

#[test]
fn test_format_with_no_trim() {
    let xml = r#"<root>   <child>  text  </child>   </root>"#;

    xml_cmd()
        .arg("format")
        .arg("--no-trim")
        .write_stdin(xml)
        .assert()
        .success();
}

#[test]
fn test_format_nested_xml() {
    let xml = load_fixture("nested.xml");

    xml_cmd()
        .arg("format")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<level1>"))
        .stdout(predicate::str::contains("      <level4>"));
}

#[test]
fn test_format_invalid_xml() {
    let xml = "<root><child>text</wrong></root>";

    xml_cmd()
        .arg("format")
        .write_stdin(xml)
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error"));
}
