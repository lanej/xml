# LSP Testing Strategy - Neovim Acceptance Tests

**Based on:** phab project LSP testing approach
**Framework:** plenary.nvim + headless Neovim
**Status:** Recommended for v0.2.0 implementation

---

## Overview

This document describes the LSP acceptance testing strategy for the XML LSP server, based on proven patterns from the phab project. The approach uses headless Neovim with plenary.nvim to run automated integration tests against the real LSP server.

## Why Neovim + Plenary?

### Advantages

1. **Real LSP Client**: Tests use actual Neovim LSP client, not mocks
2. **Deterministic**: Synchronous requests with timeouts for reliable testing
3. **Fast**: Headless mode runs without UI overhead
4. **BDD Style**: describe/it/assert for readable test organization
5. **CI/CD Ready**: Easily integrated into GitHub Actions
6. **Debugging**: Full LSP log access for troubleshooting
7. **Zero Dependencies**: Only needs Neovim + plenary.nvim

### Comparison to Alternatives

| Approach | Pros | Cons |
|----------|------|------|
| **Mock LSP Client** | Fast, isolated | Doesn't test real LSP protocol |
| **VSCode Extension Test** | Tests real VSCode | Complex setup, slow, hard to CI |
| **rust-analyzer tests** | Rust native | Requires writing mock client |
| **Neovim + Plenary** ✅ | Real client, fast, simple | Requires Neovim installed |

---

## Directory Structure

```
xml/
├── tests/
│   ├── nvim/
│   │   ├── README.md                      # Test documentation
│   │   ├── minimal_init.lua               # Headless test config
│   │   ├── validation_spec.lua            # Validation tests
│   │   ├── completion_spec.lua            # Completion tests
│   │   ├── formatting_spec.lua            # Formatting tests
│   │   ├── symbols_spec.lua               # Symbol/navigation tests
│   │   └── hover_spec.lua                 # Hover tests
│   └── fixtures/
│       ├── valid.xml                      # Valid XML for testing
│       ├── invalid-unclosed.xml           # Malformed XML
│       ├── with-schema.xml                # XML with XSD reference
│       └── schema.xsd                     # Sample XSD schema
├── .nvim-test/
│   ├── README.md                          # Manual test harness docs
│   ├── init.lua                           # Interactive test config
│   ├── test.xml                           # Sample XML file
│   └── test.sh                            # Launch script
├── deps/
│   └── plenary.nvim/                      # Auto-cloned test framework
└── Makefile                                # Test automation
```

---

## Test Infrastructure

### 1. Minimal Init (`tests/nvim/minimal_init.lua`)

```lua
-- Minimal init for headless Neovim LSP integration tests

-- Add plenary.nvim to runtime path
vim.opt.rtp:append("deps/plenary.nvim")

-- Disable swap files and backups for tests
vim.opt.swapfile = false
vim.opt.backup = false

-- Set up shorter timeouts for faster tests
vim.opt.updatetime = 100

-- Enable LSP logging for debugging
vim.lsp.set_log_level("WARN")  -- or "DEBUG" for verbose

-- Helper function to wait for LSP client to be ready
_G.wait_for_lsp_client = function(client_id, timeout_ms)
  timeout_ms = timeout_ms or 5000

  local success = vim.wait(timeout_ms, function()
    local client = vim.lsp.get_client_by_id(client_id)
    return client ~= nil and client.initialized
  end, 100)

  return success
end

-- Helper function to get LSP client by name
_G.get_lsp_client_by_name = function(name)
  local clients = vim.lsp.get_clients({ name = name })
  return clients[1]
end

-- Print test execution info
if vim.fn.argc() == 0 then
  print("Running in headless test mode")
  print("LSP log: " .. vim.lsp.get_log_path())
end
```

### 2. Example Test Spec (`tests/nvim/validation_spec.lua`)

