# Feature Specification: LSP Server

**Feature ID:** lsp-server
**Version:** 0.2.0
**Status:** Planning
**Created:** 2025-11-16
**Constitution:** v1.1.0

---

## Overview

Add Language Server Protocol (LSP) server functionality to the XML CLI tool, enabling IDE integration for XML editing with features like validation, completion, formatting, and navigation.

### Context

The XML CLI tool v0.1.0 provides excellent command-line functionality for viewing, querying, formatting, and validating XML documents. Adding LSP support will enable IDE integration, providing real-time feedback and assistance during XML editing.

This aligns with Constitution Principle 4 (Three-Mode Integration), completing the second of three modes:
- ✅ CLI mode (v0.1.0)
- 🎯 LSP mode (v0.2.0) - This specification
- 🔜 MCP mode (v0.3.0)

### Goals

1. **Enable IDE Integration**: Provide LSP server for VSCode, Neovim, Emacs, etc.
2. **Real-time Validation**: Live well-formedness and schema validation
3. **Schema-aware Features**: Completions and validation using XSD/DTD/RelaxNG
4. **Reuse CLI Infrastructure**: Leverage existing readers, parsers, and validators
5. **Maintain Performance**: Non-blocking, async operations for responsive editing

### Non-Goals

- **XPath Query UI**: Not building query interface (use CLI for that)
- **Visual XML Editors**: Not creating graphical tree editors
- **Schema Generation**: Not inferring schemas from documents
- **Custom XML Transformations**: XSLT remains in CLI (v0.3.0)
- **Multi-document Refactoring**: Single-file focus for v0.2.0

---

## User Stories

### US-001: IDE Integration
**As a** developer using VSCode/Neovim/Emacs
**I want** XML LSP server support
**So that** I get real-time feedback while editing XML files

**Acceptance Criteria:**
- LSP server starts via `xml lsp` command
- Works with standard LSP clients (VSCode extension, vim-lsp, etc.)
- Minimal configuration required (<5 lines in editor config)
- Server starts in <1 second
- Supports stdio and TCP transport

### US-002: Real-time Validation
**As an** XML document author
**I want** immediate feedback on XML errors
**So that** I can fix issues as I type

**Acceptance Criteria:**
- Diagnostics appear as I type (debounced 500ms)
- Shows well-formedness errors with line/column
- Optional schema validation (XSD, DTD, RelaxNG)
- Clear, actionable error messages
- Error severity levels (error, warning, info)

### US-003: Schema-aware Completion
**As an** XML document author
**I want** intelligent element/attribute suggestions
**So that** I can write valid XML faster

**Acceptance Criteria:**
- Element completion based on schema context
- Attribute completion for current element
- Enumeration values for restricted attributes
- Namespace-aware suggestions
- Works without schema (fallback to document elements)

### US-004: Document Formatting
**As an** XML document author
**I want** automatic formatting on save
**So that** my XML is consistently styled

**Acceptance Criteria:**
- Format document command (Shift+Alt+F in VSCode)
- Format on save option
- Configurable indentation (2 or 4 spaces, tabs)
- Preserves CDATA and comments
- Fast (<100ms for 1MB files)

### US-005: Navigation Support
**As an** XML document author
**I want** to navigate XML structure easily
**So that** I can work with large documents efficiently

**Acceptance Criteria:**
- Document outline/symbols view
- Go to definition for schema-defined elements
- Breadcrumb navigation
- Folding ranges for elements
- Find references to elements

### US-006: Hover Information
**As an** XML document author
**I want** to see element/attribute documentation on hover
**So that** I understand what I'm editing

**Acceptance Criteria:**
- Shows element/attribute name and type
- Displays schema documentation if available
- Shows namespace information
- Works for both elements and attributes
- Appears in <200ms

---

## Functional Requirements

### LSP Server Lifecycle

#### FR-001: Server Initialization
**Priority:** P0 (Critical)
**User Story:** US-001

The LSP server MUST:
- Accept `initialize` request with client capabilities
- Return server capabilities in response
- Support both stdio and TCP transport
- Initialize in <1 second
- Log to stderr or dedicated log file

