# xml - Modern XML Command-Line Utility

A modern, fast, and safe XML tool for viewing, querying, formatting, and validating XML documents. Includes CLI, LSP server for IDE integration, and MCP server for AI assistants.

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![Tests](https://img.shields.io/badge/tests-99%20passing-brightgreen.svg)](tests/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)

**Status:**
- ✅ v0.1.0 Core CLI MVP - COMPLETE (27/27 tasks, 99/99 tests passing)
- ✅ v0.2.0 LSP Server - COMPLETE (54/54 unit tests passing, integration tests passing)
- ✅ v0.2.0 MCP Server - COMPLETE (4 tools, 1 prompt, integration tests passing)
- ✅ v0.2.1 XSD Schema Support - COMPLETE (101 unit tests, 84 integration tests, 7 MCP tests, 14 error tests passing)

## Features

### CLI Mode
- 🔍 **View** - Display XML with syntax highlighting and line numbers
- 🔎 **Query** - Execute XPath 1.0 queries with multiple output formats (text, JSON, XML, CSV)
- ✨ **Format** - Pretty-print XML with configurable indentation
- ✅ **Validate** - Check well-formedness with detailed error messages
- 🎯 **Schema Validation** (NEW in v0.2.1) - Validate XML against XSD schemas with detailed constraint checking

### LSP Mode (NEW in v0.2.0)
- 🔴 **Real-time Validation** - Live well-formedness checking with diagnostics
- 📝 **Auto-formatting** - Format on save (optional) and manual formatting with configurable indentation
- 🔍 **Document Symbols** - Outline view and navigation
- 📚 **Hover Information** - Element and attribute details on hover
- ✨ **Code Completion** - Auto-complete elements, attributes, and closing tags
- 📁 **Folding Ranges** - Code folding support
- 🎯 **Schema-Aware Editing** (NEW in v0.2.1) - XSD schema-aware completions and hover documentation

### MCP Mode (NEW in v0.2.0)
- 🔎 **XPath Queries** - Execute XPath 1.0 queries with multiple output formats
- ✅ **Validation** - Check XML well-formedness with detailed error messages
- ✨ **Formatting** - Pretty-print XML with configurable indentation
- 📊 **Structure Analysis** - Get hierarchical JSON representation of XML documents
- 📚 **AI Guidance** - Built-in prompt for systematic XML analysis
- 🎯 **Schema Validation** (NEW in v0.2.1) - Validate XML against XSD schemas programmatically

### Quality
- 🚀 **Fast** - Streaming parser for constant memory usage
- 🛡️ **Safe** - 100% safe Rust with no unsafe blocks (`#![forbid(unsafe_code)]`)
- 📦 **Zero Config** - Works out of the box with sensible defaults
- 🎯 **Well-Tested** - 54 unit tests at 100% pass rate

## Installation

### From Source

```bash
cargo install --path .
```

### From Crates.io (coming soon)

```bash
cargo install xml-cli
```

## Quick Start

```bash
# Display XML with syntax highlighting
xml view document.xml

# Query with XPath 1.0
xml query "//book[@year>2000]/title" catalog.xml

# Get query results as JSON
xml query --format json "//book/title" catalog.xml

# Validate well-formedness
xml validate document.xml

# Pretty-print with custom indentation
xml format --indent 4 document.xml

# Format in-place
xml format --in-place document.xml

# Generate shell completions
xml completions bash > ~/.bash_completion.d/xml
```

## Commands

### `xml view [FILE]`

Display XML documents with syntax highlighting and optional line numbers.

**Options:**
- `--pretty` - Pretty-print the XML before displaying
- `--color <OPTION>` - Color output: `auto` (default), `always`, `never`
- `--line-numbers` - Show line numbers

**Examples:**
```bash
# View with syntax highlighting
xml view config.xml

# View with line numbers
xml view --line-numbers data.xml

# View from stdin
cat document.xml | xml view

# Disable colors for piping
xml view --color never file.xml > output.txt
```

### `xml query <XPATH> [FILE]`

Execute XPath 1.0 queries on XML documents.

**Options:**
- `--format <FORMAT>` - Output format: `text` (default), `json`, `xml`, `csv`

**Examples:**
```bash
# Simple element selection
xml query "//title" books.xml

# With predicates
xml query "//book[@category='fiction']/title" books.xml

# XPath functions
xml query "count(//book)" books.xml
xml query "string(//book[1]/title)" books.xml

# Different output formats
xml query --format json "//title" books.xml
xml query --format csv "//book/title" books.xml

# Complex predicates
xml query "//book[price > 20]//title" catalog.xml
```

**Supported XPath 1.0 Features:**
- All axes (child, descendant, parent, ancestor, etc.)
- Predicates with comparison operators
- Functions: count(), string(), boolean(), number(), etc.
- Namespace-aware queries

### `xml format [FILE]`

Pretty-print XML with configurable indentation.

**Options:**
- `--output <FILE>` - Write to file instead of stdout
- `--indent <SIZE>` - Indentation size in spaces (default: 2)
- `--no-trim` - Preserve original whitespace
- `--in-place` - Modify file in-place

**Examples:**
```bash
# Format with default 2-space indent
xml format minified.xml

# Custom 4-space indentation
xml format --indent 4 document.xml

# Save to file
xml format --output formatted.xml input.xml

# In-place formatting
xml format --in-place document.xml
```

### `xml validate [FILE]`

Check XML well-formedness with detailed error reporting.

**Options:**
- `--keep-going` - Report all errors, don't stop at first
- `--detailed` - Show detailed error explanations

**Examples:**
```bash
# Validate a file
xml validate config.xml

# Validate from stdin
cat document.xml | xml validate

# Show all errors
xml validate --keep-going malformed.xml

# Get detailed explanations
xml validate --detailed problematic.xml
```

### `xml validate-schema [FILE]` (NEW in v0.2.1)

Validate XML documents against XSD (XML Schema Definition) 1.0 schemas with detailed constraint checking.

**Options:**
- `--schema <PATH>` - Path to XSD schema file (auto-discovers from filename if not specified)
- `--detailed` - Show detailed error explanations including constraint types

**Exit Codes:**
- `0` - XML is valid according to schema
- `1` - Schema validation errors found
- `2` - XML well-formedness errors
- `3` - Schema file not found or cannot be loaded

**Examples:**
```bash
# Validate against a specific schema
xml validate-schema examples/books.xml --schema examples/books.xsd

# Auto-discover schema (looks for books.xsd in same directory)
xml validate-schema examples/books.xml

# Get detailed validation errors
xml validate-schema document.xml --schema schema.xsd --detailed

# Validate from stdin
cat document.xml | xml validate-schema - --schema schema.xsd
```

**See also:** The `examples/` directory contains a complete working example with `books.xml` and `books.xsd`.

### `xml completions <SHELL>`

Generate shell completion scripts.

**Supported Shells:** `bash`, `zsh`, `fish`, `elvish`, `powershell`

**Examples:**
```bash
# Bash
xml completions bash > ~/.bash_completion.d/xml

# Zsh
xml completions zsh > ~/.zsh/completion/_xml

# Fish
xml completions fish > ~/.config/fish/completions/xml.fish
```

## Architecture

### Dual-Library Strategy

The tool uses different XML libraries optimized for specific use cases:

**Streaming Operations** (quick-xml):
- Constant O(1) memory usage
- Used for: view, format, validate
- Fast sequential processing
- No DOM tree construction

**Tree-Based Operations** (roxmltree + sxd-xpath):
- O(n) memory for DOM tree
- Used for: XPath queries
- W3C XPath 1.0 compliant
- Full document navigation

### Core Libraries

- **quick-xml** - Fastest streaming XML parser for Rust
- **roxmltree** - Memory-efficient read-only DOM tree
- **sxd-xpath** - XPath 1.0 evaluation engine
- **clap** - Command-line argument parsing with derive macros
- **colored** - ANSI terminal colors with auto-detection
- **tower-lsp** - LSP server framework (v0.2.0+)

## LSP Server (Language Server Protocol)

The XML LSP server provides IDE integration for XML editing.

### Starting the LSP Server

```bash
# Start LSP server (stdio transport)
xml lsp --stdio
```

### Neovim Configuration

```lua
vim.lsp.start({
  name = 'xml-lsp',
  cmd = { 'xml', 'lsp', '--stdio' },
  root_dir = vim.fn.getcwd(),
  filetypes = { 'xml' },
  settings = {
    xml = {
      validation = { enabled = true },
      format = {
        indentSize = 2,
        formatOnSave = false,  -- Set to true to enable auto-format on save
      },
      completion = { enabled = true },
    }
  }
})
```

### VSCode Configuration

Create a minimal extension or use generic LSP client:

```json
{
  "xml.lsp.command": "xml",
  "xml.lsp.args": ["lsp", "--stdio"],
  "xml.validation.enabled": true,
  "xml.format.indentSize": 2
}
```

### Features

- **Validation**: Real-time well-formedness checking
- **Formatting**: Document formatting with configurable indentation (optional format-on-save)
- **Symbols**: Document outline and breadcrumb navigation
- **Hover**: Element and attribute information
- **Completion**: Auto-complete elements, attributes, closing tags
- **Folding**: Code folding for multi-line elements

### Testing

To test the LSP server:

```bash
# Run automated integration tests
./tests/lsp_integration_test.sh

# Manual testing with Neovim
nvim -u tests/lsp_manual/nvim_config.lua tests/lsp_manual/valid.xml

# See comprehensive test guide
cat tests/lsp_manual/TESTING_GUIDE.md
```

### Configuration

```json
{
  "xml.validation.enabled": true,
  "xml.validation.schema": "auto",
  "xml.format.enabled": true,
  "xml.format.indentSize": 2,
  "xml.format.useTabs": false,
  "xml.format.formatOnSave": false,
  "xml.completion.enabled": true,
  "xml.completion.autoCloseTags": true,
  "xml.hover.enabled": true,
  "xml.trace.server": "off"
}
```

**Note**: Format-on-save is **disabled by default**. To enable automatic formatting when you save XML documents, set `"xml.format.formatOnSave": true`.

## MCP Server (Model Context Protocol)

The XML MCP server provides XML manipulation tools for AI assistants like Claude.

### Starting the MCP Server

```bash
# Start MCP server (stdio transport)
xml mcp --stdio
```

### Claude Desktop Configuration

Add to your Claude Desktop config file (`~/Library/Application Support/Claude/claude_desktop_config.json` on macOS):

```json
{
  "mcpServers": {
    "xml": {
      "command": "xml",
      "args": ["mcp", "--stdio"]
    }
  }
}
```

### Available Tools

#### `xml_query`
Execute XPath queries on XML documents with multiple output formats.

**Parameters:**
- `xml_source` (string, required): XML document to query
- `xpath` (string, required): XPath 1.0 expression
- `format` (string, optional): Output format - `text`, `json`, `xml`, or `csv` (default: `text`)

**Example:**
```json
{
  "name": "xml_query",
  "arguments": {
    "xml_source": "<books><book><title>XML Guide</title></book></books>",
    "xpath": "//title",
    "format": "json"
  }
}
```

#### `xml_validate`
Validate XML well-formedness.

**Parameters:**
- `xml_source` (string, required): XML document to validate

**Returns:**
```json
{
  "valid": true,
  "message": "XML is well-formed"
}
```

Or on error:
```json
{
  "valid": false,
  "error": "Error message",
  "message": "XML is not well-formed"
}
```

#### `xml_format`
Pretty-print XML with configurable indentation.

**Parameters:**
- `xml_source` (string, required): XML document to format
- `indent_size` (number, optional): Indentation width in spaces (default: 2)
- `use_tabs` (boolean, optional): Use tabs instead of spaces (default: false)

**Example:**
```json
{
  "name": "xml_format",
  "arguments": {
    "xml_source": "<root><child>text</child></root>",
    "indent_size": 2
  }
}
```

#### `xml_get_structure`
Get hierarchical structure of XML document as JSON.

**Parameters:**
- `xml_source` (string, required): XML document to analyze

**Returns:**
```json
{
  "root": {
    "type": "element",
    "name": "root",
    "attributes": {"id": "1"},
    "children": [
      {
        "type": "element",
        "name": "child",
        "children": [
          {"type": "text", "content": "text"}
        ]
      }
    ]
  }
}
```

### Available Prompts

#### `xml_analysis`
Provides guidance for systematically analyzing XML documents using the available tools.

The prompt explains:
- How to validate XML
- How to understand document structure
- How to extract specific data with XPath
- Common XPath patterns and examples

### Testing

To test the MCP server:

```bash
# Run automated integration tests
./tests/mcp_test.sh
```

### Feature Parity

The MCP server maintains feature parity with the CLI according to Constitution Principle 4:

| Feature | CLI Command | MCP Tool |
|---------|-------------|----------|
| XPath Query | `xml query` | `xml_query` |
| Validate | `xml validate` | `xml_validate` |
| Format | `xml format` | `xml_format` |
| Structure | N/A (LSP symbols) | `xml_get_structure` |

## Development

### Prerequisites

- Rust 1.70 or later

### Building

```bash
# Development build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Run benchmarks
cargo bench
```

### Testing

```bash
# All tests
cargo test

# Integration tests only
cargo test --test '*'

# Library tests only
cargo test --lib

# Specific test
cargo test test_view_simple
```

## Performance

### Target Benchmarks

- Parse 10 MB XML: < 100ms (streaming)
- XPath query on 1 MB: < 200ms (tree)
- Format 10 MB: < 100ms (streaming)

### Memory Usage

- **Streaming operations** (view, format, validate): O(1) constant memory
- **Tree operations** (query): ~6-8x file size for roxmltree DOM
- Large file support through streaming where possible

## Roadmap

### v0.1.0 - Core CLI MVP ✅ COMPLETE
- ✅ XML viewing with syntax highlighting
- ✅ XPath 1.0 query support
- ✅ Pretty-printing and formatting
- ✅ Well-formedness validation
- ✅ Shell completions
- ✅ 99 tests passing (100% pass rate)

### v0.2.0 - Servers (Planned)
- LSP server for IDE integration
- MCP server for AI assistant integration

### v0.3.0 - Advanced Features (Planned)
- XSLT 1.0 transformations
- XSD schema validation
- Format conversions (JSON, YAML, CSV)

### v0.4.0 - Editing (Planned)
- Set element/attribute values
- Insert/delete nodes
- XML manipulation operations

### v1.0.0 - Production (Planned)
- XPath 2.0+ support
- Full test coverage
- Performance optimization
- Comprehensive documentation

## Documentation

- [SPEC_COMPLIANCE.md](./SPEC_COMPLIANCE.md) - Specification compliance report
- [PHASE2_COMPLETE.md](./PHASE2_COMPLETE.md) - Phase 2 completion details
- [CLAUDE.md](./CLAUDE.md) - Architecture and implementation guide
- [RESEARCH.md](./RESEARCH.md) - Ecosystem research and library evaluation

## Comparison with Existing Tools

| Feature | xml | xmllint | XMLStarlet | xq |
|---------|-----|---------|------------|-----|
| XPath 1.0 | ✅ | ✅ | ✅ | ✅ |
| XPath 2.0+ | 🚧 | ❌ | ❌ | ❌ |
| XSLT | 🚧 | ❌ | ✅ | ❌ |
| XSD Validation | 🚧 | ✅ | ✅ | ❌ |
| XML Editing | 🚧 | ❌ | ✅ | ❌ |
| LSP Server | 🚧 | ❌ | ❌ | ❌ |
| MCP Server | 🚧 | ❌ | ❌ | ❌ |
| Streaming | ✅ | ❌ | ❌ | ✅ |
| Syntax Highlighting | ✅ | ❌ | ❌ | ✅ |
| Single Binary | ✅ | ❌ | ❌ | ❌ |
| Safe Rust | ✅ | N/A | N/A | ✅ |

🚧 = Planned for future versions

## Examples

### Basic XPath Query

```bash
# Find all book titles
xml query "//book/title" catalog.xml

# Books published after 2000
xml query "//book[@year>2000]/title" catalog.xml

# Count total books
xml query "count(//book)" catalog.xml
```

### Output Format Comparison

```bash
# Text format (default)
$ xml query "//book/title" books.xml
The Great Gatsby
1984

# JSON format
$ xml query --format json "//book/title" books.xml
{
  "type": "nodeset",
  "count": 2,
  "nodes": [
    "<title>The Great Gatsby</title>",
    "<title>1984</title>"
  ]
}

# XML format
$ xml query --format xml "//book/title" books.xml
<?xml version="1.0"?>
<result count="2">
  <node><title>The Great Gatsby</title></node>
  <node><title>1984</title></node>
</result>

# CSV format
$ xml query --format csv "//book/title" books.xml
index,content
0,<title>The Great Gatsby</title>
1,<title>1984</title>
```

### Piping Commands

```bash
# View and query together
xml view file.xml | xml query "//title"

# Format then validate
xml format messy.xml | xml validate

# Query with jq
xml query --format json "//title" books.xml | jq '.nodes[]'
```

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](./CONTRIBUTING.md) for guidelines.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

## Acknowledgments

- Inspired by the excellent [xlsx](../xlsx) project architecture
- Built on the shoulders of the Rust XML ecosystem: quick-xml, roxmltree, sxd-xpath
- Following patterns from xmllint, XMLStarlet, and modern CLI tools like xsv and ripgrep
- Constitution-driven development ensuring quality and safety

---

**Current Status:** Production-ready v0.1.0 Core CLI MVP with 27/27 tasks complete and 99/99 tests passing.
