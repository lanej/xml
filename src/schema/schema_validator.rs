//! Schema validation logic
//!
//! Validates XML documents against parsed XSD schemas.

use std::collections::HashSet;

use roxmltree::{Document, Node};

use super::error::SchemaResult;
use super::schema_types::Schema;

/// Represents a validation error
#[derive(Debug, Clone, PartialEq)]
pub struct ValidationError {
    /// Line number in XML document
    pub line: usize,

    /// Column number in XML document
    pub column: usize,

    /// Element or attribute name that caused the error
    pub element: String,

    /// Error message
    pub message: String,

    /// Constraint that was violated
    pub constraint: String,
}

/// Result of schema validation
#[derive(Debug, Clone, PartialEq)]
pub struct ValidationResult {
    /// Whether the document is valid
    pub valid: bool,

    /// List of validation errors (empty if valid)
    pub errors: Vec<ValidationError>,
}

impl ValidationResult {
    /// Create a valid result
    pub fn valid() -> Self {
        Self {
            valid: true,
            errors: Vec::new(),
        }
    }

    /// Create an invalid result with errors
    pub fn invalid(errors: Vec<ValidationError>) -> Self {
        Self {
            valid: false,
            errors,
        }
    }
}

/// Validate an XML document against a schema
///
/// # Arguments
///
/// * `xml_source` - The XML document as a string
/// * `schema` - The parsed XSD schema
///
/// # Returns
///
/// Returns a `ValidationResult` with validation status and errors.
///
/// # Errors
///
/// Returns a `SchemaError` if the XML cannot be parsed.
///
/// # Examples
///
/// ```no_run
/// use xml::schema::{validate_against_schema, Schema};
///
/// let schema = Schema::new();
/// let xml = "<root><child>text</child></root>";
/// let result = validate_against_schema(xml, &schema)?;
/// if result.valid {
///     println!("XML is valid!");
/// } else {
///     for error in &result.errors {
///         println!("Error at line {}: {}", error.line, error.message);
///     }
/// }
/// # Ok::<(), xml::schema::SchemaError>(())
/// ```
pub fn validate_against_schema(
    xml_source: &str,
    schema: &Schema,
) -> SchemaResult<ValidationResult> {
    // Parse XML to check well-formedness first
    let doc = Document::parse(xml_source)?;

    let mut errors = Vec::new();

    // If schema is empty, just check well-formedness
    if schema.global_elements.is_empty() && schema.complex_types.is_empty() {
        return Ok(ValidationResult::valid());
    }

    // Validate root element
    let root = doc.root_element();
    validate_element(&root, schema, &mut errors);

    if errors.is_empty() {
        Ok(ValidationResult::valid())
    } else {
        Ok(ValidationResult::invalid(errors))
    }
}

/// Validate an element node against schema
fn validate_element(node: &Node, schema: &Schema, errors: &mut Vec<ValidationError>) {
    let element_name = node.tag_name().name();
    let pos = node.document().text_pos_at(node.range().start);

    // Check if element exists in schema (only for root element)
    let element_def = schema.get_element(element_name);
    let is_root = node.parent().map_or(true, |p| p.is_root());

    if is_root && element_def.is_none() && !schema.global_elements.is_empty() {
        errors.push(ValidationError {
            line: pos.row as usize,
            column: pos.col as usize,
            element: element_name.to_string(),
            message: format!("Root element '{}' not found in schema", element_name),
            constraint: "Root element not in global elements".to_string(),
        });
        return;
    }

    // Get complex type if element has one
    let complex_type = if let Some(elem_def) = element_def {
        if let Some(type_name) = &elem_def.type_name {
            // Strip namespace prefix for lookup
            let type_local = type_name.split(':').last().unwrap_or(type_name);
            schema.get_complex_type(type_local)
        } else {
            None
        }
    } else {
        None
    };

    // Validate attributes
    if let Some(ct) = complex_type {
        validate_attributes(node, ct, errors);

        // Validate child elements
        for child in node.children().filter(|n| n.is_element()) {
            validate_child_element(&child, ct, schema, errors);
        }
    }

    // Recursively validate children
    for child in node.children().filter(|n| n.is_element()) {
        validate_element(&child, schema, errors);
    }
}