**Implementation Notes:**
- Use `tower-lsp` framework for LSP protocol handling
- Async/await with tokio runtime
- Graceful shutdown on `exit` notification

#### FR-002: Document Synchronization
**Priority:** P0 (Critical)
**User Story:** US-002

The server MUST:
- Handle `textDocument/didOpen` notifications
- Handle `textDocument/didChange` (incremental preferred, full supported)
- Handle `textDocument/didSave` notifications
- Handle `textDocument/didClose` notifications
- Maintain in-memory document state
- Support UTF-8 and UTF-16 encodings

**Implementation Notes:**
- Store documents in concurrent HashMap
- Parse on didOpen and didChange
- Debounce parsing by 500ms to avoid excessive work

#### FR-003: Workspace Management
**Priority:** P1 (High)
**User Story:** US-001

The server SHOULD:
- Support workspace folders
- Discover schema files in workspace (.xsd, .dtd, .rng)
- Watch for schema file changes
- Provide workspace-wide symbol search

### Diagnostics

#### FR-004: Well-formedness Validation
**Priority:** P0 (Critical)
**User Story:** US-002

The server MUST:
- Validate XML well-formedness on document change
- Report errors with line and column positions
- Provide clear, actionable error messages
- Use error severity for ill-formed XML
- Clear diagnostics when errors are fixed

**Implementation Notes:**
- Reuse quick-xml parser from v0.1.0
- Map quick-xml errors to LSP Diagnostic type
- Debounce validation by 500ms

#### FR-005: Schema Validation (XSD)
**Priority:** P1 (High)
**User Story:** US-002

The server SHOULD:
- Validate against XSD schemas when available
- Discover schema from `xsi:schemaLocation` or workspace
- Report schema validation errors as warnings
- Allow disabling schema validation via config
- Cache parsed schemas for performance

**Implementation Notes:**
- Use `xsd-parser` or similar for XSD support
- Consider `libxml2` bindings for full XSD support
- Schema validation is optional feature

#### FR-006: DTD/RelaxNG Validation
**Priority:** P2 (Medium)
**User Story:** US-002

The server MAY:
- Validate against DTD when DOCTYPE present
- Validate against RelaxNG schemas
- Report validation errors as warnings

**Implementation Notes:**
- Lower priority than XSD
- May require additional libraries

### Code Completion

#### FR-007: Element Name Completion
**Priority:** P1 (High)
**User Story:** US-003

The server SHOULD:
- Suggest valid child elements based on schema context
- Suggest closing tags for open elements
- Suggest elements from document when no schema
- Filter suggestions based on typed prefix
- Provide snippet completions (element with closing tag)

**Implementation Notes:**
- Trigger on `<` character
- Use schema tree to determine valid children
- Fallback to document scanning without schema

#### FR-008: Attribute Name Completion
**Priority:** P1 (High)
**User Story:** US-003

The server SHOULD:
- Suggest valid attributes for current element
- Include required attributes first
- Show attribute types in completion item
- Filter already-present attributes
- Provide documentation from schema

**Implementation Notes:**
- Trigger on space within element tag
- Parse schema to get attribute definitions
- Mark required vs optional attributes

#### FR-009: Attribute Value Completion
**Priority:** P2 (Medium)
**User Story:** US-003

The server MAY:
- Suggest enumeration values from schema
- Suggest boolean values (true/false)
- Suggest namespace URIs for xmlns attributes
- Provide file path completion for schema locations

**Implementation Notes:**
- Context-dependent based on attribute type
- Particularly useful for enumerations

### Formatting

#### FR-010: Document Formatting
**Priority:** P0 (Critical)
**User Story:** US-004

The server MUST:
- Implement `textDocument/formatting` request
- Pretty-print XML with configurable indentation
- Preserve CDATA sections
- Preserve comments
- Return formatted document as text edits
- Complete in <100ms for 1MB files

**Implementation Notes:**
- Reuse format logic from v0.1.0 CLI
- Support configuration for indent size
- Default: 2 spaces

#### FR-011: Format on Save
**Priority:** P1 (High)
**User Story:** US-004

The server SHOULD:
- Support editor's format-on-save feature
- Allow disabling via configuration
- Respect editor's formatting settings

