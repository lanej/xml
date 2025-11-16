# Implementation Plan: LSP Server v0.2.0

**Feature:** Language Server Protocol support for XML editing
**Spec:** [lsp-server-v0.2.0.md](./lsp-server-v0.2.0.md)
**Testing:** [lsp-testing-strategy.md](./lsp-testing-strategy.md)
**Target Version:** 0.2.0
**Estimated Duration:** 3-4 weeks

---

## Implementation Phases

### Phase 0: Foundation (Week 1, Days 1-2)

**Goal:** Set up LSP infrastructure and dependencies

**Tasks:**
1. Add LSP dependencies to Cargo.toml (tower-lsp, tokio, serde, async-trait)
2. Create module structure (src/lsp/)
3. Set up basic LSP server skeleton with tower-lsp
4. Implement server lifecycle (initialize, shutdown, exit)
5. Add `xml lsp` CLI command
6. Create test infrastructure (plenary.nvim setup, Makefile targets)

**Deliverables:**
- LSP server starts and responds to initialize
- Basic test harness working
- Can start server via `xml lsp --stdio`

**Tests:**
- Server lifecycle test (start/stop/init)
- Basic protocol compliance test

### Phase 1: Document Management (Week 1, Days 3-5)

**Goal:** Implement document synchronization and basic validation

**Tasks:**
1. Implement document manager (concurrent HashMap for open docs)
2. Handle textDocument/didOpen, didChange, didSave, didClose
3. Implement debounced parsing (500ms delay)
4. Add well-formedness validation using quick-xml
5. Publish diagnostics on document change
6. Convert quick-xml errors to LSP Diagnostics

**Deliverables:**
- Documents are tracked in memory
- Validation errors appear in editor
- Diagnostics update on typing (debounced)

**Tests:**
- Document open/close lifecycle
- Validation of valid XML (no errors)
- Validation of malformed XML (errors reported)
- Incremental changes (didChange)
- Debouncing (multiple changes within 500ms)

### Phase 2: Formatting (Week 2, Days 1-2)

**Goal:** Implement document formatting

**Tasks:**
1. Implement textDocument/formatting handler
2. Reuse format logic from v0.1.0 CLI
3. Convert formatted output to text edits
4. Support configuration (indentSize, useTabs)
5. Add format-on-save support

**Deliverables:**
- Format document command works
- Respects configuration settings
- Fast (<100ms for 1MB files)

**Tests:**
- Format unformatted XML
- Format with custom indentation
- Format preserves CDATA/comments
- Format configuration options

### Phase 3: Symbols & Navigation (Week 2, Days 3-5)

**Goal:** Implement document outline and navigation

**Tasks:**
1. Implement textDocument/documentSymbol
2. Build hierarchical symbol tree from roxmltree
3. Implement textDocument/foldingRange
4. Calculate folding ranges for elements
5. Add breadcrumb support (symbols)

**Deliverables:**
- Document outline view shows XML structure
- Code folding works for elements
- Breadcrumbs show current location

**Tests:**
- Symbol hierarchy for nested XML
- Symbol names include attributes
- Folding ranges for elements
- Folding ranges for comments

### Phase 4: Hover Information (Week 3, Days 1-2)

**Goal:** Implement hover provider

**Tasks:**
1. Implement textDocument/hover handler
2. Detect element/attribute under cursor
3. Format hover content as Markdown
4. Show element path and attributes
5. Add namespace information

**Deliverables:**
- Hover shows element details
- Fast (<200ms response)
- Markdown formatted content

**Tests:**
- Hover over element (shows name, path)
- Hover over attribute (shows name, value)
- Hover with namespaces
- Hover performance (<200ms)

### Phase 5: Completion (Week 3, Days 3-5)

**Goal:** Implement basic completions (schema-aware deferred)

**Tasks:**
1. Implement textDocument/completion handler
2. Detect completion context (element vs attribute)
3. Provide closing tag completions
4. Suggest elements from current document
5. Suggest attributes for current element (document-based)

**Deliverables:**
- Auto-close tags
- Element suggestions based on document
- Attribute suggestions

**Tests:**
- Completion triggers on `<`
- Closing tag suggestions
- Element name completion
- Attribute name completion

### Phase 6: Configuration & Polish (Week 4, Days 1-2)

**Goal:** Configuration system and error handling

**Tasks:**
1. Implement workspace/didChangeConfiguration
2. Add configuration schema (validation, format, completion settings)
3. Support runtime configuration changes
4. Improve error messages and logging
5. Add trace/verbose logging modes

**Deliverables:**
- Configuration working
- Settings can be changed at runtime
- Good error messages

**Tests:**
- Configuration loading
- Configuration changes
- Settings validation

### Phase 7: Testing & Documentation (Week 4, Days 3-5)

**Goal:** Complete test coverage and documentation

**Tasks:**
1. Write comprehensive Neovim integration tests
2. Achieve >80% code coverage for LSP module
3. Performance benchmarks (startup, validation, completion)
4. Update README with LSP usage
5. Create VSCode extension example
6. Write troubleshooting guide