```lua
-- LSP validation tests for xml-lsp

local eq = assert.are.same

-- Get absolute path to project root
local project_root = vim.fn.getcwd()
local lsp_binary = project_root .. '/target/debug/xml'

describe("XML LSP server - Validation", function()
  local client_id
  local test_file = project_root .. '/tests/fixtures/valid.xml'

  before_each(function()
    -- Clean up any existing LSP clients
    for _, client in ipairs(vim.lsp.get_clients()) do
      client.stop()
    end
    vim.wait(500, function() return #vim.lsp.get_clients() == 0 end)
  end)

  after_each(function()
    -- Stop client if it exists
    if client_id then
      local client = vim.lsp.get_client_by_id(client_id)
      if client then
        client.stop()
      end
      vim.wait(500, function() return vim.lsp.get_client_by_id(client_id) == nil end)
      client_id = nil
    end
  end)

  describe("server lifecycle", function()
    it("starts successfully", function()
      client_id = vim.lsp.start({
        name = 'xml-lsp',
        cmd = { lsp_binary, 'lsp', '--stdio' },
        root_dir = project_root,
        filetypes = { 'xml' },
      })

      assert.is_not_nil(client_id, "Client ID should not be nil")

      -- Wait for client to initialize
      local initialized = _G.wait_for_lsp_client(client_id, 5000)
      assert.is_true(initialized, "LSP client should initialize within 5 seconds")

      -- Verify client is running
      local client = vim.lsp.get_client_by_id(client_id)
      assert.is_not_nil(client)
      eq('xml-lsp', client.name)
    end)
  end)

  describe("well-formedness validation", function()
    it("validates valid XML without errors", function()
      -- Start LSP client
      client_id = vim.lsp.start({
        name = 'xml-lsp',
        cmd = { lsp_binary, 'lsp', '--stdio' },
        root_dir = project_root,
        filetypes = { 'xml' },
      })

      local initialized = _G.wait_for_lsp_client(client_id, 5000)
      assert.is_true(initialized)

      -- Open valid XML file
      local bufnr = vim.fn.bufadd(test_file)
      vim.fn.bufload(bufnr)

      -- Attach LSP to buffer
      vim.lsp.buf_attach_client(bufnr, client_id)

      -- Wait for diagnostics to be published
      vim.wait(1000, function()
        local diagnostics = vim.diagnostic.get(bufnr)
        return diagnostics ~= nil
      end)

      -- Should have no errors
      local diagnostics = vim.diagnostic.get(bufnr)
      eq(0, #diagnostics, "Valid XML should have no diagnostics")
    end)

    it("reports unclosed tag error", function()
      local invalid_file = project_root .. '/tests/fixtures/invalid-unclosed.xml'

      client_id = vim.lsp.start({
        name = 'xml-lsp',
        cmd = { lsp_binary, 'lsp', '--stdio' },
        root_dir = project_root,
        filetypes = { 'xml' },
      })

      local initialized = _G.wait_for_lsp_client(client_id, 5000)
      assert.is_true(initialized)

      local bufnr = vim.fn.bufadd(invalid_file)
      vim.fn.bufload(bufnr)
      vim.lsp.buf_attach_client(bufnr, client_id)

      -- Wait for diagnostics
      vim.wait(1000, function()
        local diagnostics = vim.diagnostic.get(bufnr)
        return #diagnostics > 0
      end)

      local diagnostics = vim.diagnostic.get(bufnr)
      assert.is_true(#diagnostics > 0, "Should report error for unclosed tag")

      -- Check error contains useful information
      local first_error = diagnostics[1]
      assert.is_not_nil(first_error.lnum, "Error should have line number")
      assert.is_not_nil(first_error.col, "Error should have column number")
      assert.is_not_nil(first_error.message, "Error should have message")
    end)
  end)

  describe("document formatting", function()
    it("formats valid XML", function()
      client_id = vim.lsp.start({
        name = 'xml-lsp',
        cmd = { lsp_binary, 'lsp', '--stdio' },
        root_dir = project_root,
        filetypes = { 'xml' },
      })

      local initialized = _G.wait_for_lsp_client(client_id, 5000)
      assert.is_true(initialized)

      local client = vim.lsp.get_client_by_id(client_id)

      -- Check formatting is supported
      assert.is_not_nil(client.server_capabilities.documentFormattingProvider)

      -- Create buffer with unformatted XML
      local bufnr = vim.api.nvim_create_buf(false, true)
      vim.api.nvim_buf_set_lines(bufnr, 0, -1, false, {
        '<root><child>text</child></root>'
      })

      vim.lsp.buf_attach_client(bufnr, client_id)

      -- Request formatting
      local result = client.request_sync('textDocument/formatting', {
        textDocument = { uri = vim.uri_from_bufnr(bufnr) },
        options = { tabSize = 2, insertSpaces = true }
      }, 5000, bufnr)

      assert.is_nil(result.err, "Formatting should succeed")
      assert.is_not_nil(result.result, "Should return text edits")
      assert.is_true(#result.result > 0, "Should have at least one edit")

      -- Apply edits and verify formatting
      vim.lsp.util.apply_text_edits(result.result, bufnr, client.offset_encoding)
      local lines = vim.api.nvim_buf_get_lines(bufnr, 0, -1, false)

      -- Should be pretty-printed with indentation
      assert.is_true(#lines > 1, "Formatted XML should span multiple lines")
    end)
  end)
end)
```