/// Validate attributes of an element
fn validate_attributes(
    node: &Node,
    complex_type: &super::schema_types::ComplexType,
    errors: &mut Vec<ValidationError>,
) {
    let pos = node.document().text_pos_at(node.range().start);
    let element_name = node.tag_name().name();

    // Check for required attributes
    for attr_def in &complex_type.allowed_attributes {
        if attr_def.required && !node.has_attribute(attr_def.name.as_str()) {
            errors.push(ValidationError {
                line: pos.row as usize,
                column: pos.col as usize,
                element: element_name.to_string(),
                message: format!(
                    "Required attribute '{}' missing on element '{}'",
                    attr_def.name, element_name
                ),
                constraint: "Required attribute missing".to_string(),
            });
        }
    }

    // Check for invalid attributes
    let allowed_attrs: HashSet<&str> = complex_type
        .allowed_attributes
        .iter()
        .map(|a| a.name.as_str())
        .collect();

    for attr in node.attributes() {
        let attr_name = attr.name();
        // Skip namespace declarations
        if attr_name.starts_with("xmlns") {
            continue;
        }

        if !allowed_attrs.contains(attr_name) && !complex_type.allowed_attributes.is_empty() {
            errors.push(ValidationError {
                line: pos.row as usize,
                column: pos.col as usize,
                element: element_name.to_string(),
                message: format!(
                    "Attribute '{}' not allowed on element '{}'",
                    attr_name, element_name
                ),
                constraint: "Attribute not in schema".to_string(),
            });
        }

        // Validate enumeration values
        if let Some(attr_def) = complex_type
            .allowed_attributes
            .iter()
            .find(|a| a.name == attr_name)
        {
            // Get simple type for attribute
            if let Some(simple_type) = get_simple_type_for_attribute(attr_def, &node.document()) {
                if !simple_type.enumerations.is_empty()
                    && !simple_type.enumerations.contains(&attr.value().to_string())
                {
                    errors.push(ValidationError {
                        line: pos.row as usize,
                        column: pos.col as usize,
                        element: element_name.to_string(),
                        message: format!(
                            "Attribute '{}' value '{}' not in enumeration: {:?}",
                            attr_name,
                            attr.value(),
                            simple_type.enumerations
                        ),
                        constraint: "Enumeration constraint".to_string(),
                    });
                }
            }
        }
    }
}

/// Get simple type for attribute (stub - would need full schema context)
fn get_simple_type_for_attribute(
    _attr_def: &super::schema_types::AttributeDefinition,
    _doc: &Document,
) -> Option<super::schema_types::SimpleType> {
    // TODO: Look up simple type from schema
    // For now, return None to skip enumeration validation
    None
}

