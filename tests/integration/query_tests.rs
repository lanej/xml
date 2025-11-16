//! Integration tests for the `xml query` command
//!
//! Tests follow Constitution Principle 5: minimum 3 integration tests per command
//! covering happy path, error conditions, and edge cases.

use super::helpers::*;
use predicates::prelude::*;

#[test]
fn test_query_simple_xpath() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("//title")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("The Great Gatsby"))
        .stdout(predicate::str::contains("To Kill a Mockingbird"));
}

#[test]
fn test_query_from_file() {
    let fixture_path = fixtures_dir().join("books.xml");

    xml_cmd()
        .arg("query")
        .arg("//book[@id='1']//title")
        .arg(fixture_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("The Great Gatsby"));
}

#[test]
fn test_query_with_predicate() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("//book[@category='fiction']//title")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("The Great Gatsby"))
        .stdout(predicate::str::contains("To Kill a Mockingbird"))
        .stdout(predicate::str::contains("Rust").not());
}

#[test]
fn test_query_count_function() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("count(//book)")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("4"));
}

#[test]
fn test_query_string_function() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("string(//book[@id='1']//title)")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("The Great Gatsby"));
}

#[test]
fn test_query_boolean_function() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("boolean(//book[@id='999'])")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("false"));
}

#[test]
fn test_query_json_output() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("--format")
        .arg("json")
        .arg("//book[@id='1']//title")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("\"type\": \"nodeset\""))
        .stdout(predicate::str::contains("\"count\": 1"))
        .stdout(predicate::str::contains("The Great Gatsby"));
}

#[test]
fn test_query_xml_output() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("--format")
        .arg("xml")
        .arg("count(//book)")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("<?xml version"))
        .stdout(predicate::str::contains(
            "<result type=\"number\">4</result>",
        ));
}

#[test]
fn test_query_csv_output() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("--format")
        .arg("csv")
        .arg("//title")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("index,value"))
        .stdout(predicate::str::contains("0,"))
        .stdout(predicate::str::contains("1,"));
}

#[test]
fn test_query_empty_nodeset() {
    let xml = load_fixture("simple.xml");

    xml_cmd()
        .arg("query")
        .arg("//nonexistent")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("(empty nodeset)"));
}

#[test]
fn test_query_invalid_xpath() {
    let xml = load_fixture("simple.xml");

    xml_cmd()
        .arg("query")
        .arg("///invalid[[[")
        .write_stdin(xml)
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error"));
}

#[test]
fn test_query_on_invalid_xml() {
    let xml = "<root><child>unclosed";

    xml_cmd()
        .arg("query")
        .arg("//child")
        .write_stdin(xml)
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error"));
}

#[test]
fn test_query_complex_xpath() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("//book[price > 15]//title")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("Brief History"))
        .stdout(predicate::str::contains("Rust"));
}

#[test]
fn test_query_with_namespaces() {
    let xml = load_fixture("with-namespaces.xml");

    xml_cmd()
        .arg("query")
        .arg("//*[local-name()='element']")
        .write_stdin(xml)
        .assert()
        .success();
}

#[test]
fn test_query_attribute_selector() {
    let xml = load_fixture("books.xml");

    xml_cmd()
        .arg("query")
        .arg("//book/@id")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("id="));
}

#[test]
fn test_query_text_nodes() {
    let xml = r#"<root><item>text1</item><item>text2</item></root>"#;

    xml_cmd()
        .arg("query")
        .arg("//item/text()")
        .write_stdin(xml)
        .assert()
        .success()
        .stdout(predicate::str::contains("text1"))
        .stdout(predicate::str::contains("text2"));
}

#[test]
fn test_query_nonexistent_file() {
    xml_cmd()
        .arg("query")
        .arg("//item")
        .arg("/nonexistent/file.xml")
        .assert()
        .failure();
}