### 3. Makefile Automation

```makefile
.PHONY: test-lsp test-lsp-deps clean-lsp-deps test-lsp-verbose

# Install plenary.nvim test framework
test-lsp-deps:
	@echo "Installing plenary.nvim test framework..."
	@mkdir -p deps
	@if [ ! -d "deps/plenary.nvim" ]; then \
		git clone --depth 1 https://github.com/nvim-lua/plenary.nvim deps/plenary.nvim; \
	else \
		echo "plenary.nvim already installed"; \
	fi
	@echo "Dependencies installed successfully"

# Build LSP binary before running tests
build-lsp:
	@echo "Building xml LSP binary..."
	@cargo build --quiet --bin xml
	@echo "Build complete"

# Run Neovim LSP integration tests
test-lsp: test-lsp-deps build-lsp
	@echo "Running Neovim LSP integration tests..."
	@echo "========================================"
	@nvim --version | head -3
	@echo ""
	@nvim --headless --noplugin -u tests/nvim/minimal_init.lua \
		-c "lua require('plenary.busted').run('tests/nvim/')" || \
		(echo "" && echo "Tests failed. Check logs at: $$(nvim --headless -c 'lua print(vim.lsp.get_log_path())' -c 'qa' 2>&1 | tail -1)" && exit 1)
	@echo ""
	@echo "All tests passed!"

# Run tests with verbose output
test-lsp-verbose: test-lsp-deps build-lsp
	@echo "Running Neovim LSP integration tests (verbose)..."
	@nvim --headless --noplugin -u tests/nvim/minimal_init.lua -V1 \
		-c "lua vim.lsp.set_log_level('DEBUG')" \
		-c "lua require('plenary.busted').run('tests/nvim/')"

# Clean test dependencies
clean-lsp-deps:
	@echo "Removing test dependencies..."
	@rm -rf deps/plenary.nvim
	@echo "Dependencies removed"
```

---

## Manual Test Harness (`.nvim-test/`)

For interactive testing during development:

### Launch Script (`.nvim-test/test.sh`)

