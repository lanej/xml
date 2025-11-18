//! XSD parser implementation
//!
//! Parses XSD files using quick-xml for streaming and roxmltree for tree access.

use std::fs;
use std::path::Path;

use roxmltree::{Document, Node};

use super::error::{SchemaError, SchemaResult};
use super::schema_types::{
    AttributeDefinition, ComplexType, ContentModel, ElementDefinition, Schema, SimpleType,
};

const XS_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema";

/// Parse an XSD file and return a Schema
///
/// # Arguments
///
/// * `path` - Path to the XSD file
///
/// # Returns
///
/// Returns a `Schema` on success, or a `SchemaError` on failure.
///
/// # Errors
///
/// - `SchemaError::FileNotFound` if the XSD file doesn't exist
/// - `SchemaError::ParseError` if the XSD is malformed
/// - `SchemaError::InvalidStructure` if the XSD doesn't have xs:schema root
///
/// # Examples
///
/// ```no_run
/// use xml::schema::parse_xsd;
/// use std::path::Path;
///
/// let schema = parse_xsd(Path::new("books.xsd"))?;
/// println!("Loaded schema with {} global elements", schema.global_elements.len());
/// # Ok::<(), xml::schema::SchemaError>(())
/// ```
pub fn parse_xsd(path: &Path) -> SchemaResult<Schema> {
    // Check if file exists
    if !path.exists() {
        return Err(SchemaError::FileNotFound(path.to_path_buf()));
    }

    // Read file content
    let content = fs::read_to_string(path)?;

    // Parse XSD as XML tree
    let doc = Document::parse(&content)?;

    // Find schema root element
    let root = doc.root_element();
    if !is_schema_element(&root) {
        return Err(SchemaError::InvalidStructure(
            "Root element is not xs:schema".to_string(),
        ));
    }

    // Parse schema
    parse_schema_element(&root, path)
}

/// Check if a node is an xs:schema element
fn is_schema_element(node: &Node) -> bool {
    node.tag_name().name() == "schema"
        && node
            .tag_name()
            .namespace()
            .map_or(false, |ns| ns == XS_NAMESPACE)
}

/// Parse xs:schema element
fn parse_schema_element(node: &Node, _base_path: &Path) -> SchemaResult<Schema> {
    let mut schema = Schema::new();

    // Parse targetNamespace
    schema.target_namespace = node.attribute("targetNamespace").map(String::from);

    // Parse elementFormDefault
    schema.element_form_default = node
        .attribute("elementFormDefault")
        .map_or(false, |v| v == "qualified");

    // Parse attributeFormDefault
    schema.attribute_form_default = node
        .attribute("attributeFormDefault")
        .map_or(false, |v| v == "qualified");

    // Parse child elements
    for child in node.children().filter(|n| n.is_element()) {
        match child.tag_name().name() {
            "element" => {
                if let Ok(element) = parse_global_element(&child, &mut schema) {
                    schema.global_elements.insert(element.name.clone(), element);
                }
            }
            "complexType" => {
                if let Ok(complex_type) = parse_complex_type(&child) {
                    schema
                        .complex_types
                        .insert(complex_type.name.clone(), complex_type);
                }
            }
            "simpleType" => {
                if let Ok(simple_type) = parse_simple_type(&child) {
                    schema
                        .simple_types
                        .insert(simple_type.name.clone(), simple_type);
                }
            }
            "import" => {
                // Track import but don't follow it yet
                if let Some(location) = child.attribute("schemaLocation") {
                    schema.imports.push(location.into());
                }
            }
            "include" => {
                // Track include but don't follow it yet
                if let Some(location) = child.attribute("schemaLocation") {
                    schema.includes.push(location.into());
                }
            }
            _ => {
                // Ignore other elements (annotation, etc.)
            }
        }
    }

    Ok(schema)
}

/// Parse global xs:element
fn parse_global_element(node: &Node, schema: &mut Schema) -> SchemaResult<ElementDefinition> {
    let mut element = ElementDefinition::default();

    // Parse name (required for global elements)
    element.name = node
        .attribute("name")
        .ok_or_else(|| SchemaError::MissingElement("element/@name".to_string()))?
        .to_string();

    // Parse type
    element.type_name = node.attribute("type").map(String::from);

    // Parse minOccurs
    if let Some(min) = node.attribute("minOccurs") {
        element.min_occurs = min
            .parse()
            .map_err(|_| SchemaError::InvalidStructure("Invalid minOccurs".to_string()))?;
    }

    // Parse maxOccurs
    if let Some(max) = node.attribute("maxOccurs") {
        element.max_occurs = if max == "unbounded" {
            None
        } else {
            Some(
                max.parse()
                    .map_err(|_| SchemaError::InvalidStructure("Invalid maxOccurs".to_string()))?,
            )
        };
    }

    // Parse documentation
    element.documentation = extract_documentation(node);

    // Parse inline complex type if present
    if element.type_name.is_none() {
        for child in node.children().filter(|n| n.is_element()) {
            if child.tag_name().name() == "complexType" {
                // For inline types, create anonymous type with element name
                let type_name = format!("{}Type", element.name);
                let mut complex_type = parse_complex_type_content(&child)?;
                complex_type.name = type_name.clone();
                schema.complex_types.insert(type_name.clone(), complex_type);
                element.type_name = Some(type_name);
                break;
            }
        }
    }

    Ok(element)
}