#### FR-012: Range Formatting
**Priority:** P2 (Medium)
**User Story:** US-004

The server MAY:
- Implement `textDocument/rangeFormatting`
- Format only selected XML subtree
- Preserve surrounding formatting

### Navigation

#### FR-013: Document Symbols
**Priority:** P0 (Critical)
**User Story:** US-005

The server MUST:
- Implement `textDocument/documentSymbol` request
- Return hierarchical symbol tree of elements
- Include element name and attributes in label
- Support flat and hierarchical symbol lists
- Provide accurate ranges for navigation

**Implementation Notes:**
- Parse document with roxmltree
- Build symbol tree from DOM
- Include line/column ranges

#### FR-014: Folding Ranges
**Priority:** P1 (High)
**User Story:** US-005

The server SHOULD:
- Implement `textDocument/foldingRange` request
- Provide folding for element pairs
- Provide folding for comment blocks
- Support nested folding

**Implementation Notes:**
- Calculate ranges during parsing
- Match element start/end tags

#### FR-015: Go to Definition
**Priority:** P2 (Medium)
**User Story:** US-005

The server MAY:
- Navigate to schema definition for element/attribute
- Navigate to element declaration in DTD
- Open schema file in editor
- Highlight target definition

**Implementation Notes:**
- Requires schema file parsing and indexing
- May need workspace awareness

#### FR-016: Find References
**Priority:** P2 (Medium)
**User Story:** US-005

The server MAY:
- Find all uses of an element type
- Find all uses of an attribute
- Provide references across workspace
- Group references by file

### Hover Information

#### FR-017: Element/Attribute Hover
**Priority:** P1 (High)
**User Story:** US-006

The server SHOULD:
- Implement `textDocument/hover` request
- Show element name, namespace, and type
- Display schema documentation if available
- Show attribute types and constraints
- Format hover content as Markdown
- Respond in <200ms

**Implementation Notes:**
- Parse schema annotations for documentation
- Show namespace prefix resolution
- Display cardinality (required, optional, etc.)

#### FR-018: Value Hover
**Priority:** P2 (Medium)
**User Story:** US-006

The server MAY:
- Show type information for attribute values
- Display enumeration constraints
- Show pattern constraints (regex)

---

## Non-Functional Requirements

### Performance

#### NFR-001: Startup Time
**Priority:** P0 (Critical)

The LSP server MUST:
- Initialize in <1 second
- Be ready to accept requests immediately after initialization
- Load configuration in <100ms

**Measurement:** Time from process start to `initialized` notification

#### NFR-002: Parsing Performance
**Priority:** P0 (Critical)

The server MUST:
- Parse 1MB XML in <100ms
- Parse 10MB XML in <1 second
- Use incremental parsing for changes when possible
- Not block editor while parsing

**Measurement:** Time from `didChange` to diagnostics published

#### NFR-003: Completion Performance
**Priority:** P1 (High)

The server SHOULD:
- Provide completions in <200ms
- Cache parsed schemas
- Precompute completion lists where possible

**Measurement:** Time from `textDocument/completion` request to response

#### NFR-004: Memory Usage
**Priority:** P1 (High)

The server SHOULD:
- Use <100MB RAM for typical workspaces
- Scale linearly with document size
- Release memory for closed documents
- Limit schema cache size

**Measurement:** RSS memory during typical editing session

### Reliability

#### NFR-005: Error Handling
**Priority:** P0 (Critical)

The server MUST:
- Never crash on malformed XML
- Recover gracefully from invalid schemas
- Log errors without disrupting editor
- Handle concurrent requests safely

#### NFR-006: Correctness
**Priority:** P0 (Critical)

The server MUST:
- Provide accurate diagnostics
- Never report false positives for well-formed XML
- Correctly parse XML 1.0 and 1.1
- Handle all UTF-8 characters correctly

#### NFR-007: Compatibility
**Priority:** P0 (Critical)

The server MUST:
- Comply with LSP 3.17 specification
- Work with VSCode LSP client
- Work with vim-lsp, coc.nvim
- Work with Emacs lsp-mode
- Support both stdio and TCP transport

### Usability

#### NFR-008: Configuration
**Priority:** P1 (High)

