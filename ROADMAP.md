# XML CLI Tool - Roadmap

**Current Version:** 0.2.0 (Released)
**Next Version:** 0.2.1 (In Planning)
**Constitution:** v1.1.0

---

## Vision

Build a modern, fast, and safe XML toolchain in Rust that operates in three modes:
1. **CLI** - Command-line utilities for XML processing
2. **LSP** - Language Server Protocol for IDE integration
3. **MCP** - Model Context Protocol for AI assistant integration

All modes share core XML infrastructure and adhere to zero-unsafe-code principles.

---

## Release History

### v0.1.0 - Core CLI MVP ✅ (Released 2025-11-16)

**Status:** Production Ready
**Completion:** 27/27 tasks, 99/99 tests passing

**Features:**
- ✅ `xml view` - Syntax highlighting, line numbers
- ✅ `xml query` - XPath 1.0 queries with 4 output formats
- ✅ `xml format` - Pretty-printing with configurable indentation
- ✅ `xml validate` - Well-formedness checking with detailed errors
- ✅ `xml completions` - Shell completion generation

**Performance:**
- Parse: ~470ns per event (streaming O(1))
- Format 1MB: 6.85ms
- XPath query 1MB: 1.5ms
- All targets exceeded

**Quality:**
- 99 tests (35 unit + 64 integration)
- 100% pass rate
- Zero unsafe code
- Constitution compliant

**Documentation:**
- README.md, SPEC_COMPLIANCE.md, BENCHMARKS.md
- v0.1.0_RELEASE_NOTES.md
- PROJECT_STATUS.md

### v0.2.0 - LSP & MCP Servers ✅ (Released 2025-11-17)

**Status:** Production Ready
**Completion:** 54 LSP tasks + 4 MCP tools + 1 MCP prompt, all tests passing

**LSP Server Features:**
- ✅ Real-time XML validation with diagnostics
- ✅ Document formatting with configurable indentation
- ✅ Document symbols and outline view
- ✅ Folding ranges for code folding
- ✅ Hover information for elements/attributes
- ✅ Auto-completions (closing tags, elements, attributes)
- ✅ Configuration system with runtime updates
- ✅ Works in VSCode, Neovim, Emacs

**MCP Server Features:**
- ✅ JSON-RPC 2.0 protocol over stdio
- ✅ `xml_query` - XPath queries with text/JSON/XML/CSV formats
- ✅ `xml_validate` - Well-formedness validation
- ✅ `xml_format` - Pretty-printing with configurable indentation
- ✅ `xml_get_structure` - Hierarchical JSON representation
- ✅ `xml_analysis` prompt - Systematic XML analysis guidance
- ✅ Claude Desktop integration support

**Architecture:**
- Built on tower-lsp (LSP 3.17 compliant) and MCP protocol (2024-11-05)
- Async/await with tokio runtime
- Reuses quick-xml and roxmltree from v0.1.0
- Concurrent document management with DashMap (LSP)
- Shared core logic across CLI/LSP/MCP modes
- Zero unsafe code across all modes

**Constitution:**
- Created CONSTITUTION.md documenting 7 development principles
- Added Three-Mode Integration principle (CLI/LSP/MCP parity)
- All features maintain consistency across modes

**Testing:**
- 54 LSP unit tests + integration test suite
- 9 MCP integration tests (all tools and prompts)
- All tests passing at 100%

**Performance:**
- LSP: All targets met (<1s startup, <500ms validation)
- MCP: Instant tool responses via stdio transport

**Documentation:**
- README.md updated with LSP and MCP sections
- CONSTITUTION.md with development principles
- LSP configuration for VSCode/Neovim/Emacs
- MCP Claude Desktop configuration
- Integration test scripts

**Deferred to v0.2.1:**
- Schema-aware completions (XSD/DTD/RelaxNG)
- Schema validation
- Schema discovery and caching

---

## Current Development

### v0.2.1 - Schema Support 📋 (In Planning)

**Status:** Planning
**Target:** 2-3 weeks
**Focus:** XSD schema integration for enhanced LSP and MCP features

