# LSP Manual Testing Guide

This guide helps you manually test all XML LSP server features using Neovim.

## Prerequisites

- Neovim 0.8+ installed
- XML LSP server built (`cargo build --release`)
- Test XML files in `tests/lsp_manual/`

## Setup Neovim LSP Client

### Option 1: Quick Test with Lua Command

Start Neovim and run this command:

```vim
:lua vim.lsp.start({ name = 'xml-lsp', cmd = { '/home/vagrant/src/xml/target/release/xml', 'lsp', '--stdio' }, root_dir = vim.fn.getcwd(), filetypes = { 'xml' } })
```

### Option 2: Create Config File

Create `~/.config/nvim/init.lua` (or add to existing):

```lua
-- XML LSP Configuration
vim.api.nvim_create_autocmd("FileType", {
  pattern = "xml",
  callback = function()
    vim.lsp.start({
      name = 'xml-lsp',
      cmd = { '/home/vagrant/src/xml/target/release/xml', 'lsp', '--stdio' },
      root_dir = vim.fn.getcwd(),
      filetypes = { 'xml' },
      settings = {
        xml = {
          validation = { enabled = true },
          format = { indentSize = 2 },
          completion = { enabled = true },
        }
      }
    })
  end,
})

-- Enable LSP logging (optional, for debugging)
vim.lsp.set_log_level("DEBUG")
```

## Test Plan

### 1. Basic Connection Test

**File**: `tests/lsp_manual/valid.xml`

**Steps**:
1. Open Neovim: `nvim tests/lsp_manual/valid.xml`
2. Check LSP status: `:LspInfo`
3. Expected: Should show "xml-lsp" client attached

**Success Criteria**:
- [ ] LSP client connects successfully
- [ ] No error messages in `:LspInfo`
- [ ] Client shows as "initialized"

---

### 2. Validation and Diagnostics Test

**File**: `tests/lsp_manual/invalid.xml`

**Steps**:
1. Open: `nvim tests/lsp_manual/invalid.xml`
2. Look for error indicators (red squiggles/signs)
3. Check diagnostics: `:lua vim.diagnostic.open_float()`

**Expected Results**:
- [ ] Error on line 3: Unclosed `<title>` tag
- [ ] Error on line 7: Mismatched `</section>` vs `<book>`
- [ ] Errors shown with clear messages

**Neovim Commands**:
```vim
" Jump to next diagnostic
:lua vim.diagnostic.goto_next()

" Jump to previous diagnostic
:lua vim.diagnostic.goto_prev()

" Show all diagnostics in location list
:lua vim.diagnostic.setloclist()
```

---

### 3. Document Formatting Test

**File**: `tests/lsp_manual/unformatted.xml`

**Test 3a: Manual Formatting**

**Steps**:
1. Open: `nvim tests/lsp_manual/unformatted.xml`
2. Note: File is on one line
3. Format document: `:lua vim.lsp.buf.format()`
4. Expected: Pretty-printed with 2-space indentation

**Success Criteria**:
- [ ] Document formats successfully
- [ ] Proper indentation (2 spaces)
- [ ] Elements on separate lines
- [ ] Attributes preserved

**Test 3b: Format on Save (Optional Feature)**

**Steps**:
1. Enable format-on-save by adding to your LSP config:
   ```lua
   settings = {
     xml = {
       format = { formatOnSave = true }
     }
   }
   ```
2. Open: `nvim tests/lsp_manual/unformatted.xml`
3. Make a small change (add a comment or edit text)
4. Save the file: `:w`
5. Expected: File is automatically formatted on save

**Success Criteria**:
- [ ] File automatically formats when saved (if formatOnSave = true)
- [ ] No manual format command needed when enabled
- [ ] Formatting applied instantly on save

**Note**: Format-on-save is **disabled by default**. Enable it by setting `xml.format.formatOnSave: true` in the LSP configuration.

**Before**:
```xml
<?xml version="1.0"?><root><section id="intro">...
```

**After**:
```xml
<?xml version="1.0"?>
<root>
  <section id="intro">
    <title>Introduction</title>
    ...
```

---

### 4. Document Symbols Test

**File**: `tests/lsp_manual/valid.xml`

**Steps**:
1. Open: `nvim tests/lsp_manual/valid.xml`
2. Open symbols: `:lua vim.lsp.buf.document_symbol()`
3. Expected: Hierarchical list of elements

**Success Criteria**:
- [ ] Shows `library` root element
- [ ] Shows nested `book` elements with attributes
- [ ] Shows `magazine` element
- [ ] Attributes displayed in symbol names

**Alternative** (if using Telescope):
```vim
:Telescope lsp_document_symbols
```

---

### 5. Folding Ranges Test

