//! Integration tests for the `xml` CLI tool
//!
//! This module provides integration testing infrastructure following Constitution Principle 5:
//! Test-Driven Development & Integration Testing.
//!
//! ## Test Organization
//!
//! Integration tests are organized by command:
//! - `view_tests.rs` - Tests for `xml view` command
//! - `query_tests.rs` - Tests for `xml query` command
//! - `format_tests.rs` - Tests for `xml format` command
//! - `validate_tests.rs` - Tests for `xml validate` command
//!
//! Each command has minimum 3 integration tests covering:
//! 1. Happy path scenarios
//! 2. Error conditions
//! 3. Edge cases
//!
//! ## Test Standards
//!
//! Per the constitution:
//! - Verify actual output, not just exit codes
//! - Test actual file modifications where applicable
//! - Use `assert_cmd` for command execution
//! - Use fixtures from `tests/fixtures/` for consistent test data
//! - Follow test-first development for bug fixes
//!
//! ## Usage
//!
//! ```rust
//! use crate::helpers::{xml_cmd, load_fixture};
//!
//! #[test]
//! fn test_view_simple_xml() {
//!     let xml = load_fixture("simple.xml");
//!
//!     xml_cmd()
//!         .arg("view")
//!         .write_stdin(xml)
//!         .assert()
//!         .success();
//! }
//! ```

pub mod helpers;

// Command test modules
mod format_tests;
mod query_tests;
mod validate_tests;
mod view_tests;

#[cfg(test)]
mod smoke_tests {
    use super::helpers::xml_cmd;

    /// Smoke test: Verify the binary can be found and executed
    #[test]
    fn test_binary_exists() {
        xml_cmd()
            .arg("--version")
            .assert()
            .success();
    }

    /// Smoke test: Verify help is available
    #[test]
    fn test_help_available() {
        xml_cmd()
            .arg("--help")
            .assert()
            .success();
    }
}
