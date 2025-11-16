# Implementation Tasks: LSP Server v0.2.0

**Based on:** [lsp-server-v0.2.0-plan.md](./lsp-server-v0.2.0-plan.md)
**Sprint:** v0.2.0 LSP Implementation
**Constitution:** v1.1.0

---

## Phase 0: Foundation (Week 1, Days 1-2)

### Setup Tasks

- [ ] **[SAFE]** TASK-001: Add LSP dependencies to Cargo.toml
  - **Files:** `Cargo.toml`
  - **Effort:** 1 hour
  - **Dependencies:** None
  - **Acceptance:** tower-lsp, tokio, serde, serde_json, async-trait, dashmap added

- [ ] **[SAFE]** TASK-002: Create LSP module structure
  - **Files:** `src/lsp/mod.rs`, `src/lsp/server.rs`, `src/lsp/handlers/mod.rs`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-001
  - **Acceptance:** Module hierarchy exists, compiles with empty stubs

- [ ] **[SAFE]** TASK-003: Implement basic LSP server skeleton
  - **Files:** `src/lsp/server.rs`
  - **Effort:** 4 hours
  - **Dependencies:** TASK-002
  - **Acceptance:** Server struct implements LanguageServer trait, initialize/shutdown stubs

- [ ] **[INTG]** TASK-004: Add `xml lsp` CLI command
  - **Files:** `src/cli/commands/lsp.rs`, `src/cli/commands/mod.rs`, `src/cli/args.rs`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-003
  - **Acceptance:** `xml lsp --stdio` starts server, accepts LSP protocol

- [ ] **[TEST]** TASK-005: Set up Neovim test infrastructure
  - **Files:** `tests/nvim/minimal_init.lua`, `Makefile`
  - **Effort:** 3 hours
  - **Dependencies:** None (parallel)
  - **Acceptance:** `make test-lsp-deps` clones plenary, basic harness works

- [ ] **[TEST]** TASK-006: Write server lifecycle test
  - **Files:** `tests/nvim/lifecycle_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-004, TASK-005
  - **Acceptance:** Test starts server, verifies initialization, stops cleanly

---

## Phase 1: Document Management (Week 1, Days 3-5)

### Core Implementation

- [ ] **[SAFE]** TASK-007: Implement document manager
  - **Files:** `src/lsp/document.rs`
  - **Effort:** 4 hours
  - **Dependencies:** TASK-003
  - **Acceptance:** DashMap-based storage, add/get/remove methods, thread-safe

- [ ] **[INTG]** TASK-008: Implement textDocument/didOpen handler
  - **Files:** `src/lsp/handlers/text_sync.rs`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-007
  - **Acceptance:** Stores document in manager, triggers initial parse

- [ ] **[INTG]** TASK-009: Implement textDocument/didChange handler
  - **Files:** `src/lsp/handlers/text_sync.rs`
  - **Effort:** 4 hours
  - **Dependencies:** TASK-008
  - **Acceptance:** Updates document content, full sync working, debounced parse

- [ ] **[INTG]** TASK-010: Implement didSave and didClose handlers
  - **Files:** `src/lsp/handlers/text_sync.rs`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-009
  - **Acceptance:** didSave triggers revalidation, didClose removes from manager

- [ ] **[SPEC]** TASK-011: Implement well-formedness validation
  - **Files:** `src/lsp/handlers/diagnostics.rs`
  - **Effort:** 5 hours
  - **Dependencies:** TASK-009
  - **Acceptance:** Uses quick-xml, converts errors to LSP Diagnostics, publishes

- [ ] **[PERF]** TASK-012: Add debounced parsing
  - **Files:** `src/lsp/document.rs`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-009
  - **Acceptance:** Parsing debounced 500ms, cancellable, no excessive work

### Integration Tests

- [ ] **[TEST]** TASK-013: Test document lifecycle
  - **Files:** `tests/nvim/text_sync_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-010
  - **Acceptance:** Open, change, save, close all tested

