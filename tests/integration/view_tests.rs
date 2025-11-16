//! Integration tests for the `xml view` command
//!
//! Tests follow Constitution Principle 5: minimum 3 integration tests per command
//! covering happy path, error conditions, and edge cases.

use super::helpers::*;
use predicates::prelude::*;

#[test]
fn test_view_simple_xml_from_stdin() {
    let xml = load_fixture("simple.xml");

    xml_cmd()
        .arg("view")
        .write_stdin(xml.clone())
        .assert()
        .success()
        .stdout(predicate::str::contains("<root>"))
        .stdout(predicate::str::contains("<child>Hello World</child>"));
}

#[test]
fn test_view_simple_xml_from_file() {
    let fixture_path = fixtures_dir().join("simple.xml");

    xml_cmd()
        .arg("view")
        .arg(fixture_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("<root>"))
        .stdout(predicate::str::contains("Hello World"));
}

#[test]
fn test_view_with_pretty_print() {
    let xml = load_fixture("complex.xml");

    xml_cmd()
        .arg("view")
        .arg("--pretty")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<bookstore>"))
        .stdout(predicate::str::contains("  <book"));
}

#[test]
fn test_view_with_line_numbers() {
    let xml = load_fixture("simple.xml");

    xml_cmd()
        .arg("view")
        .arg("--pretty")
        .arg("--line-numbers")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("1 |"))
        .stdout(predicate::str::contains("2 |"));
}

#[test]
fn test_view_complex_xml() {
    let xml = load_fixture("complex.xml");

    xml_cmd()
        .arg("view")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<bookstore>"))
        .stdout(predicate::str::contains("Harry Potter"))
        .stdout(predicate::str::contains("Learning XML"));
}

#[test]
fn test_view_nested_xml() {
    let xml = load_fixture("nested.xml");

    xml_cmd()
        .arg("view")
        .arg("--pretty")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<level1>"))
        .stdout(predicate::str::contains("<level5>"));
}

#[test]
fn test_view_with_comments() {
    let xml = load_fixture("with-comments.xml");

    xml_cmd()
        .arg("view")
        .arg("--pretty")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<!-- This is a comment -->"));
}

#[test]
fn test_view_with_cdata() {
    let xml = load_fixture("with-cdata.xml");

    xml_cmd()
        .arg("view")
        .arg("--pretty")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<![CDATA["));
}

#[test]
fn test_view_empty_xml() {
    let xml = load_fixture("empty.xml");

    xml_cmd()
        .arg("view")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<root/>"));
}

#[test]
fn test_view_nonexistent_file() {
    xml_cmd()
        .arg("view")
        .arg("/nonexistent/file.xml")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error"));
}

#[test]
fn test_view_invalid_xml() {
    let xml = "<root><child>text</wrong></root>";

    xml_cmd()
        .arg("view")
        .arg("--pretty")
        .write_stdin(xml)
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error"));
}

#[test]
fn test_view_color_never() {
    let xml = load_fixture("simple.xml");

    xml_cmd()
        .arg("view")
        .arg("--color=never")
        .write_stdin(xml)
        .assert()
        .success();
}