The server SHOULD:
- Provide sensible defaults (zero-config)
- Support configuration via LSP settings
- Allow per-workspace configuration
- Document all configuration options

**Configuration Options:**
```json
{
  "xml.validation.enabled": true,
  "xml.validation.schema": "auto|xsd|dtd|none",
  "xml.format.enabled": true,
  "xml.format.indentSize": 2,
  "xml.format.useTabs": false,
  "xml.completion.enabled": true,
  "xml.hover.enabled": true,
  "xml.schemaCache.enabled": true,
  "xml.schemaCache.size": 100,
  "xml.trace.server": "off|messages|verbose"
}
```

#### NFR-009: Logging
**Priority:** P1 (High)

The server SHOULD:
- Log to stderr by default
- Support configurable log levels
- Include timestamps in logs
- Log performance metrics in debug mode
- Rotate log files to prevent unbounded growth

#### NFR-010: Error Messages
**Priority:** P0 (Critical)

The server MUST:
- Provide clear, actionable error messages
- Include context (element, line, column)
- Suggest fixes when possible
- Use proper error severity levels

### Maintainability

#### NFR-011: Code Quality
**Priority:** P0 (Critical)

The implementation MUST:
- Maintain `#![forbid(unsafe_code)]`
- Pass clippy with no warnings
- Follow Rust API guidelines
- Use async/await consistently

#### NFR-012: Testing
**Priority:** P0 (Critical)

The implementation MUST:
- Include unit tests for LSP handlers
- Include integration tests with mock client
- Test all LSP features
- Achieve >80% code coverage for LSP module
- Include performance benchmarks

#### NFR-013: Documentation
**Priority:** P1 (High)

The implementation SHOULD:
- Document all public LSP APIs
- Provide usage examples
- Include editor configuration guides
- Document troubleshooting steps

---

## Architecture

### High-Level Design

```
┌─────────────────────────────────────────────────────────────┐
│                    Editor (VSCode, Vim, etc.)               │
└─────────────────────────┬───────────────────────────────────┘
                          │ LSP Protocol (JSON-RPC)
                          │ (stdio or TCP)
┌─────────────────────────▼───────────────────────────────────┐
│                      tower-lsp Framework                     │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              LSP Request Handlers                     │  │
│  │  - initialize/initialized                            │  │
│  │  - textDocument/* (didOpen, didChange, etc.)         │  │
│  │  - completionItem/resolve                            │  │
│  │  - hover                                              │  │
│  │  - formatting                                         │  │
│  └────────────┬────────────────────────┬─────────────────┘  │
└───────────────┼────────────────────────┼────────────────────┘
                │                        │
    ┌───────────▼──────────┐  ┌─────────▼──────────┐
    │  Document Manager    │  │  Schema Registry   │
    │  - Parse documents   │  │  - Load XSD/DTD    │
    │  - Track changes     │  │  - Cache schemas   │
    │  - Debounce updates  │  │  - Resolve refs    │
    └──────────┬───────────┘  └─────────┬──────────┘
               │                        │
    ┌──────────▼────────────────────────▼──────────┐
    │          Shared XML Infrastructure           │
    │  ┌────────────────────────────────────────┐  │
    │  │  quick-xml (streaming, validation)     │  │
    │  │  roxmltree (tree, symbols, hover)      │  │
    │  │  XPath evaluator (future: queries)     │  │
    │  └────────────────────────────────────────┘  │
    └──────────────────────────────────────────────┘
```

### Module Structure

