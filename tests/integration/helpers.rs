//! Integration test helpers
//!
//! This module provides utilities for integration testing the `xml` CLI tool.
//! It follows the constitution's testing standards (Principle 5) with helpers for:
//! - Command execution via assert_cmd
//! - Temporary file creation
//! - Fixture loading
//! - Common assertions

use assert_cmd::Command;
use std::path::{Path, PathBuf};
use tempfile::{NamedTempFile, TempDir};
use std::fs;
use std::io::Write;

/// Get the path to the test fixtures directory
pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

/// Load a fixture file as a string
///
/// # Arguments
///
/// * `name` - The name of the fixture file (e.g., "simple.xml")
///
/// # Panics
///
/// Panics if the fixture file cannot be read
pub fn load_fixture(name: &str) -> String {
    let path = fixtures_dir().join(name);
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read fixture {}: {}", name, e))
}

/// Create a temporary XML file with the given content
///
/// # Arguments
///
/// * `content` - The XML content to write to the file
///
/// # Returns
///
/// A `NamedTempFile` that will be automatically deleted when dropped
///
/// # Panics
///
/// Panics if the file cannot be created or written
pub fn create_temp_xml(content: &str) -> NamedTempFile {
    let mut file = NamedTempFile::new()
        .expect("Failed to create temporary file");

    file.write_all(content.as_bytes())
        .expect("Failed to write to temporary file");

    file.flush()
        .expect("Failed to flush temporary file");

    file
}

/// Create a temporary directory for test output
///
/// # Returns
///
/// A `TempDir` that will be automatically deleted when dropped
///
/// # Panics
///
/// Panics if the directory cannot be created
pub fn create_temp_dir() -> TempDir {
    TempDir::new()
        .expect("Failed to create temporary directory")
}

/// Create a new Command for the `xml` CLI binary
///
/// # Returns
///
/// An `assert_cmd::Command` configured to run the `xml` binary
pub fn xml_cmd() -> Command {
    Command::new(assert_cmd::cargo::cargo_bin!("xml"))
}

/// Assert that a string contains valid XML
///
/// This is a basic check that the string starts with `<` and contains `>`.
/// For more rigorous validation, use the actual XML parser.
///
/// # Arguments
///
/// * `s` - The string to check
///
/// # Panics
///
/// Panics if the string doesn't appear to be XML
pub fn assert_is_xml(s: &str) {
    let trimmed = s.trim();
    assert!(
        trimmed.starts_with('<') && trimmed.contains('>'),
        "Output does not appear to be XML: {}",
        s
    );
}

/// Assert that a file exists and is not empty
///
/// # Arguments
///
/// * `path` - The path to check
///
/// # Panics
///
/// Panics if the file doesn't exist or is empty
pub fn assert_file_exists_and_not_empty(path: &Path) {
    assert!(path.exists(), "File does not exist: {:?}", path);

    let metadata = fs::metadata(path)
        .unwrap_or_else(|e| panic!("Failed to read metadata for {:?}: {}", path, e));

    assert!(metadata.len() > 0, "File is empty: {:?}", path);
}

/// Normalize whitespace in a string for comparison
///
/// Useful for comparing XML output where formatting differences don't matter.
///
/// # Arguments
///
/// * `s` - The string to normalize
///
/// # Returns
///
/// The string with all whitespace sequences collapsed to single spaces
pub fn normalize_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixtures_dir_exists() {
        let dir = fixtures_dir();
        assert!(dir.exists(), "Fixtures directory should exist");
        assert!(dir.is_dir(), "Fixtures path should be a directory");
    }

    #[test]
    fn test_create_temp_xml() {
        let content = r#"<?xml version="1.0"?><root>test</root>"#;
        let temp = create_temp_xml(content);

        let read_content = fs::read_to_string(temp.path())
            .expect("Failed to read temp file");

        assert_eq!(read_content, content);
    }

    #[test]
    fn test_create_temp_dir() {
        let dir = create_temp_dir();
        assert!(dir.path().exists());
        assert!(dir.path().is_dir());
    }

    #[test]
    fn test_assert_is_xml_valid() {
        assert_is_xml("<?xml version=\"1.0\"?><root></root>");
        assert_is_xml("<root></root>");
        assert_is_xml("  <root></root>  ");
    }

    #[test]
    #[should_panic(expected = "Output does not appear to be XML")]
    fn test_assert_is_xml_invalid() {
        assert_is_xml("not xml");
    }

    #[test]
    fn test_normalize_whitespace() {
        assert_eq!(
            normalize_whitespace("  hello   world  "),
            "hello world"
        );
        assert_eq!(
            normalize_whitespace("<root>\n  <child />\n</root>"),
            "<root> <child /> </root>"
        );
    }
}
