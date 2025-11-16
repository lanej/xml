# XML Utility Research Findings

## Executive Summary

This document summarizes research on existing XML tools, libraries, and best practices to inform the development of a comprehensive Rust-based XML utility with CLI, LSP, and MCP server capabilities.

---

## 1. Existing XML CLI Tools Analysis

### xmllint
**Source**: libxml2 package
**Strengths**:
- Primary focus: validation and well-formedness checking
- XPath 1.0 support
- XML pretty-printing and reformatting
- Widely available and stable

**Limitations**:
- Read-only (no XML rewriting capabilities)
- Only XPath 1.0 (no XPath 2.0+)
- Limited query and transformation features

### XMLStarlet
**Source**: Open source, based on libxml2
**Strengths**:
- Comprehensive feature set: transform, query, validate, edit
- XSLT support with EXSLT extensions
- Shell script friendly
- Cross-platform (Linux, macOS, Windows)
- Can modify XML documents

**Limitations**:
- Only XPath 1.0
- Complex command-line syntax
- Performance issues with very large files

### xq (kislyuk/yq)
**Source**: Python-based wrapper around jq
**Strengths**:
- jq-like syntax (familiar to many developers)
- Streaming support with `--xml-item-depth`
- XML ↔ JSON conversion
- Roundtrip conversion with `-x` flag
- Entity expansion disabled (security)
- Memory-efficient streaming for large documents

**Limitations**:
- Python dependency
- Loses XML-specific features during JSON conversion (attributes vs elements)
- Limited native XML querying

### yq (mikefarah/yq)
**Source**: Go-based, standalone
**Strengths**:
- Lightweight, portable, single binary
- Multi-format: YAML, JSON, XML, CSV, TSV, TOML, properties
- jq-like syntax
- Active development

**Key Takeaway**: Modern tools favor jq-like syntax and multi-format support.

---

## 2. XML Language Server Protocol (LSP) Analysis

### LemMinX (Eclipse XML Language Server)
**Language**: Java (LSP4J + Xerces)
**License**: EPL-2.0

**Core LSP Features**:
1. Code Actions
2. Autocompletion (elements, attributes, values)
3. Document Highlighting
4. Document Links (XML Catalogs)
5. Document Symbols
6. Folding Ranges
7. Formatting & Range Formatting
8. Hover Information
9. Renaming
10. Syntax Error Reporting

**XML-Specific Features**:
- **Schema Validation**: XSD, DTD, RelaxNG
- **XML Catalogs**: OASIS XML Catalogs support with document links
- **Namespace Awareness**: Auto-completion with namespace context
- **Schema Binding**: Associate schemas with file patterns
- **Snippets**: Template insertion for common XML structures
- **Auto-close Tags**: Automatic closing tag insertion
- **Extensibility**: Plugin architecture for custom functionality

**Red Hat VS Code XML Extension Features**:
- Catalog validation (verifies xml.catalogs paths)
- Three catalog snippets for quick creation
- Grammar-aware formatting
- RelaxNG completion, hover, validation
- Symbol highlighting
- Document folding

**Client Support**: VSCode, Eclipse, Theia, Vim/Neovim, Emacs, Spring Tools

