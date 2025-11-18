# XML Schema Examples

This directory contains example XML and XSD files demonstrating schema validation features.

## Books Library Example

The `books.xml` and `books.xsd` files demonstrate a complete library catalog system with:

- **books.xsd**: XSD schema defining the structure of a library catalog
  - Multiple complex types (Library, Category, Book, Author)
  - Required and optional elements
  - Required attributes (isbn, established, category name)
  - Simple type enumeration (Format: Hardcover, Paperback, eBook)
  - Comprehensive documentation annotations

- **books.xml**: Sample library catalog conforming to the schema
  - Multiple categories (Fiction, Science, Technology)
  - Books with complete metadata
  - Authors with birth years
  - Various book formats

## Usage

### CLI Validation

Validate the XML file against its schema:

```bash
xml validate-schema examples/books.xml --schema examples/books.xsd
```

### LSP Schema-Aware Editing

1. Open `books.xml` in your editor with the XML LSP server configured
2. The LSP will automatically discover `books.xsd` (same directory, matching name)
3. Get schema-aware completions when adding new elements
4. Hover over elements to see schema documentation
5. Validation errors appear in real-time

### MCP Tool

Use the MCP tool to validate programmatically:

```json
{
  "name": "xml_validate_schema",
  "arguments": {
    "xml_source": "<file contents>",
    "schema_path": "examples/books.xsd"
  }
}
```

## Testing Schema Violations

Try these modifications to see validation errors:

1. Remove the `isbn` attribute from a book (required attribute)
2. Add an unknown element like `<rating>5</rating>` inside a book
3. Change a format to `"PDF"` (not in enumeration: Hardcover, Paperback, eBook)
4. Remove a required element like `<title>`
5. Add a second `<name>` element to library (violates sequence)

The schema validator will report detailed errors with line numbers and constraint violations.
