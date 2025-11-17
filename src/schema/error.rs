//! Schema error types

use std::path::PathBuf;
use thiserror::Error;

/// Schema-specific error type
#[derive(Error, Debug)]
pub enum SchemaError {
    /// XSD file parsing error
    #[error("Failed to parse XSD file: {0}")]
    ParseError(String),

    /// XSD file not found
    #[error("Schema file not found: {0}")]
    FileNotFound(PathBuf),

    /// IO error reading schema file
    #[error("IO error reading schema file: {0}")]
    IoError(#[from] std::io::Error),

    /// Invalid XSD structure
    #[error("Invalid XSD structure: {0}")]
    InvalidStructure(String),

    /// Missing required XSD element
    #[error("Missing required XSD element: {0}")]
    MissingElement(String),

    /// Unsupported XSD feature
    #[error("Unsupported XSD feature: {0}")]
    UnsupportedFeature(String),

    /// Circular schema import
    #[error("Circular schema import detected: {0}")]
    CircularImport(PathBuf),

    /// Invalid namespace
    #[error("Invalid namespace: {0}")]
    InvalidNamespace(String),

    /// XML parsing error (from roxmltree)
    #[error("XML parsing error: {0}")]
    XmlError(String),

    /// Validation error
    #[error("Validation error: {0}")]
    ValidationError(String),
}

impl From<roxmltree::Error> for SchemaError {
    fn from(err: roxmltree::Error) -> Self {
        SchemaError::XmlError(err.to_string())
    }
}

impl From<quick_xml::Error> for SchemaError {
    fn from(err: quick_xml::Error) -> Self {
        SchemaError::ParseError(err.to_string())
    }
}

/// Result type for schema operations
pub type SchemaResult<T> = Result<T, SchemaError>;