**Architecture Lessons**:
- Use mature parser (Xerces for Java, we'd use quick-xml/roxmltree)
- Extensible plugin system
- Strong schema integration
- Catalog support is essential for enterprise XML

---

## 3. Rust XML Parsing Libraries Evaluation

### Performance Comparison (Apple M1 Pro)

| Library | Huge Files | Large Files | Medium Files |
|---------|-----------|-------------|--------------|
| **quick-xml** | 2,997,887 ns | 1,250,053 ns | 206,232 ns |
| **roxmltree** | 3,147,424 ns | 1,494,886 ns | 421,137 ns |

### quick-xml
**Version**: 0.36
**Architecture**: Streaming event-based parser

**Strengths**:
- **Fastest** Rust XML parser
- Low-level, streaming API
- Minimal memory footprint
- Forgiving parser (less validation = faster)
- Excellent for read-only operations
- Serde support for serialization
- Encoding support (UTF-8, UTF-16, etc.)

**Use Cases**:
- High-performance reading
- Large file streaming
- When speed > strict validation
- Similar role to **calamine** in xlsx project

**Limitations**:
- No built-in DOM tree
- Requires manual state management for complex queries
- Less strict validation

### roxmltree
**Version**: 0.21
**Architecture**: Read-only tree representation (uses xmlparser internally)

**Strengths**:
- **Memory efficient**: 6-8x file size overhead
- Safe, simple API
- Strict validation (xmlparser does extensive checks)
- Full namespace support
- Document tree navigation
- Good for multi-GB files

**Use Cases**:
- When you need a DOM-like tree
- Safe, validated parsing
- Navigation and querying
- Moderate performance requirements

**Limitations**:
- Read-only (no mutations)
- Slower than quick-xml due to validation
- No XPath built-in

### xmltree
**Version**: 0.10
**Architecture**: Full DOM tree with read/write

**Strengths**:
- **Mutable** DOM tree
- Can create, modify, delete nodes
- Simple API for tree manipulation
- Good for editing operations
- Similar role to **umya-spreadsheet** in xlsx project

**Use Cases**:
- XML editing and transformation
- Building XML documents programmatically
- When mutations are needed

**Limitations**:
- Higher memory usage
- Slower than roxmltree
- Limited namespace support compared to roxmltree

### xml-rs
**Status**: Mature but maintenance mode
**Note**: No DTD validation support (entities in internal subset only)

---

## 4. XPath/XQuery/XSLT Implementation Options

### sxd-xpath + sxd-document
**Maturity**: Stable
**Standard**: XPath 1.0 only

**Strengths**:
- Pure Rust
- Stable and tested
- Simple API
- Integrates with sxd-document DOM

**Limitations**:
- **Only XPath 1.0** (major limitation)
- No XPath 2.0/3.0 features (sequences, types, functions)
- No XQuery support
- Limited compared to modern tools

### xrust
**Author**: ballsteve
**GitHub**: https://github.com/ballsteve/xrust
**Status**: Active development (2024-2025)
**Goal**: XPath 3.1, XQuery 3.1, XSLT 3.0

**Current Implementation**:
- ✅ XPath 1.0 equivalent (complete)
- ✅ XSLT 1.0 equivalent (complete)
- 🚧 XPath 2.0 features (in progress)
- 🚧 XSLT 2.0 features (partial)
- 📋 XPath 3.1 (roadmap)
- 📋 XSLT 3.0 (roadmap)

**Architecture**:
- Nom-inspired parser combinators
- Separate parsing and evaluation stages
- "Smite" tree with interior mutability
- Full node navigation
- Namespace support
- Compiles XPath/XSLT to internal transformation representation

**XSLT 1.0 Features** (implemented):
- Basic templating
- Literal result elements
- Element/text/attribute/comment/PI creation
- Sequences and messages
- Conditionals (if, choose)
- Repetition (for-each, for-each-group)
- Copying (copy, copy-of)
- Inclusion/importing

**Maturity Assessment**: Early stage but functional for v1.0 use cases

### Xee (Paligo)
**Status**: 2024 release
**Goal**: Modern XPath 3.1 + XSLT engine
**Implementation**: Bytecode compilation

**Features**:
- Command-line tool: `xee`
- Rust library: `xee-xpath`
- XPath query support
- XSLT AST, basic control flow, template selection
- Much XSLT functionality still pending

**Maturity**: Very early stage

### rust-libxslt
**Type**: FFI bindings to C libxslt
**Status**: Proof of concept (NOT production-ready)

**Pros**:
- Leverage mature libxslt
- Full XSLT 1.0 support

**Cons**:
- Requires C library
- Unsafe code
- Not idiomatic Rust
- Infant stage coverage

---

## 5. XML Schema Validation Libraries

### XSD (XML Schema Definition)

#### xmlschema (sebastienrousseau)
**Features**:
- Validates XML against XSD
- XML ↔ JSON conversion
- Pure Rust implementation

**Maturity**: Active, but check test coverage

#### xml-schema
**Purpose**: Generate Rust types from XSD
**Features**:
- Derive macros
- Structure generation from schema

**Use Case**: Code generation, not runtime validation

#### libxml::schemas
**Type**: FFI bindings to libxml2
**Features**:
- Full XSD 1.0 support (via libxml2)
- Production-ready
- Requires C dependency

**Recommendation**: Best for production XSD validation

### DTD (Document Type Definition)

**Status**: Limited support in Rust
**xml-rs**: Entities in internal subset only (no full validation)
**libxml2 bindings**: Full DTD support via FFI

### RelaxNG

#### relaxng-rust (dholroyd)
**Status**: Incomplete (as of 2021)
**Test Results**: 259 passed, 125 failed (from RelaxNG test suite)

**Maturity**: Not production-ready

#### libxml2 bindings
**Best option** for RelaxNG validation

---

## 6. Architecture Recommendations

### Dual Library Strategy (Like xlsx)

**Fast Read-Only Path** (quick-xml + roxmltree):
- Use **quick-xml** for streaming operations
- Use **roxmltree** when DOM tree is needed (XPath queries)
- Commands: `view`, `query`, `search`, `validate` (well-formedness)

**Full-Featured Read/Write Path** (xmltree or custom):
- Use **xmltree** for mutations
- Commands: `set`, `insert`, `delete`, `transform`
- Auto-backup (`.xml.bak`) before modifications

### XPath/XSLT Strategy

**Recommended**: **xrust**
- Currently supports XPath 1.0 + XSLT 1.0 (complete)
- Active development toward v2.0/v3.0
- Pure Rust (no C dependencies)
- Good architecture (parser combinators, two-stage processing)

**Alternative**: Start with **sxd-xpath** for stability, migrate to xrust later

**Fallback**: Offer libxslt bindings as optional feature for production XSLT

### Schema Validation Strategy

**Phase 1** (MVP):
- Well-formedness checking (quick-xml, roxmltree)
- DTD entity resolution (quick-xml supports basic DTD)

**Phase 2**:
- XSD validation via **libxml::schemas** (FFI) - most reliable
- Consider pure Rust **xmlschema** as experimental feature

**Phase 3**:
- RelaxNG support via libxml2 bindings

### LSP Server Architecture

**Framework**: **tower-lsp** (mature, idiomatic Rust)

**Core Features** (Priority 1):
1. Document symbols (element/attribute tree)
2. Hover (element/attribute info)
3. Formatting (pretty-print)
4. Folding ranges
5. Diagnostics (well-formedness errors)
6. Auto-close tags

**Schema-Aware Features** (Priority 2):
7. Completion (elements, attributes based on schema)
8. Validation (XSD/DTD/RelaxNG)
9. Go to definition (schema locations)
10. Hover with schema docs

**Advanced Features** (Priority 3):
11. XML Catalog support
12. Rename (elements/attributes)
13. Code actions (add attribute, wrap in element)
14. Document links

### MCP Server Architecture

**Pattern**: Follow xlsx JSON-RPC over stdio

**Tools to Expose**:
1. `query` - XPath queries
2. `view` - Pretty-print XML
3. `validate` - Schema validation
4. `transform` - XSLT transformation
5. `set_value` - Modify element/attribute
6. `convert_to_json` - XML → JSON
7. `convert_from_json` - JSON → XML
8. `format` - Pretty-print
9. `search` - Text/pattern search
10. `get_schema` - Extract schema info

### CLI Command Structure

```
xml <COMMAND>

Commands:
  # View & Query
  view <file>              - Pretty-print XML
  query <xpath> <file>     - XPath query
  search <pattern> <file>  - Search text content

  # Edit & Transform
  set <xpath> <value> <file>    - Set element/attribute value
  insert <xpath> <xml> <file>   - Insert element
  delete <xpath> <file>         - Delete nodes
  transform <xslt> <file>       - Apply XSLT

  # Validate & Schema
  validate <file>               - Check well-formedness
  validate --xsd <schema> <file> - XSD validation
  validate --dtd <dtd> <file>    - DTD validation

  # Format & Convert
  format <file>                 - Pretty-print
  minify <file>                 - Remove whitespace
  to-json <file>                - Convert to JSON
  from-json <file>              - Convert from JSON
  to-yaml <file>                - Convert to YAML
  to-csv <xpath> <file>         - Extract to CSV

  # Servers
  lsp                           - Start LSP server
  mcp stdio                     - Start MCP server (stdio)

  # Utilities
  completion <shell>            - Generate shell completions
```

---

## 7. Feature Parity Analysis

### Must-Have Features (MVP)

From xmllint:
- ✅ Well-formedness validation
- ✅ Pretty-printing
- ✅ XPath 1.0 queries

From XMLStarlet:
- ✅ Edit operations (set, insert, delete)
- ✅ XSLT transformations
- ✅ XPath queries

From xq:
- ✅ XML ↔ JSON conversion
- ✅ jq-like filtering syntax (via XPath)
- ✅ Streaming for large files

From LemMinX:
- ✅ LSP server with core features
- ✅ Schema-aware validation
- ✅ Auto-completion

### Differentiators

**Beyond existing tools**:
1. **Unified tool**: CLI + LSP + MCP in one binary
2. **Modern**: Rust performance + safety
3. **XPath 2.0+**: Via xrust (roadmap)
4. **Streaming**: Memory-efficient for huge files
5. **Type-safe**: Rust error handling
6. **Cross-platform**: Single binary, no runtime dependencies
7. **Shell completions**: Built-in for all major shells
8. **Backup automation**: Auto `.xml.bak` before edits

---

## 8. Implementation Priorities

### Phase 1: Core CLI (2-3 weeks)
- ✅ Project setup (Cargo, justfile)
- ✅ Error types
- Basic models (traits)
- Reader abstraction (quick-xml + roxmltree)
- Commands: `view`, `query` (XPath 1.0), `format`, `validate`
- Tests and benchmarks

### Phase 2: Write Operations (1-2 weeks)
- Writer abstraction (xmltree)
- Commands: `set`, `insert`, `delete`
- Backup mechanism (`.xml.bak`)
- Integration tests

### Phase 3: Transform & Validate (2 weeks)
- XSLT support (xrust)
- Schema validation (libxml2 bindings)
- Commands: `transform`, `validate --xsd`

### Phase 4: Conversions (1 week)
- XML ↔ JSON (serde_json)
- XML ↔ YAML (serde_yaml)
- XML → CSV (csv crate)

### Phase 5: MCP Server (1 week)
- JSON-RPC over stdio
- Expose core operations as tools
- Test with Claude Desktop

### Phase 6: LSP Server (2-3 weeks)
- tower-lsp setup
- Core features (symbols, hover, format, diagnostics)
- Schema-aware features
- Test with VSCode

### Phase 7: Polish (1 week)
- Documentation (README, examples)
- Shell completions
- Performance optimization
- Release binary builds

**Total**: ~10-13 weeks for full implementation

---

## 9. Library Selection Summary

| Purpose | Primary Library | Alternative | Rationale |
|---------|----------------|-------------|-----------|
| Fast read | quick-xml | xml-rs | Performance |
| Read-only tree | roxmltree | - | Memory efficiency + safety |
| Read/write tree | xmltree | custom | Simplicity |
| XPath/XSLT | xrust | sxd-xpath | Modern, v2.0+ roadmap |
| XSD validation | libxml::schemas | xmlschema | Production-ready |
| LSP framework | tower-lsp | - | Standard choice |
| CLI | clap | - | Derive macros |
| Async runtime | tokio | - | Ecosystem standard |
| JSON/YAML | serde | - | De facto standard |

---

## 10. Risk Assessment

### High Risk
- **XSLT complexity**: xrust is early stage; fallback to libxslt FFI if needed
- **XSD validation**: Pure Rust options immature; may need libxml2 FFI

### Medium Risk
- **XPath 2.0+**: xrust roadmap not complete; start with 1.0, upgrade later
- **LSP completeness**: Schema-aware features require mature XSD support

### Low Risk
- **Core parsing**: quick-xml/roxmltree are mature
- **CLI framework**: clap is proven
- **MCP server**: Simple JSON-RPC implementation

### Mitigation Strategies
1. **Incremental delivery**: Ship XPath 1.0 first, add 2.0 later
2. **FFI fallback**: Offer `--features libxml` for libxml2 bindings
3. **Feature flags**: Make XSLT, XSD optional features
4. **Clear documentation**: Set expectation on XPath/XSLT version support

---

## 11. Conclusion

The Rust XML ecosystem is **mature enough for a production CLI/LSP/MCP tool**, with the following caveats:

**Strengths**:
- Excellent parsing (quick-xml, roxmltree)
- Good LSP framework (tower-lsp)
- Solid foundation libraries

**Gaps**:
- XPath 2.0+ limited (xrust in progress)
- XSLT 2.0+ incomplete (xrust roadmap)
- XSD validation requires FFI (libxml2)

**Recommended Approach**:
1. Build MVP with XPath 1.0, basic XSLT 1.0
2. Use FFI for production XSD validation
3. Migrate to pure Rust as xrust/xmlschema mature
4. Ship early and often, following xlsx's proven architecture

This positions the tool as a **modern, fast, safe alternative** to xmllint/XMLStarlet with **unique LSP/MCP integration**, while managing expectations on advanced XPath/XSLT features.