- [ ] **[TEST]** TASK-014: Test validation happy path
  - **Files:** `tests/nvim/validation_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-011
  - **Acceptance:** Valid XML shows no diagnostics

- [ ] **[TEST]** TASK-015: Test validation errors
  - **Files:** `tests/nvim/validation_spec.lua`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-011
  - **Acceptance:** Unclosed tags, mismatched tags, invalid chars all detected

---

## Phase 2: Formatting (Week 2, Days 1-2)

### Core Implementation

- [ ] **[INTG]** TASK-016: Implement textDocument/formatting handler
  - **Files:** `src/lsp/handlers/formatting.rs`
  - **Effort:** 4 hours
  - **Dependencies:** TASK-011
  - **Acceptance:** Handler registered, returns text edits

- [ ] **[PERF]** TASK-017: Reuse CLI format logic
  - **Files:** `src/lsp/handlers/formatting.rs`, refactor `src/cli/commands/format.rs`
  - **Effort:** 5 hours
  - **Dependencies:** TASK-016
  - **Acceptance:** Shared format function, returns Vec<TextEdit>, <100ms for 1MB

- [ ] **[INTG]** TASK-018: Add formatting configuration
  - **Files:** `src/lsp/config.rs`, `src/lsp/handlers/formatting.rs`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-017
  - **Acceptance:** Respects indentSize, useTabs from config

### Integration Tests

- [ ] **[TEST]** TASK-019: Test document formatting
  - **Files:** `tests/nvim/formatting_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-017
  - **Acceptance:** Unformatted XML becomes formatted

- [ ] **[TEST]** TASK-020: Test formatting configuration
  - **Files:** `tests/nvim/formatting_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-018
  - **Acceptance:** Custom indent sizes work, tabs vs spaces

---

## Phase 3: Symbols & Navigation (Week 2, Days 3-5)

### Core Implementation

- [ ] **[INTG]** TASK-021: Implement textDocument/documentSymbol
  - **Files:** `src/lsp/handlers/symbols.rs`
  - **Effort:** 6 hours
  - **Dependencies:** TASK-011
  - **Acceptance:** Returns hierarchical symbol tree, uses roxmltree

- [ ] **[SPEC]** TASK-022: Build symbol tree from roxmltree
  - **Files:** `src/lsp/handlers/symbols.rs`
  - **Effort:** 4 hours
  - **Dependencies:** TASK-021
  - **Acceptance:** Elements with attributes in name, correct ranges, nested structure

- [ ] **[INTG]** TASK-023: Implement textDocument/foldingRange
  - **Files:** `src/lsp/handlers/folding.rs`
  - **Effort:** 4 hours
  - **Dependencies:** TASK-021
  - **Acceptance:** Returns folding ranges for elements, supports nesting

### Integration Tests

- [ ] **[TEST]** TASK-024: Test document symbols
  - **Files:** `tests/nvim/symbols_spec.lua`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-022
  - **Acceptance:** Symbols show hierarchy, names include attributes

- [ ] **[TEST]** TASK-025: Test folding ranges
  - **Files:** `tests/nvim/symbols_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-023
  - **Acceptance:** Elements fold correctly, nested folding works

---

## Phase 4: Hover Information (Week 3, Days 1-2)

### Core Implementation

- [ ] **[INTG]** TASK-026: Implement textDocument/hover handler
  - **Files:** `src/lsp/handlers/hover.rs`
  - **Effort:** 5 hours
  - **Dependencies:** TASK-022
  - **Acceptance:** Detects element/attribute under cursor, returns hover content

- [ ] **[SPEC]** TASK-027: Format hover content as Markdown
  - **Files:** `src/lsp/handlers/hover.rs`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-026
  - **Acceptance:** Shows element path, attributes, namespace info in Markdown

- [ ] **[PERF]** TASK-028: Optimize hover performance
  - **Files:** `src/lsp/handlers/hover.rs`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-027
  - **Acceptance:** Hover responds in <200ms

### Integration Tests

- [ ] **[TEST]** TASK-029: Test element hover
  - **Files:** `tests/nvim/hover_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-027
  - **Acceptance:** Hovering element shows name, path, attributes

- [ ] **[TEST]** TASK-030: Test attribute hover
  - **Files:** `tests/nvim/hover_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-027
  - **Acceptance:** Hovering attribute shows name and value

---

## Phase 5: Completion (Week 3, Days 3-5)

