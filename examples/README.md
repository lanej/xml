# XML Schema Examples

This directory contains example XML files and their corresponding XSD schemas for testing schema-aware features.

## Books Example

Demonstrates a book catalog with XSD schema validation.

### Files

- **books.xsd** - XSD schema defining the structure of a book catalog
  - Root element: `catalog` containing multiple `book` elements
  - Complex type: `BookType` with title, author, year, price, category
  - Simple type: `CategoryType` with enumeration values
  - Required attribute: `isbn`
  - Optional attribute: `edition`

- **books.xml** - Valid XML document conforming to books.xsd
  - Contains 3 book entries
  - Demonstrates required/optional attributes
  - Shows enumeration usage for categories
  - Includes namespace declarations and schema location

## Usage

### CLI Validation

```bash
# Validate XML against schema
xml validate-schema examples/books.xml --schema examples/books.xsd

# Auto-discover schema from xsi:schemaLocation
xml validate-schema examples/books.xml
```

### LSP Integration

Open `books.xml` in your editor with the XML LSP server running:
- Completions will show valid child elements based on schema
- Attribute completions indicate required vs optional
- Hover shows schema documentation
- Category values suggest enum options: fiction, non-fiction, technical, biography, other

### MCP Integration

```json
{
  "name": "xml_validate_schema",
  "arguments": {
    "xml_source": "<contents of books.xml>",
    "schema_path": "examples/books.xsd"
  }
}
```

## Schema Features Demonstrated

1. **Global Elements**: `catalog`
2. **Complex Types**: `BookType` with sequence content model
3. **Simple Types**: `CategoryType` with enumerations
4. **Attributes**: Required (`isbn`) and optional (`edition`)
5. **Occurrences**: `minOccurs="0"`, `maxOccurs="unbounded"`
6. **Documentation**: `xs:annotation` and `xs:documentation` elements
7. **Namespaces**: Target namespace and schema location
8. **Data Types**: xs:string, xs:integer, xs:decimal