**Features:**
- XSD schema parsing and in-memory representation
- Schema-aware element completions (based on schema, not just document)
- Schema-aware attribute completions with type information
- Enumeration value suggestions from schema definitions
- Schema documentation in hover tooltips
- Schema discovery (workspace scanning, xsi:schemaLocation)
- Schema cache management with invalidation
- CLI command: `xml validate-schema` for XSD/DTD/RelaxNG validation

**LSP Enhancements:**
- Completions show allowed child elements from schema
- Attribute completions show required vs optional
- Hover shows schema documentation and type constraints
- Validation errors include schema violations, not just well-formedness

**MCP Enhancements:**
- New tool: `xml_validate_schema` with schema path parameter
- Enhanced `xml_get_structure` to include schema type information
- Schema-aware query suggestions

**Architecture:**
- Add XSD parser library (research: xsd-parser, libxml2-rs, or quick-xml-based)
- Schema registry with file watching and cache invalidation
- Workspace schema indexing on startup
- Thread-safe schema access for LSP document lifecycle

**Testing:**
- Unit tests for XSD parsing (20+ tests)
- LSP integration tests with schema-aware completions (15+ tests)
- MCP integration tests for schema validation (5+ tests)
- Performance tests for large schemas (XSD >100KB)

**Performance Targets:**
- Schema parse: <100ms for typical XSDs
- Schema cache lookup: <1ms
- Schema-aware completions: <200ms (same as basic completions)

---

## Future Versions

### v0.3.0 - Advanced LSP Features (Planned)

**Focus:** Enhanced navigation and refactoring

**Features:**
- Go to definition (schema elements)
- Find references (all uses of element type)
- Rename support (elements, attributes)
- Code actions (quick fixes, refactorings)
- DTD and RelaxNG validation
- Incremental document sync
- Multi-file workspace support

**Technical:**
- Cross-file reference indexing
- Symbol resolution across workspace
- Rename refactoring engine
- Code action providers

### v0.4.0 - XSLT & Transformations (Planned)

**Focus:** XSLT transformations and XML manipulation

**CLI Features:**
- `xml transform` - Apply XSLT stylesheets
- `xml to-json` - XML to JSON conversion
- `xml from-json` - JSON to XML conversion
- `xml to-yaml` - XML to YAML conversion
- `xml to-csv` - Extract table data to CSV
- `xml set` - Set element/attribute values
- `xml insert` - Insert new elements
- `xml delete` - Delete nodes

**LSP Features:**
- XSLT syntax highlighting (separate LSP)
- XSLT validation
- XSLT completion

**Technical:**
- XSLT 1.0 engine (via xrust or similar)
- Mutable DOM support (xmltree)
- Backup creation before edits
- Format conversion libraries

### v0.5.0 - XPath 2.0+ (Planned)

**Focus:** Advanced XPath support

**Features:**
- XPath 2.0 evaluation
- XPath 3.0 evaluation (if library available)
- Enhanced query performance
- XPath completion in LSP
- XPath validation in LSP

**Technical:**
- XPath 2.0+ library (TBD)
- Backward compatible with 1.0
- Enhanced type system

### v1.0.0 - Production Release (Planned)

**Focus:** Production readiness and stability

**Goals:**
- Full test coverage (>90%)
- Comprehensive documentation
- Performance optimization
- Security audit
- Production deployment guide
- Publish to crates.io

**Quality:**
- Zero known bugs
- Extensive real-world testing
- Benchmark suite
- Memory leak testing
- Fuzz testing
- Cross-platform validation (Linux, macOS, Windows)

**Documentation:**
- User guide
- Developer guide
- Architecture documentation
- API reference
- Tutorial series
- Video tutorials

**Infrastructure:**
- CI/CD pipeline
- Release automation
- Changelog generation
- Version management
- Binary distribution

---

## Feature Matrix

| Feature | v0.1.0 | v0.2.0 | v0.2.1 | v0.3.0 | v0.4.0 | v0.5.0 | v1.0.0 |
|---------|--------|--------|--------|--------|--------|--------|--------|
| **CLI Mode** |
| XML viewing | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| XPath 1.0 query | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| XPath 2.0+ query | ❌ | ❌ | ❌ | ❌ | ❌ | 🔜 | ✅ |
| XML formatting | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Well-formedness validation | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Schema validation | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| XSLT transformations | ❌ | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ |
| Format conversions | ❌ | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ |
| XML editing | ❌ | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ |
| **LSP Mode** |
| Server lifecycle | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Real-time validation | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Document formatting | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Document symbols | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Folding ranges | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Hover information | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Basic completions | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Schema-aware completions | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| Go to definition | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| Find references | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| Rename support | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| **MCP Mode** |
| Server implementation | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Query tool | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Validation tool | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Format tool | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Structure tool | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Schema validation tool | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| Transformation tool | ❌ | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ |
| Conversion tools | ❌ | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ |

