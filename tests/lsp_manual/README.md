# LSP Manual Testing

This directory contains resources for manually testing the XML LSP server.

## Quick Start

### 1. Build the LSP Server

```bash
cargo build --release
```

### 2. Verify Server Works

```bash
./tests/lsp_manual/test_server.sh
```

This runs a basic smoke test to ensure the LSP server starts and responds.

### 3. Test with Neovim

```bash
cd /home/vagrant/src/xml
nvim -u tests/lsp_manual/nvim_config.lua tests/lsp_manual/valid.xml
```

The custom config will:
- Auto-start the XML LSP server
- Show helpful key mappings
- Display server capabilities
- Enable diagnostics and completion

### 4. Follow the Testing Guide

Open `TESTING_GUIDE.md` for comprehensive test scenarios covering:
- Validation and diagnostics
- Document formatting
- Document symbols and navigation
- Folding ranges
- Hover information
- Code completion (elements, attributes, closing tags)

### 5. Record Results

Fill out `TEST_RESULTS.md` as you test each feature.

## Test Files

- **valid.xml** - Well-formed XML for testing symbols, hover, completion
- **invalid.xml** - Malformed XML for testing diagnostics
- **unformatted.xml** - Minified XML for testing formatting
- **namespaces.xml** - XML with namespaces for testing hover details

## Neovim Key Mappings

When using `nvim_config.lua`:

- `K` - Show hover information
- `<leader>f` - Format document (leader is usually `\`)
- `[d` / `]d` - Navigate to previous/next diagnostic
- `<leader>d` - Show diagnostic details in float window
- `<Ctrl-X><Ctrl-O>` - Trigger completion manually

## LSP Commands

- `:LspInfo` - Show LSP client status
- `:lua vim.lsp.buf.document_symbol()` - Show document symbols
- `:lua vim.diagnostic.setloclist()` - List all diagnostics
- `:lua print(vim.lsp.get_log_path())` - Show LSP log file location

## Troubleshooting

### LSP Server Not Starting

1. Verify binary exists: `ls -lh target/release/xml`
2. Try running manually: `./target/release/xml lsp --stdio`
3. Check Neovim version: `nvim --version` (need 0.8+)

### No Diagnostics Showing

1. Check `:LspInfo` - server should be attached
2. Open an invalid file: `nvim tests/lsp_manual/invalid.xml`
3. Check diagnostics: `:lua vim.diagnostic.get(0)`

### Completion Not Working

1. Ensure LSP is attached: `:LspInfo`
2. Try manual trigger: `<Ctrl-X><Ctrl-O>`
3. Check completion is enabled: `:lua =vim.lsp.get_active_clients()[1].server_capabilities.completionProvider`

### Check LSP Logs

```bash
# Find log location
nvim --headless -c "lua print(vim.lsp.get_log_path())" -c "quit"

# Tail logs in real-time
tail -f ~/.local/state/nvim/lsp.log
```

### Enable Debug Logging

Set environment variable:
```bash
RUST_LOG=debug nvim -u tests/lsp_manual/nvim_config.lua tests/lsp_manual/valid.xml
```

## Expected Results Summary

| Feature | Test File | Expected Behavior |
|---------|-----------|-------------------|
| **Connection** | any | LSP client attaches, shows in :LspInfo |
| **Diagnostics** | invalid.xml | Shows errors for unclosed/mismatched tags |
| **Formatting** | unformatted.xml | Pretty-prints with 2-space indentation |
| **Symbols** | valid.xml | Hierarchical tree of elements |
| **Folding** | valid.xml | Can fold/unfold multi-line elements |
| **Hover** | namespaces.xml | Shows path, attributes, namespace, children |
| **Completion (closing)** | any | After `</`, suggests unclosed tag |
| **Completion (element)** | any | After `<`, suggests element names |
| **Completion (attribute)** | any | After `<elem `, suggests attributes |

## After Testing

1. Complete `TEST_RESULTS.md`
2. Report issues to the development team
3. Suggest improvements based on real-world usage
4. Consider testing with VSCode as well

## VSCode Testing (Optional)

If you want to test with VSCode:

1. Install a generic LSP client extension (e.g., "vscode-language-server-protocol")
2. Configure it to use `xml lsp --stdio`
3. Test similar scenarios as with Neovim

See README.md for VSCode configuration examples.