### Core Implementation

- [ ] **[INTG]** TASK-031: Implement textDocument/completion handler
  - **Files:** `src/lsp/handlers/completion.rs`
  - **Effort:** 5 hours
  - **Dependencies:** TASK-022
  - **Acceptance:** Detects completion context, returns completion items

- [ ] **[SPEC]** TASK-032: Implement closing tag completions
  - **Files:** `src/lsp/handlers/completion.rs`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-031
  - **Acceptance:** Auto-completes closing tags for open elements

- [ ] **[SPEC]** TASK-033: Implement element name completions
  - **Files:** `src/lsp/handlers/completion.rs`
  - **Effort:** 4 hours
  - **Dependencies:** TASK-032
  - **Acceptance:** Suggests elements from document, triggers on `<`

- [ ] **[SPEC]** TASK-034: Implement attribute completions
  - **Files:** `src/lsp/handlers/completion.rs`
  - **Effort:** 4 hours
  - **Dependencies:** TASK-033
  - **Acceptance:** Suggests attributes for current element

### Integration Tests

- [ ] **[TEST]** TASK-035: Test closing tag completion
  - **Files:** `tests/nvim/completion_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-032
  - **Acceptance:** Opening `<tag>` suggests `</tag>`

- [ ] **[TEST]** TASK-036: Test element completions
  - **Files:** `tests/nvim/completion_spec.lua`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-033
  - **Acceptance:** Typing `<` shows elements from document

- [ ] **[TEST]** TASK-037: Test attribute completions
  - **Files:** `tests/nvim/completion_spec.lua`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-034
  - **Acceptance:** Space after element name shows attributes

---

## Phase 6: Configuration & Polish (Week 4, Days 1-2)

### Core Implementation

- [ ] **[INTG]** TASK-038: Implement workspace/didChangeConfiguration
  - **Files:** `src/lsp/config.rs`, `src/lsp/handlers/lifecycle.rs`
  - **Effort:** 4 hours
  - **Dependencies:** TASK-018
  - **Acceptance:** Configuration updates at runtime, validates settings

- [ ] **[SAFE]** TASK-039: Add configuration schema
  - **Files:** `src/lsp/config.rs`
  - **Effort:** 3 hours
  - **Dependencies:** TASK-038
  - **Acceptance:** All settings documented, defaults, validation

- [ ] **[DOCS]** TASK-040: Improve error messages
  - **Files:** All handlers
  - **Effort:** 3 hours
  - **Dependencies:** All prior tasks
  - **Acceptance:** Clear error messages, actionable suggestions

- [ ] **[DOCS]** TASK-041: Add trace/verbose logging
  - **Files:** `src/lsp/server.rs`, all handlers
  - **Effort:** 2 hours
  - **Dependencies:** TASK-003
  - **Acceptance:** DEBUG/TRACE levels log LSP messages, configurable

### Integration Tests

- [ ] **[TEST]** TASK-042: Test configuration loading
  - **Files:** `tests/nvim/config_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-039
  - **Acceptance:** Settings loaded on init

- [ ] **[TEST]** TASK-043: Test configuration changes
  - **Files:** `tests/nvim/config_spec.lua`
  - **Effort:** 2 hours
  - **Dependencies:** TASK-038
  - **Acceptance:** Runtime config changes applied

---

## Phase 7: Testing & Documentation (Week 4, Days 3-5)

### Testing

- [ ] **[TEST]** TASK-044: Complete Neovim integration tests
  - **Files:** All `tests/nvim/*.lua`
  - **Effort:** 6 hours
  - **Dependencies:** All implementation tasks
  - **Acceptance:** 35+ tests covering all LSP features

- [ ] **[TEST]** TASK-045: Add unit tests for helpers
  - **Files:** `src/lsp/document.rs`, `src/lsp/utils.rs`, `src/lsp/config.rs`
  - **Effort:** 4 hours
  - **Dependencies:** All implementation tasks
  - **Acceptance:** 20+ unit tests, >80% coverage for LSP module

- [ ] **[PERF]** TASK-046: Create performance benchmarks
  - **Files:** `benches/lsp_benchmarks.rs`
  - **Effort:** 4 hours
  - **Dependencies:** All implementation tasks
  - **Acceptance:** Startup, validation, completion, formatting benchmarks