Legend: ✅ Complete | 🔜 Planned for this version | ❌ Not in this version

---

## Development Principles

All versions adhere to **Constitution v1.1.0**:

1. **Memory Safety First** - Zero unsafe code, enforced via `#![forbid(unsafe_code)]`
2. **Performance Through Specialization** - Streaming vs tree parsing as needed
3. **Standards Compliance** - XML 1.0/1.1, XPath 1.0+, LSP 3.17, MCP spec
4. **Three-Mode Integration** - CLI, LSP, MCP share infrastructure
5. **Test-Driven Development** - >3 tests per feature, actual output verification
6. **Progressive Enhancement** - Each version builds on previous foundations
7. **Documentation as Code** - Comprehensive rustdoc, examples, guides

---

## Timeline Estimates

| Version | Duration | Target Date |
|---------|----------|-------------|
| v0.1.0 | 2 weeks | ✅ 2025-11-16 |
| v0.2.0 | 1 day | ✅ 2025-11-17 |
| v0.2.1 | 2-3 weeks | TBD (in planning) |
| v0.3.0 | 3 weeks | TBD |
| v0.4.0 | 4 weeks | TBD |
| v0.5.0 | 3 weeks | TBD |
| v1.0.0 | 4 weeks | TBD |

**Total to v1.0.0:** ~18-21 weeks from start (ahead of original estimate)

---

## Dependencies Evolution

### Current (v0.1.0)
```toml
quick-xml = "0.36"
roxmltree = "0.21"
sxd-xpath = "0.4"
clap = "4.5"
colored = "2.0"
```

### v0.2.0 Additions (Released)
```toml
tower-lsp = "0.20"      # LSP server framework
tokio = "1.35"          # Async runtime
serde = "1.0"           # Serialization
serde_json = "1.0"      # JSON for MCP protocol
async-trait = "0.1"     # Async traits
dashmap = "5.5"         # Concurrent document storage
```

### v0.2.1 Additions
```toml
xsd-parser = "0.6"  # Or libxml2 bindings
```

### v0.4.0 Additions
```toml
xrust = "0.x"       # XSLT 1.0 support
xmltree = "0.x"     # Mutable DOM
```

---

## Success Metrics

### v0.1.0 Metrics ✅
- 27/27 tasks complete
- 99/99 tests passing
- All performance targets exceeded
- Zero unsafe code
- Production documentation

### v0.2.0 Metrics ✅
- 54 LSP tasks + 4 MCP tools + 1 MCP prompt complete
- 54 LSP unit tests + 9 MCP integration tests passing
- All performance targets met (LSP <1s startup, <500ms validation)
- Works in 3 editors (VSCode, Neovim, Emacs)
- Claude Desktop integration working
- Zero crashes
- CONSTITUTION.md created with 7 principles

### v1.0.0 Targets
- >90% code coverage
- <10ms average query time
- <100MB memory usage
- >1000 GitHub stars
- Published to crates.io
- Used in production by 10+ companies

---

## Community & Contribution

### Current Status
- Open source (MIT/Apache-2.0 dual license)
- Solo development (Claude Code AI Assistant)
- No external contributors yet

### Future Plans
- GitHub repository public
- Contribution guidelines
- Code of conduct
- Issue templates
- PR review process
- Community Discord/chat
- Monthly releases
- Changelog maintenance

---

## References

- **Specifications:** [specs/](./specs/)
- **Documentation:** [README.md](./README.md), [CLAUDE.md](./CLAUDE.md)
- **Constitution:** Constitution v1.1.0
- **Release Notes:** [v0.1.0_RELEASE_NOTES.md](./v0.1.0_RELEASE_NOTES.md)

---

**Last Updated:** 2025-11-17
**Current Focus:** v0.2.1 Schema Support planning
**Next Milestone:** Begin v0.2.1 implementation