```bash
#!/bin/bash
# Manual test harness for xml-lsp

set -e
cd "$(dirname "$0")/.."

echo "=== XML LSP Manual Test Harness ==="
echo ""

# Build the LSP server
echo "Building xml LSP binary..."
cargo build --quiet
echo "✓ Build complete"
echo ""

# Show LSP binary info
LSP_BIN="./target/debug/xml"
echo "LSP binary: $LSP_BIN lsp --stdio"
echo "Size: $(du -h "$LSP_BIN" | cut -f1)"
echo ""

# Launch Neovim with test config
echo "Launching Neovim with test configuration..."
echo "Test file: .nvim-test/test.xml"
echo ""
echo "=== Test Instructions ==="
echo "1. Edit XML and watch for diagnostics in gutter"
echo "2. Press 'K' to hover over elements"
echo "3. Press '<leader>f' to format document"
echo "4. Press Ctrl+Space for completions (if schema present)"
echo "5. Check :LspInfo to see server status"
echo "6. Check :messages for LSP responses"
echo ""
echo "Press ENTER to launch Neovim..."
read

nvim -u .nvim-test/init.lua .nvim-test/test.xml
```

### Interactive Config (`.nvim-test/init.lua`)

```lua
-- Manual test harness for xml-lsp development
-- Provides immediate visual feedback for testing features

-- LSP binary path
local project_root = vim.fn.getcwd()
local lsp_binary = project_root .. '/target/debug/xml'

-- Set up basic options
vim.opt.number = true
vim.opt.signcolumn = 'yes'
vim.opt.updatetime = 250

-- Enable LSP logging
vim.lsp.set_log_level("DEBUG")

-- Start XML LSP server
local client_id = vim.lsp.start({
  name = 'xml-lsp',
  cmd = { lsp_binary, 'lsp', '--stdio' },
  root_dir = project_root,
  filetypes = { 'xml' },
  settings = {
    xml = {
      validation = { enabled = true },
      format = { indentSize = 2 },
      completion = { enabled = true },
    }
  }
})

-- Print startup info
if client_id then
  print("✓ XML LSP server started (client_id: " .. client_id .. ")")
  print("  Binary: " .. lsp_binary)
  print("  Log: " .. vim.lsp.get_log_path())
else
  print("✗ Failed to start XML LSP server")
  print("  Binary: " .. lsp_binary)
end

-- Keybindings for LSP features
vim.keymap.set('n', 'K', vim.lsp.buf.hover, { buffer = true })
vim.keymap.set('n', 'gd', vim.lsp.buf.definition, { buffer = true })
vim.keymap.set('n', '<leader>f', function()
  vim.lsp.buf.format({ async = false })
  print("Formatted document")
end, { buffer = true })

-- Show diagnostics in floating window
vim.keymap.set('n', '<leader>d', vim.diagnostic.open_float, { buffer = true })

-- Auto-show diagnostics on cursor hold
vim.api.nvim_create_autocmd("CursorHold", {
  buffer = 0,
  callback = function()
    local opts = {
      focusable = false,
      close_events = { "BufLeave", "CursorMoved", "InsertEnter", "FocusLost" },
      border = 'rounded',
      source = 'always',
      prefix = ' ',
    }
    vim.diagnostic.open_float(nil, opts)
  end
})

print("\nKeybindings:")
print("  K - Hover")
print("  gd - Go to definition")
print("  <leader>f - Format document")
print("  <leader>d - Show diagnostics")
print("  :LspInfo - Server status")
```

---

## Test Coverage Matrix

| Feature | Test File | Test Count | Status |
|---------|-----------|------------|--------|
| **Lifecycle** |
| Server start/stop | All specs | 1 per spec | ✅ |
| Initialization | All specs | 1 per spec | ✅ |
| **Validation** |
| Well-formedness | `validation_spec.lua` | 5+ | 📋 |
| Schema (XSD) | `validation_spec.lua` | 3+ | 📋 |
| **Completion** |
| Element names | `completion_spec.lua` | 5+ | 📋 |
| Attributes | `completion_spec.lua` | 3+ | 📋 |
| Values | `completion_spec.lua` | 2+ | 📋 |
| **Formatting** |
| Document format | `formatting_spec.lua` | 3+ | 📋 |
| Range format | `formatting_spec.lua` | 2+ | 📋 |
| **Navigation** |
| Document symbols | `symbols_spec.lua` | 3+ | 📋 |
| Folding ranges | `symbols_spec.lua` | 2+ | 📋 |
| Go to definition | `symbols_spec.lua` | 2+ | 📋 |
| **Hover** |
| Element hover | `hover_spec.lua` | 3+ | 📋 |
| Attribute hover | `hover_spec.lua` | 2+ | 📋 |