```
src/
├── lib.rs                      # Re-export LSP module
├── lsp/
│   ├── mod.rs                  # LSP module root
│   ├── server.rs               # LSP server implementation (tower-lsp backend)
│   ├── handlers/
│   │   ├── mod.rs              # Handler exports
│   │   ├── lifecycle.rs        # initialize, initialized, shutdown
│   │   ├── text_sync.rs        # didOpen, didChange, didSave, didClose
│   │   ├── diagnostics.rs      # Validation and diagnostics
│   │   ├── completion.rs       # Completion provider
│   │   ├── hover.rs            # Hover provider
│   │   ├── formatting.rs       # Document formatting
│   │   ├── symbols.rs          # Document symbols, outline
│   │   └── folding.rs          # Folding ranges
│   ├── document.rs             # Document state management
│   ├── schema/
│   │   ├── mod.rs              # Schema module
│   │   ├── registry.rs         # Schema cache and resolution
│   │   ├── xsd.rs              # XSD parser and validator
│   │   ├── dtd.rs              # DTD parser (optional)
│   │   └── relaxng.rs          # RelaxNG parser (optional)
│   ├── config.rs               # LSP configuration
│   ├── utils.rs                # LSP utilities (position conversion, etc.)
│   └── tests/
│       ├── mock_client.rs      # Mock LSP client for testing
│       └── integration.rs      # Integration tests
├── cli/
│   └── commands/
│       └── lsp.rs              # `xml lsp` command
```

### Key Components

#### 1. LSP Server (tower-lsp)
- Main entry point: `async fn main()` in `src/lsp/server.rs`
- Implements `tower_lsp::LanguageServer` trait
- Handles all LSP requests/notifications
- Manages document state and configuration

#### 2. Document Manager
- Tracks open documents in concurrent HashMap
- Parses XML on open/change
- Debounces parsing (500ms)
- Publishes diagnostics on parse
- Thread-safe document access

#### 3. Schema Registry
- Discovers schemas in workspace
- Parses and caches XSD/DTD/RelaxNG
- Resolves schema references
- Provides schema-based completions
- Validates documents against schemas

#### 4. Reused Infrastructure
- `quick-xml` for validation (existing)
- `roxmltree` for symbol tree (existing)
- `XPathResult` types (existing)
- Error types (existing, extended for LSP)

---

## Dependencies

### New Dependencies

```toml
[dependencies.lsp]
tower-lsp = "0.20"              # LSP server framework
tokio = { version = "1.35", features = ["full"] }  # Async runtime
serde = { version = "1.0", features = ["derive"] }  # JSON serialization
serde_json = "1.0"              # JSON parsing
async-trait = "0.1"             # Async traits for tower-lsp

[dependencies.schema]
# Option 1: Pure Rust (limited XSD support)
xsd-parser = "0.6"              # XSD parsing

# Option 2: Full XSD via libxml2 (requires C library)
# libxml = { version = "0.3", optional = true }

[dev-dependencies.lsp]
lsp-types = "0.95"              # LSP type definitions
assert_json_diff = "2.0"        # JSON testing
```

### Existing Dependencies (Reused)
- `quick-xml` - Validation, streaming
- `roxmltree` - Document tree, symbols
- `sxd-xpath` - Future query support
- `clap` - CLI integration
- `colored` - Log output

---

## Success Criteria

### SR-001: LSP Compliance
**Metric:** Server passes LSP compliance tests
**Target:** 100% of implemented features compliant with LSP 3.17

### SR-002: Editor Integration
**Metric:** Works with major editors
**Target:** Confirmed working with VSCode, Neovim (vim-lsp), Emacs (lsp-mode)

### SR-003: Validation Performance
**Metric:** Time to diagnostics after change
**Target:** <500ms for 1MB files, <2s for 10MB files

### SR-004: Completion Quality
**Metric:** Relevant completion items
**Target:** >80% of completions are relevant to context (user testing)

### SR-005: Stability
**Metric:** Server crashes
**Target:** 0 crashes during normal operation, graceful error handling

### SR-006: Test Coverage
**Metric:** Code coverage
**Target:** >80% coverage for LSP module, 100% of LSP requests tested

---

## Risks and Mitigations

### Risk 1: Schema Complexity
**Risk:** Full XSD support is complex and may require C bindings
**Impact:** High - Affects completion and validation quality
**Mitigation:** Start with basic XSD support using pure Rust, add libxml2 binding as optional feature later
**Status:** Accepted

### Risk 2: Performance on Large Files
**Risk:** Parsing 100MB+ XML files may be slow
**Impact:** Medium - Rare but affects user experience
**Mitigation:** Implement size limits, warn on large files, use incremental parsing
**Status:** Mitigated