/// Validate child element against parent's complex type
fn validate_child_element(
    child: &Node,
    parent_type: &super::schema_types::ComplexType,
    _schema: &Schema,
    errors: &mut Vec<ValidationError>,
) {
    let child_name = child.tag_name().name();
    let pos = child.document().text_pos_at(child.range().start);

    // Check if child is allowed in parent
    let allowed = parent_type
        .allowed_elements
        .iter()
        .any(|e| e.name == child_name);

    if !allowed && !parent_type.allowed_elements.is_empty() {
        errors.push(ValidationError {
            line: pos.row as usize,
            column: pos.col as usize,
            element: child_name.to_string(),
            message: format!(
                "Element '{}' not allowed in content model of parent",
                child_name
            ),
            constraint: "Element not in content model".to_string(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::schema_types::{AttributeDefinition, ComplexType, ElementDefinition, Schema};
    use super::*;

    #[test]
    fn test_validate_well_formed() {
        let schema = Schema::new();
        let xml = "<root><child>text</child></root>";
        let result = validate_against_schema(xml, &schema).unwrap();
        assert!(result.valid);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_validate_malformed() {
        let schema = Schema::new();
        let xml = "<root><child>text</root>"; // Mismatched tags
        let result = validate_against_schema(xml, &schema);
        assert!(result.is_err());
    }

    #[test]
    fn test_validation_result_valid() {
        let result = ValidationResult::valid();
        assert!(result.valid);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_validation_result_invalid() {
        let errors = vec![ValidationError {
            line: 1,
            column: 5,
            element: "test".to_string(),
            message: "Invalid element".to_string(),
            constraint: "Element not in schema".to_string(),
        }];
        let result = ValidationResult::invalid(errors.clone());
        assert!(!result.valid);
        assert_eq!(result.errors, errors);
    }

    #[test]
    fn test_validate_element_not_in_schema() {
        let mut schema = Schema::new();
        schema.global_elements.insert(
            "allowed".to_string(),
            ElementDefinition {
                name: "allowed".to_string(),
                ..Default::default()
            },
        );

        let xml = "<notallowed/>";
        let result = validate_against_schema(xml, &schema).unwrap();
        assert!(!result.valid);
        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].message.contains("not found in schema"));
    }

    #[test]
    fn test_validate_required_attribute_missing() {
        let mut schema = Schema::new();
        let mut complex_type = ComplexType::default();
        complex_type.name = "TestType".to_string();
        complex_type.allowed_attributes.push(AttributeDefinition {
            name: "required_attr".to_string(),
            required: true,
            ..Default::default()
        });

        schema
            .complex_types
            .insert("TestType".to_string(), complex_type);
        schema.global_elements.insert(
            "test".to_string(),
            ElementDefinition {
                name: "test".to_string(),
                type_name: Some("TestType".to_string()),
                ..Default::default()
            },
        );

        let xml = "<test/>";
        let result = validate_against_schema(xml, &schema).unwrap();
        assert!(!result.valid);
        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].message.contains("Required attribute"));
    }

    #[test]
    fn test_validate_invalid_attribute() {
        let mut schema = Schema::new();
        let mut complex_type = ComplexType::default();
        complex_type.name = "TestType".to_string();
        complex_type.allowed_attributes.push(AttributeDefinition {
            name: "allowed_attr".to_string(),
            required: false,
            ..Default::default()
        });

        schema
            .complex_types
            .insert("TestType".to_string(), complex_type);
        schema.global_elements.insert(
            "test".to_string(),
            ElementDefinition {
                name: "test".to_string(),
                type_name: Some("TestType".to_string()),
                ..Default::default()
            },
        );

        let xml = r#"<test invalid_attr="value"/>"#;
        let result = validate_against_schema(xml, &schema).unwrap();
        assert!(!result.valid);
        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].message.contains("not allowed"));
    }

    #[test]
    fn test_validate_child_element_not_allowed() {
        let mut schema = Schema::new();
        let mut complex_type = ComplexType::default();
        complex_type.name = "ParentType".to_string();
        complex_type.allowed_elements.push(ElementDefinition {
            name: "allowed_child".to_string(),
            ..Default::default()
        });

        schema
            .complex_types
            .insert("ParentType".to_string(), complex_type);
        schema.global_elements.insert(
            "parent".to_string(),
            ElementDefinition {
                name: "parent".to_string(),
                type_name: Some("ParentType".to_string()),
                ..Default::default()
            },
        );

        let xml = "<parent><not_allowed/></parent>";
        let result = validate_against_schema(xml, &schema).unwrap();
        assert!(!result.valid);
        assert!(result
            .errors
            .iter()
            .any(|e| e.message.contains("not allowed")));
    }
}
