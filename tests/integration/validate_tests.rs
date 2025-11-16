//! Integration tests for the `xml validate` command
//!
//! Tests follow Constitution Principle 5: minimum 3 integration tests per command
//! covering happy path, error conditions, and edge cases.

use super::helpers::*;
use predicates::prelude::*;

#[test]
fn test_validate_well_formed_xml() {
    let xml = load_fixture("simple.xml");

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("well-formed XML"));
}

#[test]
fn test_validate_complex_well_formed() {
    let xml = load_fixture("complex.xml");

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("✓"));
}

#[test]
fn test_validate_empty_xml() {
    let xml = load_fixture("empty.xml");

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .success();
}

#[test]
fn test_validate_with_namespaces() {
    let xml = load_fixture("with-namespaces.xml");

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .success();
}

#[test]
fn test_validate_with_comments() {
    let xml = load_fixture("with-comments.xml");

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .success();
}

#[test]
fn test_validate_with_cdata() {
    let xml = load_fixture("with-cdata.xml");

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .success();
}

#[test]
fn test_validate_mismatched_tags() {
    let xml = load_fixture("invalid-mismatched.xml");

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .failure()
        .stdout(predicate::str::contains("✗"))
        .stdout(predicate::str::contains("validation error"));
}

#[test]
fn test_validate_unclosed_tag() {
    let xml = load_fixture("invalid-unclosed.xml");

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .failure()
        .stdout(predicate::str::contains("error"));
}

#[test]
fn test_validate_from_file() {
    let fixture_path = fixtures_dir().join("simple.xml");

    xml_cmd()
        .arg("validate")
        .arg(fixture_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("simple.xml"))
        .stdout(predicate::str::contains("well-formed"));
}

#[test]
fn test_validate_shows_error_location() {
    let xml = r#"<root><child>text</wrong></root>"#;

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .failure()
        .stdout(predicate::str::contains("Line"))
        .stdout(predicate::str::contains("Position"));
}

#[test]
fn test_validate_detailed_errors() {
    let xml = r#"<root><child>text</wrong></root>"#;

    xml_cmd()
        .arg("validate")
        .arg("--detailed")
        .write_stdin(xml)
        .assert()
        .failure()
        .stdout(predicate::str::contains("Details:"));
}

#[test]
fn test_validate_keep_going() {
    let xml = r#"<root><a></b><c></d></root>"#;

    xml_cmd()
        .arg("validate")
        .arg("--keep-going")
        .write_stdin(xml)
        .assert()
        .failure();
}

#[test]
fn test_validate_malformed_xml() {
    let xml = "<root><<invalid>>";

    xml_cmd()
        .arg("validate")
        .write_stdin(xml)
        .assert()
        .failure();
}

#[test]
fn test_validate_empty_input() {
    xml_cmd()
        .arg("validate")
        .write_stdin("")
        .assert()
        .success(); // Empty is technically well-formed
}

#[test]
fn test_validate_nonexistent_file() {
    xml_cmd()
        .arg("validate")
        .arg("/nonexistent/file.xml")
        .assert()
        .failure();
}
