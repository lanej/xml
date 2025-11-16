# XML Tool Development Constitution

**Version:** 1.1.0
**Status:** Active
**Last Updated:** 2025-11-16

## Purpose

This constitution defines the core principles and standards governing the development of the XML tool project. All code, features, and architectural decisions must adhere to these principles.

---

## Core Principles

### Principle 1: Memory Safety First

**Zero unsafe code in the entire codebase.**

- All modules must include `#![forbid(unsafe_code)]`
- Rely on Rust's type system and safe abstractions
- Memory safety is non-negotiable and cannot be traded for performance

**Enforcement:**
- Compile-time check via `#![forbid(unsafe_code)]`
- Manual code review for safety patterns

---

### Principle 2: Performance Through Specialization

**Use the right tool for each job.**

- **Streaming operations** (view, format, validate): Use quick-xml for constant memory usage
- **Tree-based operations** (XPath queries): Use roxmltree for random access
- No single parser for everything

**Performance Targets:**
- Parse 10MB XML: <100ms
- XPath query on 1MB: <200ms
- Format 5MB XML: <150ms
- Validate 10MB XML: <100ms

**Enforcement:**
- Benchmarks for all performance-critical operations
- Performance regression tests in CI

---

### Principle 3: Standards Compliance

**Strict adherence to established standards.**

- **XML:** XML 1.0/1.1 specification
- **XPath:** XPath 1.0+ specification
- **LSP:** Language Server Protocol 3.17
- **MCP:** Model Context Protocol specification
- **JSON-RPC:** JSON-RPC 2.0 for protocol communication

**Enforcement:**
- Integration tests against standard test suites
- Protocol conformance validation

---

### Principle 4: Three-Mode Integration

**CLI, LSP, and MCP modes must share infrastructure and maintain feature parity.**

#### Feature Parity Requirement

When a feature is implemented in one mode, it must be available in all applicable modes:

| Feature | CLI | LSP | MCP | Notes |
|---------|-----|-----|-----|-------|
| View/Display | ✅ | ✅ | ❌ | LSP: syntax highlighting, MCP: not applicable |
| Validate | ✅ | ✅ | ✅ | All modes support validation |
| Format | ✅ | ✅ | ✅ | All modes support formatting |
| XPath Query | ✅ | ✅ | ✅ | All modes support queries |
| Structure Analysis | ❌ | ✅ | ✅ | LSP: document symbols, MCP: xml_get_structure |

#### CLI/MCP Consistency

**For every CLI command, there must be a corresponding MCP tool:**

1. **xml view** → Not applicable to MCP (display-only)
2. **xml validate** → `xml_validate` MCP tool
3. **xml format** → `xml_format` MCP tool
4. **xml query** → `xml_query` MCP tool
5. **xml completions** → Not applicable to MCP (shell-specific)
6. **xml lsp** → Not applicable to MCP (server command)
7. **xml mcp** → Not applicable to MCP (server command)

**For MCP-only features:**

1. **xml_get_structure** → Provides structured JSON output for AI assistants (LSP uses document symbols for similar purpose)

#### Implementation Requirements

- **Shared Core Logic:** All XML processing logic must be in library modules (src/mcp/tools.rs, src/models/*, src/readers/*)
- **Thin Interfaces:** CLI commands and MCP handlers are thin wrappers around shared logic
- **Consistent Parameters:** Same operations accept same parameters across modes (e.g., indent size, format options)
- **Consistent Output:** Same operations produce semantically equivalent output (format may differ: text vs JSON)

#### Development Workflow

When adding a new feature:

1. **Planning Phase:** Determine which modes need this feature
2. **Implementation Phase:**
   - Implement core logic in library modules
   - Add CLI command if applicable
   - Add MCP tool if applicable
   - Add LSP handler if applicable
3. **Testing Phase:** Test feature in all applicable modes
4. **Documentation Phase:** Document in README, help text, LSP capabilities, and MCP tool descriptions

---

### Principle 5: Test-Driven Development

**Comprehensive testing at all levels.**

- **Minimum 3 integration tests per CLI command**
  - Happy path
  - Error conditions
  - Edge cases
- **Unit tests for all core logic**
- **Actual output verification** (not just exit codes)
- **Performance benchmarks** for critical paths

**Test Coverage Requirements:**
- Integration tests: >90%
- Unit tests: >80%
- All public APIs must have tests

**Enforcement:**
- CI pipeline enforces test pass rate
- Code review checks for test coverage
- Benchmark regressions block merges

---

### Principle 6: Progressive Enhancement

**Each version builds on previous foundations.**

- **No breaking changes** within major versions
- **Backward compatibility** for CLI arguments and output formats
- **Deprecation warnings** before removal
- **Migration guides** for major version changes

**Version Strategy:**
- v0.1.0: Core CLI (✅ Complete)
- v0.2.0: LSP + MCP servers
- v0.3.0: Advanced features
- v1.0.0: Production-ready with stable API

---

### Principle 7: Documentation as Code

**Documentation is a first-class deliverable.**

- **Rustdoc comments** on all public APIs
- **Inline examples** in documentation
- **README** with quickstart and examples
- **CHANGELOG** documenting all changes
- **Architecture documentation** for contributors

**Documentation Requirements:**
- Every public function: Purpose, parameters, return value, examples
- Every module: Overview and usage patterns
- Every CLI command: --help text with examples
- Every MCP tool: Description, inputSchema, examples
- Every LSP feature: Capability description

---

## Compliance Verification

### Code Review Checklist

Before merging any PR, verify:

- [ ] `#![forbid(unsafe_code)]` present in all modules
- [ ] Performance benchmarks run and no regressions
- [ ] Standards compliance verified
- [ ] Feature parity maintained across modes (CLI/LSP/MCP)
- [ ] Minimum test coverage achieved
- [ ] No breaking changes (or properly documented)
- [ ] Rustdoc comments complete
- [ ] CHANGELOG updated

### Automated Checks

CI pipeline must verify:

- [ ] `cargo clippy` passes with zero warnings
- [ ] `cargo test` passes with 100% pass rate
- [ ] `cargo bench` shows no performance regressions
- [ ] `cargo doc` builds without warnings
- [ ] Feature parity test suite passes

---

## Amendment Process

This constitution may be amended through the following process:

1. **Proposal:** Create a GitHub issue documenting proposed change
2. **Discussion:** Community feedback period (minimum 1 week)
3. **Vote:** Project maintainers vote on adoption
4. **Implementation:** Update this document and affected code
5. **Announcement:** Update version number and notify users

**Version History:**
- v1.1.0 (2025-11-16): Added Three-Mode Integration principle, CLI/MCP consistency requirements
- v1.0.0 (2025-11-15): Initial constitution

---

## Authority

This constitution is authoritative for:

- Code architecture and design decisions
- Feature prioritization and roadmap
- Code review standards
- Quality gates for releases

All contributors must read and agree to follow this constitution.