**Deliverables:**
- 35+ Neovim integration tests passing
- Complete documentation
- Editor setup guides
- Performance validated

**Tests:**
- All LSP features tested via Neovim
- Performance benchmarks meet targets
- Manual testing in VSCode, Neovim

---

## Deferred to Future Versions

### v0.2.1 - Schema Support
- XSD parsing and validation
- Schema-aware completions
- Schema discovery (workspace, schemaLocation)
- Schema cache management

### v0.3.0 - Advanced Features
- Go to definition (schema elements)
- Find references
- Rename support
- Code actions
- DTD/RelaxNG validation

---

## Dependencies & Libraries

### New Dependencies

```toml
[dependencies.lsp]
tower-lsp = "0.20"
tokio = { version = "1.35", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
async-trait = "0.1"
dashmap = "5.5"  # Concurrent HashMap for document storage

[dev-dependencies.lsp]
lsp-types = "0.95"
```

### Reused from v0.1.0
- quick-xml (validation)
- roxmltree (symbols, tree operations)
- clap (CLI integration)
- colored (logging)

---

## Module Structure

```
src/
├── lsp/
│   ├── mod.rs                   # LSP module root
│   ├── server.rs                # Main LSP backend (tower-lsp)
│   ├── handlers/
│   │   ├── mod.rs
│   │   ├── lifecycle.rs         # initialize, shutdown, exit
│   │   ├── text_sync.rs         # didOpen, didChange, didSave, didClose
│   │   ├── diagnostics.rs       # Validation and diagnostic publishing
│   │   ├── formatting.rs        # Document formatting
│   │   ├── symbols.rs           # Document symbols
│   │   ├── folding.rs           # Folding ranges
│   │   ├── hover.rs             # Hover provider
│   │   └── completion.rs        # Completion provider
│   ├── document.rs              # Document state manager
│   ├── config.rs                # Configuration management
│   └── utils.rs                 # Position conversion, helpers
├── cli/commands/
│   └── lsp.rs                   # `xml lsp` command
```

---

## Testing Strategy

### Unit Tests (~20 tests)
- Document manager (add, remove, get)
- Position conversion utilities
- Configuration parsing
- Debounce logic

### Integration Tests (~35 tests via Neovim)
- Server lifecycle (2 tests)
- Document sync (3 tests)
- Validation (5 tests)
- Formatting (5 tests)
- Symbols (3 tests)
- Folding (2 tests)
- Hover (5 tests)
- Completion (10 tests)

### Performance Benchmarks (5 benchmarks)
- Server startup time
- Validation latency (1MB, 10MB)
- Completion response time
- Format response time
- Hover response time

**Total:** 60+ tests

---

## Risk Mitigation

### Risk 1: Async Complexity
**Mitigation:** Use tokio runtime consistently, avoid blocking operations

### Risk 2: Debouncing Edge Cases
**Mitigation:** Thorough testing of rapid edits, cancellation

### Risk 3: Memory Leaks (Document Storage)
**Mitigation:** Proper cleanup on didClose, monitor memory in tests

### Risk 4: Position Conversion
**Mitigation:** Use tower-lsp utilities, test UTF-8/UTF-16 handling

### Risk 5: Performance Degradation
**Mitigation:** Continuous benchmarking, optimize hot paths

---

## Success Criteria

1. ✅ Server starts in <1 second
2. ✅ All Neovim integration tests passing
3. ✅ Validation <500ms for 1MB files
4. ✅ Formatting <100ms for 1MB files
5. ✅ Hover/completion <200ms response
6. ✅ Works in VSCode, Neovim, Emacs
7. ✅ >80% code coverage for LSP module
8. ✅ Zero crashes in normal operation
9. ✅ Configuration system working
10. ✅ Documentation complete

---

## Timeline

| Week | Phase | Deliverable |
|------|-------|-------------|
| 1.1-1.2 | Phase 0 | Foundation & test setup |
| 1.3-1.5 | Phase 1 | Document sync & validation |
| 2.1-2.2 | Phase 2 | Formatting |
| 2.3-2.5 | Phase 3 | Symbols & navigation |
| 3.1-3.2 | Phase 4 | Hover |
| 3.3-3.5 | Phase 5 | Completion |
| 4.1-4.2 | Phase 6 | Config & polish |
| 4.3-4.5 | Phase 7 | Testing & docs |

**Total:** 4 weeks to v0.2.0 release

---

## References

- **Specification:** [lsp-server-v0.2.0.md](./lsp-server-v0.2.0.md)
- **Testing Strategy:** [lsp-testing-strategy.md](./lsp-testing-strategy.md)
- **Constitution:** Constitution v1.1.0 (zero unsafe code, TDD)
- **LSP Spec:** [LSP 3.17](https://microsoft.github.io/language-server-protocol/)
- **tower-lsp:** [Documentation](https://docs.rs/tower-lsp/)