### Risk 3: Incremental Parsing
**Risk:** LSP incremental sync is complex to implement correctly
**Impact:** Low - Can fallback to full document sync
**Mitigation:** Start with full sync, add incremental as optimization
**Status:** Mitigated

### Risk 4: Schema Discovery
**Risk:** Finding the right schema for a document is non-trivial
**Impact:** Medium - Affects completion quality without schema
**Mitigation:** Support multiple discovery methods (schemaLocation, workspace, config)
**Status:** Mitigated

### Risk 5: Testing LSP
**Risk:** LSP testing requires mock clients or real editors
**Impact:** Medium - Affects development speed
**Mitigation:** Use lsp-types for request/response validation, create mock client
**Status:** Mitigated

---

## Out of Scope

The following are explicitly **not** included in v0.2.0:

1. **XPath Query UI** - CLI handles this (v0.1.0)
2. **XSLT Transformations** - Deferred to v0.3.0
3. **XML Editing Operations** - Set/insert/delete deferred to v0.4.0
4. **Multi-file Refactoring** - Future enhancement
5. **Visual XML Tree Editor** - Not a language server feature
6. **Schema Generation** - Out of scope entirely
7. **Semantic Tokens** - Not valuable for XML
8. **Call Hierarchy** - Not applicable to XML
9. **Type Hierarchy** - Not applicable to XML
10. **Inline Values** - Not applicable to XML

---

## Examples

### Example 1: VSCode Configuration

`.vscode/settings.json`:
```json
{
  "xml.validation.enabled": true,
  "xml.validation.schema": "auto",
  "xml.format.indentSize": 2,
  "editor.formatOnSave": true,
  "xml.trace.server": "verbose"
}
```

Launch configuration:
```json
{
  "name": "XML LSP Server",
  "type": "node",
  "request": "launch",
  "command": "xml lsp",
  "args": ["--stdio"]
}
```

### Example 2: Diagnostic

For malformed XML:
```xml
<root>
  <child>
    <item>text</wrong>
  </child>
</root>
```

LSP diagnostic:
```json
{
  "range": {
    "start": { "line": 2, "character": 11 },
    "end": { "line": 2, "character": 17 }
  },
  "severity": 1,
  "source": "xml-lsp",
  "message": "Mismatched tag: expected </item>, found </wrong>",
  "code": "mismatched-tag"
}
```

### Example 3: Completion

When typing `<` inside a `<book>` element with XSD schema:

Request:
```json
{
  "textDocument": { "uri": "file:///path/to/book.xml" },
  "position": { "line": 5, "character": 4 }
}
```

Response (schema-aware):
```json
{
  "items": [
    {
      "label": "title",
      "kind": 10,
      "detail": "string",
      "documentation": "The title of the book",
      "insertText": "title>$1</title>",
      "insertTextFormat": 2
    },
    {
      "label": "author",
      "kind": 10,
      "detail": "string",
      "documentation": "The author of the book",
      "insertText": "author>$1</author>",
      "insertTextFormat": 2
    }
  ]
}
```

### Example 4: Document Symbols

For document:
```xml
<root>
  <section id="intro">
    <title>Introduction</title>
  </section>
  <section id="body">
    <title>Body</title>
  </section>
</root>
```

Response:
```json
[
  {
    "name": "root",
    "kind": 5,
    "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 7, "character": 7 } },
    "children": [
      {
        "name": "section [id=intro]",
        "kind": 5,
        "range": { "start": { "line": 1, "character": 2 }, "end": { "line": 3, "character": 12 } },
        "children": [
          {
            "name": "title",
            "kind": 5,
            "range": { "start": { "line": 2, "character": 4 }, "end": { "line": 2, "character": 31 } }
          }
        ]
      },
      {
        "name": "section [id=body]",
        "kind": 5,
        "range": { "start": { "line": 4, "character": 2 }, "end": { "line": 6, "character": 12 } }
      }
    ]
  }
]
```

---

## References

