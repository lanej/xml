//! XSD Schema Support Module
//!
//! This module provides XSD (XML Schema Definition) 1.0 parsing and integration
//! for schema-aware XML editing and validation.
//!
//! # Architecture
//!
//! - **schema_types**: In-memory representation of XSD elements, types, and attributes
//! - **xsd_parser**: Parse XSD files using quick-xml streaming and roxmltree
//! - **schema_registry**: Cache parsed schemas with file watching
//! - **schema_validator**: Basic validation logic against parsed schemas
//! - **error**: Schema-specific error types
//!
//! # W3C Compliance
//!
//! Implements W3C XML Schema 1.0 specification:
//! - Part 1 (Structures): <https://www.w3.org/TR/xmlschema-1/>
//! - Part 2 (Datatypes): <https://www.w3.org/TR/xmlschema-2/>
//!
//! Phase 1 subset includes: elements, attributes, simple types, complex types,
//! enumerations, and documentation extraction.

// Forbid unsafe code per Constitution Principle 1
#![forbid(unsafe_code)]

mod error;
mod schema_registry;
mod schema_types;
mod schema_validator;
mod xsd_parser;

// Re-export public types
pub use error::{SchemaError, SchemaResult};
pub use schema_registry::SchemaRegistry;
pub use schema_types::{AttributeDefinition, ComplexType, ElementDefinition, Schema, SimpleType};
pub use schema_validator::{validate_against_schema, ValidationError, ValidationResult};
pub use xsd_parser::parse_xsd;
