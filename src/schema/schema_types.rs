//! In-memory representation of XSD schema types
//!
//! This module defines the data structures used to represent parsed XSD schemas.

use std::collections::HashMap;
use std::path::PathBuf;

/// Represents an XSD element definition
#[derive(Debug, Clone, PartialEq)]
pub struct ElementDefinition {
    /// Element name
    pub name: String,

    /// Type name (reference to ComplexType or SimpleType)
    pub type_name: Option<String>,

    /// Minimum occurrences (default 1)
    pub min_occurs: u32,

    /// Maximum occurrences (None = unbounded)
    pub max_occurs: Option<u32>,

    /// Documentation from xs:annotation/xs:documentation
    pub documentation: Option<String>,

    /// Namespace (if qualified)
    pub namespace: Option<String>,

    /// Whether this is a reference to a global element
    pub is_reference: bool,
}

impl Default for ElementDefinition {
    fn default() -> Self {
        Self {
            name: String::new(),
            type_name: None,
            min_occurs: 1,
            max_occurs: Some(1),
            documentation: None,
            namespace: None,
            is_reference: false,
        }
    }
}

/// Content model for complex types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentModel {
    /// xs:sequence - ordered children
    Sequence,
    /// xs:choice - one of the children
    Choice,
    /// xs:all - all children in any order
    All,
    /// Simple content (text only)
    Simple,
    /// Empty content
    Empty,
}

/// Represents an XSD complex type definition
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexType {
    /// Type name
    pub name: String,

    /// Allowed child elements
    pub allowed_elements: Vec<ElementDefinition>,

    /// Allowed attributes
    pub allowed_attributes: Vec<AttributeDefinition>,

    /// Content model (sequence, choice, all)
    pub content_model: ContentModel,

    /// Documentation from xs:annotation/xs:documentation
    pub documentation: Option<String>,

    /// Base type (for extensions/restrictions)
    pub base_type: Option<String>,
}

impl Default for ComplexType {
    fn default() -> Self {
        Self {
            name: String::new(),
            allowed_elements: Vec::new(),
            allowed_attributes: Vec::new(),
            content_model: ContentModel::Sequence,
            documentation: None,
            base_type: None,
        }
    }
}

/// Represents an XSD attribute definition
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeDefinition {
    /// Attribute name
    pub name: String,

    /// Type name (reference to SimpleType or built-in type)
    pub type_name: String,

    /// Whether the attribute is required
    pub required: bool,

    /// Default value
    pub default_value: Option<String>,

    /// Fixed value
    pub fixed_value: Option<String>,

    /// Documentation from xs:annotation/xs:documentation
    pub documentation: Option<String>,
}

impl Default for AttributeDefinition {
    fn default() -> Self {
        Self {
            name: String::new(),
            type_name: "xs:string".to_string(),
            required: false,
            default_value: None,
            fixed_value: None,
            documentation: None,
        }
    }
}

/// Represents an XSD simple type definition
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleType {
    /// Type name
    pub name: String,

    /// Base type (xs:string, xs:integer, etc.)
    pub base_type: String,

    /// Enumeration values (for xs:restriction with xs:enumeration)
    pub enumerations: Vec<String>,

    /// Pattern restriction (regex)
    pub pattern: Option<String>,

    /// Min length restriction
    pub min_length: Option<u32>,

    /// Max length restriction
    pub max_length: Option<u32>,

    /// Min inclusive value
    pub min_inclusive: Option<String>,

    /// Max inclusive value
    pub max_inclusive: Option<String>,

    /// Documentation from xs:annotation/xs:documentation
    pub documentation: Option<String>,
}

impl Default for SimpleType {
    fn default() -> Self {
        Self {
            name: String::new(),
            base_type: "xs:string".to_string(),
            enumerations: Vec::new(),
            pattern: None,
            min_length: None,
            max_length: None,
            min_inclusive: None,
            max_inclusive: None,
            documentation: None,
        }
    }
}

/// Represents a complete XSD schema
#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    /// Target namespace
    pub target_namespace: Option<String>,

    /// Global element definitions (name -> ElementDefinition)
    pub global_elements: HashMap<String, ElementDefinition>,

    /// Complex type definitions (name -> ComplexType)
    pub complex_types: HashMap<String, ComplexType>,

    /// Simple type definitions (name -> SimpleType)
    pub simple_types: HashMap<String, SimpleType>,

    /// Imported schema file paths
    pub imports: Vec<PathBuf>,

    /// Included schema file paths
    pub includes: Vec<PathBuf>,

    /// Element form default (qualified or unqualified)
    pub element_form_default: bool,

    /// Attribute form default (qualified or unqualified)
    pub attribute_form_default: bool,
}

impl Default for Schema {
    fn default() -> Self {
        Self {
            target_namespace: None,
            global_elements: HashMap::new(),
            complex_types: HashMap::new(),
            simple_types: HashMap::new(),
            imports: Vec::new(),
            includes: Vec::new(),
            element_form_default: false,
            attribute_form_default: false,
        }
    }
}

impl Schema {
    /// Create a new empty schema
    pub fn new() -> Self {
        Self::default()
    }

    /// Get an element definition by name
    pub fn get_element(&self, name: &str) -> Option<&ElementDefinition> {
        self.global_elements.get(name)
    }

    /// Get a complex type by name
    pub fn get_complex_type(&self, name: &str) -> Option<&ComplexType> {
        self.complex_types.get(name)
    }

    /// Get a simple type by name
    pub fn get_simple_type(&self, name: &str) -> Option<&SimpleType> {
        self.simple_types.get(name)
    }
}