**Total Estimated Tests:** 35+ integration tests

---

## Running Tests

### Quick Start

```bash
# One-time setup
make test-lsp-deps

# Run all tests
make test-lsp

# Run with verbose output
make test-lsp-verbose

# Manual testing
./.nvim-test/test.sh
```

### CI/CD Integration

#### GitHub Actions

```yaml
name: LSP Tests

on: [push, pull_request]

jobs:
  lsp-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3

      - name: Setup Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable

      - name: Setup Neovim
        uses: rhysd/action-setup-vim@v1
        with:
          neovim: true
          version: stable

      - name: Install test dependencies
        run: make test-lsp-deps

      - name: Run LSP integration tests
        run: make test-lsp

      - name: Upload LSP logs on failure
        if: failure()
        uses: actions/upload-artifact@v3
        with:
          name: lsp-logs
          path: ~/.local/state/nvim/lsp.log
```

---

## Debugging

### View LSP Logs

```bash
# Find log location
nvim --headless -c 'lua print(vim.lsp.get_log_path())' -c 'qa'

# Tail logs during test
tail -f ~/.local/state/nvim/lsp.log
```

### Run Single Test

```lua
-- In the spec file, change `it` to `fit` to focus on one test
fit("validates valid XML", function()
  -- test code
end)
```

### Increase Timeouts

```lua
-- Increase timeout for slow operations
local initialized = _G.wait_for_lsp_client(client_id, 10000)  -- 10 seconds

-- Or for requests
local result = client.request_sync('textDocument/hover', params, 10000, bufnr)
```

### Enable Debug Logging

```lua
-- In minimal_init.lua or test
vim.lsp.set_log_level("DEBUG")

-- Or via environment variable
LUA_NVIM_LOG_LEVEL=DEBUG make test-lsp
```

---

## Best Practices

### 1. Test Isolation

- Always clean up LSP clients in `before_each` and `after_each`
- Use separate buffers for each test
- Don't share state between tests

### 2. Timeouts

- Use reasonable timeouts (5s for init, 1-2s for requests)
- Increase timeouts for CI environments if needed
- Always check for timeout failures

### 3. Assertions

- Assert initialization succeeded before making requests
- Check both success and error cases
- Verify diagnostic messages contain useful info

### 4. Fixtures

- Use consistent, small XML fixtures
- Include both valid and invalid examples
- Document what each fixture tests

### 5. Debugging

- Enable DEBUG logging when test fails
- Check LSP log file for protocol errors
- Use `:messages` in manual harness

---

## Resources

- [Plenary.nvim Testing](https://github.com/nvim-lua/plenary.nvim/blob/master/TESTS_README.md)
- [Testing Neovim LSP Plugins](https://zignar.net/2022/10/26/testing-neovim-lsp-plugins/)
- [Neovim LSP Documentation](https://neovim.io/doc/user/lsp.html)
- [phab LSP Tests](https://github.com/your-org/phab/tree/main/tests/nvim) - Reference implementation

---

## Conclusion

This testing strategy provides:

1. ✅ **Automated** - Runs in CI/CD without manual intervention
2. ✅ **Realistic** - Uses real Neovim LSP client
3. ✅ **Fast** - Headless mode with optimized timeouts
4. ✅ **Comprehensive** - Covers all LSP features
5. ✅ **Debuggable** - Full logging and test isolation
6. ✅ **Developer-friendly** - Manual harness for interactive testing

This approach has been proven in production by the phab project and provides confidence that the LSP server works correctly with real editors.