/// Parse xs:complexType
fn parse_complex_type(node: &Node) -> SchemaResult<ComplexType> {
    let mut complex_type = ComplexType::default();

    // Parse name (required for global types)
    complex_type.name = node
        .attribute("name")
        .ok_or_else(|| SchemaError::MissingElement("complexType/@name".to_string()))?
        .to_string();

    parse_complex_type_content_into(node, &mut complex_type)?;
    Ok(complex_type)
}

/// Parse complexType content into an existing ComplexType
fn parse_complex_type_content_into(
    node: &Node,
    complex_type: &mut ComplexType,
) -> SchemaResult<()> {
    // Parse documentation
    complex_type.documentation = extract_documentation(node);

    // Parse content
    for child in node.children().filter(|n| n.is_element()) {
        match child.tag_name().name() {
            "sequence" => {
                complex_type.content_model = ContentModel::Sequence;
                complex_type.allowed_elements = parse_element_group(&child)?;
            }
            "choice" => {
                complex_type.content_model = ContentModel::Choice;
                complex_type.allowed_elements = parse_element_group(&child)?;
            }
            "all" => {
                complex_type.content_model = ContentModel::All;
                complex_type.allowed_elements = parse_element_group(&child)?;
            }
            "attribute" => {
                if let Ok(attr) = parse_attribute(&child) {
                    complex_type.allowed_attributes.push(attr);
                }
            }
            "simpleContent" | "complexContent" => {
                // Handle extension/restriction
                for extension in child.children().filter(|n| n.is_element()) {
                    if extension.tag_name().name() == "extension"
                        || extension.tag_name().name() == "restriction"
                    {
                        if let Some(base) = extension.attribute("base") {
                            complex_type.base_type = Some(base.to_string());
                        }
                        // Parse attributes from extension
                        for attr_node in extension.children().filter(|n| n.is_element()) {
                            if attr_node.tag_name().name() == "attribute" {
                                if let Ok(attr) = parse_attribute(&attr_node) {
                                    complex_type.allowed_attributes.push(attr);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    Ok(())
}

/// Parse xs:complexType content (helper for inline types)
fn parse_complex_type_content(node: &Node) -> SchemaResult<ComplexType> {
    let mut complex_type = ComplexType::default();
    parse_complex_type_content_into(node, &mut complex_type)?;
    Ok(complex_type)
}

/// Parse element group (sequence, choice, all)
fn parse_element_group(node: &Node) -> SchemaResult<Vec<ElementDefinition>> {
    let mut elements = Vec::new();

    for child in node.children().filter(|n| n.is_element()) {
        if child.tag_name().name() == "element" {
            elements.push(parse_local_element(&child)?);
        }
    }

    Ok(elements)
}

/// Parse local xs:element (within complexType)
fn parse_local_element(node: &Node) -> SchemaResult<ElementDefinition> {
    let mut element = ElementDefinition::default();

    // Check if this is a reference
    if let Some(ref_name) = node.attribute("ref") {
        element.name = ref_name.to_string();
        element.is_reference = true;
    } else {
        // Parse name
        element.name = node
            .attribute("name")
            .ok_or_else(|| SchemaError::MissingElement("element/@name or @ref".to_string()))?
            .to_string();
    }

    // Parse type
    element.type_name = node.attribute("type").map(String::from);

    // Parse minOccurs
    if let Some(min) = node.attribute("minOccurs") {
        element.min_occurs = min
            .parse()
            .map_err(|_| SchemaError::InvalidStructure("Invalid minOccurs".to_string()))?;
    }

    // Parse maxOccurs
    if let Some(max) = node.attribute("maxOccurs") {
        element.max_occurs = if max == "unbounded" {
            None
        } else {
            Some(
                max.parse()
                    .map_err(|_| SchemaError::InvalidStructure("Invalid maxOccurs".to_string()))?,
            )
        };
    }

    // Parse documentation
    element.documentation = extract_documentation(node);

    Ok(element)
}

/// Parse xs:simpleType
fn parse_simple_type(node: &Node) -> SchemaResult<SimpleType> {
    let mut simple_type = SimpleType::default();

    // Parse name
    simple_type.name = node
        .attribute("name")
        .ok_or_else(|| SchemaError::MissingElement("simpleType/@name".to_string()))?
        .to_string();

    // Parse documentation
    simple_type.documentation = extract_documentation(node);

    // Parse restriction
    for child in node.children().filter(|n| n.is_element()) {
        if child.tag_name().name() == "restriction" {
            if let Some(base) = child.attribute("base") {
                simple_type.base_type = base.to_string();
            }

            // Parse facets
            for facet in child.children().filter(|n| n.is_element()) {
                match facet.tag_name().name() {
                    "enumeration" => {
                        if let Some(value) = facet.attribute("value") {
                            simple_type.enumerations.push(value.to_string());
                        }
                    }
                    "pattern" => {
                        simple_type.pattern = facet.attribute("value").map(String::from);
                    }
                    "minLength" => {
                        if let Some(value) = facet.attribute("value") {
                            simple_type.min_length = value.parse().ok();
                        }
                    }
                    "maxLength" => {
                        if let Some(value) = facet.attribute("value") {
                            simple_type.max_length = value.parse().ok();
                        }
                    }
                    "minInclusive" => {
                        simple_type.min_inclusive = facet.attribute("value").map(String::from);
                    }
                    "maxInclusive" => {
                        simple_type.max_inclusive = facet.attribute("value").map(String::from);
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(simple_type)
}

/// Parse xs:attribute
fn parse_attribute(node: &Node) -> SchemaResult<AttributeDefinition> {
    let mut attribute = AttributeDefinition::default();

    // Parse name
    attribute.name = node
        .attribute("name")
        .ok_or_else(|| SchemaError::MissingElement("attribute/@name".to_string()))?
        .to_string();

    // Parse type
    attribute.type_name = node.attribute("type").unwrap_or("xs:string").to_string();

    // Parse use (required/optional)
    attribute.required = node
        .attribute("use")
        .map_or(false, |use_val| use_val == "required");

    // Parse default
    attribute.default_value = node.attribute("default").map(String::from);

    // Parse fixed
    attribute.fixed_value = node.attribute("fixed").map(String::from);

    // Parse documentation
    attribute.documentation = extract_documentation(node);

    Ok(attribute)
}

/// Extract documentation from xs:annotation/xs:documentation
fn extract_documentation(node: &Node) -> Option<String> {
    for child in node.children().filter(|n| n.is_element()) {
        if child.tag_name().name() == "annotation" {
            for annotation_child in child.children().filter(|n| n.is_element()) {
                if annotation_child.tag_name().name() == "documentation" {
                    return annotation_child.text().map(|s| s.trim().to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;
    use tempfile::NamedTempFile;

    #[test]
    fn test_parse_nonexistent_file() {
        let result = parse_xsd(Path::new("/nonexistent/file.xsd"));
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SchemaError::FileNotFound(_)));
    }

    #[test]
    fn test_parse_simple_schema() {
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="root" type="xs:string"/>
</xs:schema>"#;

        let mut file = NamedTempFile::new().unwrap();
        file.write_all(xsd.as_bytes()).unwrap();

        let schema = parse_xsd(file.path()).unwrap();
        assert_eq!(schema.global_elements.len(), 1);
        assert!(schema.global_elements.contains_key("root"));
    }

    #[test]
    fn test_parse_complex_type() {
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:complexType name="BookType">
    <xs:sequence>
      <xs:element name="title" type="xs:string"/>
      <xs:element name="author" type="xs:string"/>
    </xs:sequence>
  </xs:complexType>
</xs:schema>"#;

        let mut file = NamedTempFile::new().unwrap();
        file.write_all(xsd.as_bytes()).unwrap();

        let schema = parse_xsd(file.path()).unwrap();
        assert_eq!(schema.complex_types.len(), 1);

        let book_type = schema.complex_types.get("BookType").unwrap();
        assert_eq!(book_type.allowed_elements.len(), 2);
        assert_eq!(book_type.content_model, ContentModel::Sequence);
    }

    #[test]
    fn test_parse_simple_type_with_enumeration() {
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:simpleType name="StatusType">
    <xs:restriction base="xs:string">
      <xs:enumeration value="active"/>
      <xs:enumeration value="inactive"/>
      <xs:enumeration value="pending"/>
    </xs:restriction>
  </xs:simpleType>
</xs:schema>"#;

        let mut file = NamedTempFile::new().unwrap();
        file.write_all(xsd.as_bytes()).unwrap();

        let schema = parse_xsd(file.path()).unwrap();
        assert_eq!(schema.simple_types.len(), 1);

        let status_type = schema.simple_types.get("StatusType").unwrap();
        assert_eq!(status_type.enumerations.len(), 3);
        assert_eq!(status_type.base_type, "xs:string");
    }

    #[test]
    fn test_parse_attributes() {
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:complexType name="PersonType">
    <xs:attribute name="id" type="xs:integer" use="required"/>
    <xs:attribute name="nickname" type="xs:string"/>
  </xs:complexType>
</xs:schema>"#;

        let mut file = NamedTempFile::new().unwrap();
        file.write_all(xsd.as_bytes()).unwrap();

        let schema = parse_xsd(file.path()).unwrap();
        let person_type = schema.complex_types.get("PersonType").unwrap();

        assert_eq!(person_type.allowed_attributes.len(), 2);
        assert!(person_type.allowed_attributes[0].required);
        assert!(!person_type.allowed_attributes[1].required);
    }

    #[test]
    fn test_parse_documentation() {
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="book">
    <xs:annotation>
      <xs:documentation>A book element representing a publication</xs:documentation>
    </xs:annotation>
  </xs:element>
</xs:schema>"#;

        let mut file = NamedTempFile::new().unwrap();
        file.write_all(xsd.as_bytes()).unwrap();

        let schema = parse_xsd(file.path()).unwrap();
        let book_elem = schema.global_elements.get("book").unwrap();

        assert!(book_elem.documentation.is_some());
        assert!(book_elem
            .documentation
            .as_ref()
            .unwrap()
            .contains("publication"));
    }

    #[test]
    fn test_parse_min_max_occurs() {
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:complexType name="CatalogType">
    <xs:sequence>
      <xs:element name="book" type="xs:string" minOccurs="0" maxOccurs="unbounded"/>
    </xs:sequence>
  </xs:complexType>
</xs:schema>"#;

        let mut file = NamedTempFile::new().unwrap();
        file.write_all(xsd.as_bytes()).unwrap();

        let schema = parse_xsd(file.path()).unwrap();
        let catalog = schema.complex_types.get("CatalogType").unwrap();

        assert_eq!(catalog.allowed_elements[0].min_occurs, 0);
        assert_eq!(catalog.allowed_elements[0].max_occurs, None); // unbounded
    }

    #[test]
    fn test_parse_invalid_xml() {
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:element name="broken"
</xs:schema>"#;

        let mut file = NamedTempFile::new().unwrap();
        file.write_all(xsd.as_bytes()).unwrap();

        let result = parse_xsd(file.path());
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_choice_content_model() {
        let xsd = r#"<?xml version="1.0"?>
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:complexType name="ChoiceType">
    <xs:choice>
      <xs:element name="optionA" type="xs:string"/>
      <xs:element name="optionB" type="xs:integer"/>
    </xs:choice>
  </xs:complexType>
</xs:schema>"#;

        let mut file = NamedTempFile::new().unwrap();
        file.write_all(xsd.as_bytes()).unwrap();

        let schema = parse_xsd(file.path()).unwrap();
        let choice_type = schema.complex_types.get("ChoiceType").unwrap();

        assert_eq!(choice_type.content_model, ContentModel::Choice);
        assert_eq!(choice_type.allowed_elements.len(), 2);
    }

    #[test]
    fn test_parse_books_xsd() {
        let schema = parse_xsd(Path::new("examples/books.xsd")).unwrap();

        // Check global elements (library is the root element)
        assert!(schema.global_elements.contains_key("library"));

        // Check complex types
        assert!(schema.complex_types.contains_key("LibraryType"));
        assert!(schema.complex_types.contains_key("CategoryType"));
        assert!(schema.complex_types.contains_key("BookType"));
        assert!(schema.complex_types.contains_key("AuthorType"));

        // Check simple types (FormatType enum)
        assert!(schema.simple_types.contains_key("FormatType"));

        // Verify BookType details
        let book_type = schema.complex_types.get("BookType").unwrap();
        assert_eq!(book_type.content_model, ContentModel::Sequence);
        // BookType has: title, author, publisher, year, pages, format
        assert!(book_type.allowed_elements.len() >= 4);
        // BookType has: isbn (required), available (optional)
        assert!(book_type.allowed_attributes.len() >= 1);

        // Verify isbn attribute is required
        let isbn_attr = book_type
            .allowed_attributes
            .iter()
            .find(|a| a.name == "isbn")
            .unwrap();
        assert!(isbn_attr.required);

        // Verify FormatType enumerations
        let format_type = schema.simple_types.get("FormatType").unwrap();
        assert_eq!(format_type.enumerations.len(), 3);
        assert!(format_type.enumerations.contains(&"Hardcover".to_string()));
        assert!(format_type.enumerations.contains(&"Paperback".to_string()));
        assert!(format_type.enumerations.contains(&"eBook".to_string()));
    }
}