**File**: `tests/lsp_manual/valid.xml`

**Steps**:
1. Open: `nvim tests/lsp_manual/valid.xml`
2. Enable folding: `:set foldmethod=expr foldexpr=nvim_treesitter#foldexpr()`
   Or: `:lua vim.lsp.buf.document_symbol()` then `:set foldmethod=manual`
3. Fold elements: `zc` (close fold), `zo` (open fold)

**Success Criteria**:
- [ ] Can fold `<book>` elements
- [ ] Can fold entire `<library>` element
- [ ] Folded text shows element name

**Note**: LSP folding may require additional Neovim configuration.

---

### 6. Hover Information Test

**File**: `tests/lsp_manual/namespaces.xml`

**Steps**:
1. Open: `nvim tests/lsp_manual/namespaces.xml`
2. Position cursor on `<section>` (line 5)
3. Trigger hover: `K` or `:lua vim.lsp.buf.hover()`

**Expected Hover Content**:
- [ ] Element name: `<section>`
- [ ] XPath path: `/root/section`
- [ ] Attributes: `id="ns1"`
- [ ] Namespace: `http://example.com/default`
- [ ] Child count shown

**Test Multiple Elements**:
- Hover over `<custom:title>` - should show custom namespace
- Hover over `<root>` - should show all namespace declarations
- Hover over elements with attributes

---

### 7. Code Completion Test

**File**: Create new file `tests/lsp_manual/completion_test.xml`

#### Test 7a: Closing Tag Completion

**Steps**:
1. Type:
```xml
<root>
  <section>
    </
```
2. Trigger completion: `<Ctrl-X><Ctrl-O>` or automatic
3. Expected: Suggests `section>`

**Success Criteria**:
- [ ] Completion triggered after `</`
- [ ] Suggests correct closing tag
- [ ] Inserts `section>` to complete `</section>`

#### Test 7b: Element Name Completion

**Steps**:
1. In a document with existing elements, type:
```xml
<root>
  <section></section>
  <
```
2. Trigger completion after `<`
3. Expected: Suggests `section` and other elements from document

**Success Criteria**:
- [ ] Shows element names from document
- [ ] Inserts with snippet (opening and closing tags)
- [ ] Format: `section>\n  $1\n</section>`

#### Test 7c: Attribute Completion

**Steps**:
1. Type:
```xml
<section
```
2. Trigger completion after space
3. Expected: Suggests common attributes (id, class, name)

**Success Criteria**:
- [ ] Shows attribute suggestions
- [ ] Shows attributes used on similar elements
- [ ] Inserts with value placeholder: `id="$1"`

---

## Completion Trigger Characters

The LSP server should auto-trigger on:
- `<` - Element name completions
- `/` (after `<`) - Closing tag completions
- ` ` (space) - Attribute completions

## Debugging

### Check LSP Logs

```vim
" View log location
:lua print(vim.lsp.get_log_path())

" Tail logs in another terminal
tail -f ~/.local/state/nvim/lsp.log
```

### Check Server Status

```vim
:LspInfo
:lua =vim.lsp.get_active_clients()
```

### Enable Debug Logging

In `init.lua`:
```lua
vim.lsp.set_log_level("DEBUG")
```

Or environment variable:
```bash
RUST_LOG=debug nvim tests/lsp_manual/valid.xml
```

## Test Results Template

Copy this checklist to `TEST_RESULTS.md`:

```markdown
# LSP Manual Test Results

**Date**: YYYY-MM-DD
**Tester**: Your Name
**Neovim Version**: (run `:version`)
**LSP Server**: xml v0.1.0

## Results

### 1. Basic Connection
- [ ] PASS / FAIL
- Notes:

### 2. Validation/Diagnostics
- [ ] PASS / FAIL
- Notes:

### 3. Formatting
- [ ] PASS / FAIL
- Notes:

### 4. Document Symbols
- [ ] PASS / FAIL
- Notes:

### 5. Folding Ranges
- [ ] PASS / FAIL
- Notes:

### 6. Hover Information
- [ ] PASS / FAIL
- Notes:

### 7. Code Completion
- [ ] Closing tags: PASS / FAIL
- [ ] Element names: PASS / FAIL
- [ ] Attributes: PASS / FAIL
- Notes:

## Issues Found

1. [Issue description]
   - Severity: Critical / Major / Minor
   - Steps to reproduce:
   - Expected:
   - Actual:

## Overall Assessment

- [ ] All core features working
- [ ] Ready for production
- [ ] Needs fixes

**Summary**:
[Your overall assessment here]
```

## Next Steps After Testing

1. Document all issues found
2. Fix critical bugs
3. Enhance features based on real-world usage
4. Consider VSCode testing
5. Add integration tests for discovered edge cases
