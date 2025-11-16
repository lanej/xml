# XML CLI Tool - Roadmap

**Current Version:** 0.1.0 (Released)
**Next Version:** 0.2.0 (In Planning)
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

---

## Current Development

### v0.2.0 - LSP Server 📋 (In Planning)

**Status:** Specification Complete, Planning Complete
**Target:** 3-4 weeks from start
**Focus:** Language Server Protocol for IDE integration

**Features:**
- Real-time XML validation with diagnostics
- Document formatting (reuses v0.1.0 formatter)
- Document symbols and outline view
- Folding ranges for code folding
- Hover information for elements/attributes
- Basic completions (closing tags, elements, attributes)
- Configuration system with runtime updates

**Architecture:**
- Built on tower-lsp (LSP 3.17 compliant)
- Async/await with tokio runtime
- Reuses quick-xml and roxmltree from v0.1.0
- Concurrent document management with DashMap
- Debounced parsing (500ms) for performance

**Testing:**
- 35+ Neovim integration tests (plenary.nvim)
- 20+ unit tests
- 5 performance benchmarks
- Manual testing in VSCode, Neovim, Emacs

**Performance Targets:**
- Startup: <1 second
- Validation: <500ms for 1MB files
- Completions: <200ms response time
- Hover: <200ms response time
- Memory: <100MB for typical workspace

**Documentation:**
- [Specification](specs/lsp-server-v0.2.0.md) - 1,020 lines
- [Testing Strategy](specs/lsp-testing-strategy.md) - 640 lines
- [Implementation Plan](specs/lsp-server-v0.2.0-plan.md)
- [Task Breakdown](specs/lsp-server-v0.2.0-tasks.md) - 54 tasks

**Deferred to v0.2.1:**
- Schema-aware completions (XSD/DTD/RelaxNG)
- Schema validation
- Schema discovery and caching

---

## Future Versions

### v0.2.1 - Schema Support (Planned)

**Focus:** XSD schema integration for enhanced LSP features

**Features:**
- XSD schema parsing and validation
- Schema-aware element completions
- Schema-aware attribute completions
- Enumeration value suggestions
- Schema documentation in hover
- Schema discovery (workspace, schemaLocation)
- Schema cache management

**Technical:**
- Add xsd-parser or libxml2 bindings
- Schema registry with caching
- Workspace schema indexing

**Benefits:**
- More accurate completions
- Schema-based validation
- Better documentation on hover

### v0.3.0 - MCP Server (Planned)

**Focus:** Model Context Protocol for AI assistant integration

**Features:**
- MCP server implementation
- XML query tool (XPath)
- XML validation tool
- XML transformation tool (XSLT 1.0)
- Format conversion tools (XML↔JSON, XML↔YAML, XML↔CSV)
- Schema validation tool
- Document generation tool

**Architecture:**
- MCP protocol server (stdio transport)
- Reuses XML infrastructure from v0.1.0 and v0.2.0
- Tool-based interface for AI assistants
- Shared configuration with CLI and LSP

**Use Cases:**
- AI-assisted XML editing
- Automated XML transformations
- Data extraction and conversion
- Schema-based document generation

### v0.4.0 - Advanced LSP Features (Planned)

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

### v0.5.0 - XSLT & Transformations (Planned)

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

### v0.6.0 - XPath 2.0+ (Planned)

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

| Feature | v0.1.0 | v0.2.0 | v0.3.0 | v0.4.0 | v0.5.0 | v1.0.0 |
|---------|--------|--------|--------|--------|--------|--------|
| **CLI Mode** |
| XML viewing | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| XPath 1.0 query | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| XPath 2.0+ query | ❌ | ❌ | ❌ | ❌ | 🔜 | ✅ |
| XML formatting | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Well-formedness validation | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Schema validation | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| XSLT transformations | ❌ | ❌ | ❌ | ❌ | 🔜 | ✅ |
| Format conversions | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| XML editing | ❌ | ❌ | ❌ | ❌ | 🔜 | ✅ |
| **LSP Mode** |
| Server lifecycle | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| Real-time validation | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| Document formatting | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| Document symbols | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| Folding ranges | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| Hover information | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| Basic completions | ❌ | 🔜 | ✅ | ✅ | ✅ | ✅ |
| Schema-aware completions | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| Go to definition | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ |
| Find references | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ |
| Rename support | ❌ | ❌ | ❌ | 🔜 | ✅ | ✅ |
| **MCP Mode** |
| Server implementation | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| Query tool | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| Validation tool | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| Transformation tool | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |
| Conversion tools | ❌ | ❌ | 🔜 | ✅ | ✅ | ✅ |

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
| v0.2.0 | 3-4 weeks | TBD (in planning) |
| v0.2.1 | 2 weeks | TBD |
| v0.3.0 | 4 weeks | TBD |
| v0.4.0 | 3 weeks | TBD |
| v0.5.0 | 4 weeks | TBD |
| v1.0.0 | 4 weeks | TBD |

**Total to v1.0.0:** ~20-24 weeks from start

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

### v0.2.0 Additions
```toml
tower-lsp = "0.20"
tokio = "1.35"
serde = "1.0"
serde_json = "1.0"
async-trait = "0.1"
dashmap = "5.5"
```

### v0.2.1 Additions
```toml
xsd-parser = "0.6"  # Or libxml2 bindings
```

### v0.5.0 Additions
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

### v0.2.0 Targets
- 54/54 tasks complete
- 55+ tests passing (35 integration + 20 unit)
- All performance targets met
- Works in 3 editors (VSCode, Neovim, Emacs)
- Zero crashes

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

**Last Updated:** 2025-11-16
**Current Focus:** v0.2.0 LSP Server planning
**Next Milestone:** Begin v0.2.0 implementation