### Standards
- [Language Server Protocol Specification](https://microsoft.github.io/language-server-protocol/)
- [XML 1.0 Specification](https://www.w3.org/TR/xml/)
- [XML Schema (XSD) Specification](https://www.w3.org/TR/xmlschema11-1/)

### Implementation Guides
- [tower-lsp Documentation](https://docs.rs/tower-lsp/)
- [rust-analyzer LSP](https://github.com/rust-lang/rust-analyzer) - Reference implementation
- [vscode-xml](https://github.com/redhat-developer/vscode-xml) - Existing XML LSP (Java)

### Related Projects
- [xml-language-server](https://github.com/angelozerr/lsp4xml) - Java-based XML LSP
- [lemminx](https://github.com/eclipse/lemminx) - Eclipse XML LSP server

---

## Appendix A: LSP Feature Matrix

| Feature | Priority | Status | Notes |
|---------|----------|--------|-------|
| **Lifecycle** |
| initialize | P0 | Planned | Required |
| initialized | P0 | Planned | Required |
| shutdown | P0 | Planned | Required |
| exit | P0 | Planned | Required |
| **Text Synchronization** |
| textDocument/didOpen | P0 | Planned | Required |
| textDocument/didChange | P0 | Planned | Full sync, incremental later |
| textDocument/didSave | P0 | Planned | Trigger validation |
| textDocument/didClose | P0 | Planned | Cleanup |
| **Diagnostics** |
| textDocument/publishDiagnostics | P0 | Planned | Well-formedness + schema |
| **Completion** |
| textDocument/completion | P1 | Planned | Element, attribute, value |
| completionItem/resolve | P2 | Optional | Lazy load docs |
| **Hover** |
| textDocument/hover | P1 | Planned | Element/attribute info |
| **Formatting** |
| textDocument/formatting | P0 | Planned | Reuse CLI formatter |
| textDocument/rangeFormatting | P2 | Optional | Format selection |
| textDocument/onTypeFormatting | P3 | Not planned | Auto-close tags |
| **Navigation** |
| textDocument/documentSymbol | P0 | Planned | Outline view |
| textDocument/foldingRange | P1 | Planned | Code folding |
| textDocument/definition | P2 | Optional | Go to schema def |
| textDocument/references | P2 | Optional | Find element usage |
| **Code Actions** |
| textDocument/codeAction | P3 | Not planned | Future |
| **Semantic** |
| textDocument/semanticTokens | P3 | Not planned | Not valuable for XML |
| **Workspace** |
| workspace/symbol | P2 | Optional | Search across workspace |
| workspace/didChangeConfiguration | P1 | Planned | Runtime config changes |
| workspace/didChangeWatchedFiles | P2 | Optional | Schema file changes |

---

## Appendix B: Configuration Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "XML LSP Server Configuration",
  "type": "object",
  "properties": {
    "xml.validation.enabled": {
      "type": "boolean",
      "default": true,
      "description": "Enable XML validation"
    },
    "xml.validation.schema": {
      "type": "string",
      "enum": ["auto", "xsd", "dtd", "relaxng", "none"],
      "default": "auto",
      "description": "Schema validation type"
    },
    "xml.format.enabled": {
      "type": "boolean",
      "default": true,
      "description": "Enable XML formatting"
    },
    "xml.format.indentSize": {
      "type": "integer",
      "default": 2,
      "minimum": 1,
      "maximum": 8,
      "description": "Number of spaces for indentation"
    },
    "xml.format.useTabs": {
      "type": "boolean",
      "default": false,
      "description": "Use tabs instead of spaces"
    },
    "xml.completion.enabled": {
      "type": "boolean",
      "default": true,
      "description": "Enable code completion"
    },
    "xml.completion.autoCloseTags": {
      "type": "boolean",
      "default": true,
      "description": "Automatically close XML tags"
    },
    "xml.hover.enabled": {
      "type": "boolean",
      "default": true,
      "description": "Enable hover information"
    },
    "xml.schemaCache.enabled": {
      "type": "boolean",
      "default": true,
      "description": "Enable schema caching"
    },
    "xml.schemaCache.size": {
      "type": "integer",
      "default": 100,
      "minimum": 10,
      "maximum": 1000,
      "description": "Maximum number of schemas to cache"
    },
    "xml.trace.server": {
      "type": "string",
      "enum": ["off", "messages", "verbose"],
      "default": "off",
      "description": "Trace LSP server communication"
    }
  }
}
```

---

**End of Specification**