- [ ] **[PERF]** TASK-047: Run benchmarks and validate targets
  - **Files:** N/A
  - **Effort:** 2 hours
  - **Dependencies:** TASK-046
  - **Acceptance:** All performance targets met (<1s startup, etc.)

### Documentation

- [ ] **[DOCS]** TASK-048: Update README with LSP usage
  - **Files:** `README.md`
  - **Effort:** 3 hours
  - **Dependencies:** All implementation tasks
  - **Acceptance:** LSP section with setup for VSCode, Neovim, Emacs

- [ ] **[DOCS]** TASK-049: Create VSCode extension example
  - **Files:** `examples/vscode-xml/`
  - **Effort:** 4 hours
  - **Dependencies:** All implementation tasks
  - **Acceptance:** Minimal VSCode extension using xml LSP server

- [ ] **[DOCS]** TASK-050: Write troubleshooting guide
  - **Files:** `docs/lsp-troubleshooting.md`
  - **Effort:** 2 hours
  - **Dependencies:** All implementation tasks
  - **Acceptance:** Common issues, LSP log access, debugging tips

- [ ] **[DOCS]** TASK-051: Add rustdoc comments to LSP module
  - **Files:** All `src/lsp/*.rs`
  - **Effort:** 3 hours
  - **Dependencies:** All implementation tasks
  - **Acceptance:** All public APIs documented with examples

### Manual Testing

- [ ] **[TEST]** TASK-052: Manual testing in VSCode
  - **Files:** N/A
  - **Effort:** 2 hours
  - **Dependencies:** TASK-049
  - **Acceptance:** All features work in VSCode

- [ ] **[TEST]** TASK-053: Manual testing in Neovim
  - **Files:** `.nvim-test/`
  - **Effort:** 2 hours
  - **Dependencies:** All implementation tasks
  - **Acceptance:** All features work in Neovim with vim-lsp

- [ ] **[TEST]** TASK-054: Manual testing in Emacs
  - **Files:** N/A
  - **Effort:** 2 hours
  - **Dependencies:** All implementation tasks
  - **Acceptance:** All features work in Emacs lsp-mode

---

## Final Validation Checklist

Before marking v0.2.0 complete, verify:

- [ ] All 54 tasks completed
- [ ] All tests passing (unit + integration + manual)
- [ ] All benchmarks passing and targets met
- [ ] No clippy warnings
- [ ] Code formatted
- [ ] Documentation complete
- [ ] Constitution compliance verified
- [ ] LSP 3.17 compliance verified
- [ ] Works in VSCode, Neovim, Emacs
- [ ] Zero crashes in normal operation
- [ ] Memory usage acceptable (<100MB)

---

## Task Execution Summary

**Total Tasks:** 54
**Estimated Effort:** 3-4 weeks

**Breakdown by Phase:**
- Phase 0 (Foundation): 6 tasks
- Phase 1 (Document Management): 9 tasks
- Phase 2 (Formatting): 5 tasks
- Phase 3 (Symbols): 5 tasks
- Phase 4 (Hover): 5 tasks
- Phase 5 (Completion): 7 tasks
- Phase 6 (Configuration): 6 tasks
- Phase 7 (Testing & Docs): 11 tasks

**Critical Path:**
1. Foundation (TASK-001 → TASK-006)
2. Document sync (TASK-007 → TASK-015)
3. Formatting (TASK-016 → TASK-020)
4. Symbols (TASK-021 → TASK-025)
5. Hover (TASK-026 → TASK-030)
6. Completion (TASK-031 → TASK-037)
7. Config (TASK-038 → TASK-043)
8. Testing & Docs (TASK-044 → TASK-054)

---

## References

- **Plan:** [lsp-server-v0.2.0-plan.md](./lsp-server-v0.2.0-plan.md)
- **Specification:** [lsp-server-v0.2.0.md](./lsp-server-v0.2.0.md)
- **Testing Strategy:** [lsp-testing-strategy.md](./lsp-testing-strategy.md)
- **Constitution:** Constitution v1.1.0
