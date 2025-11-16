-- Minimal Neovim configuration for XML LSP testing
-- Usage: nvim -u tests/lsp_manual/nvim_config.lua tests/lsp_manual/valid.xml

-- Set up LSP logging
vim.lsp.set_log_level("INFO")

-- Configure diagnostics display
vim.diagnostic.config({
  virtual_text = true,
  signs = true,
  underline = true,
  update_in_insert = false,
  severity_sort = true,
})

-- Set up diagnostic signs
local signs = { Error = "✗", Warn = "⚠", Hint = "➤", Info = "ℹ" }
for type, icon in pairs(signs) do
  local hl = "DiagnosticSign" .. type
  vim.fn.sign_define(hl, { text = icon, texthl = hl, numhl = hl })
end

-- Key mappings for LSP
vim.keymap.set('n', 'K', vim.lsp.buf.hover, { desc = 'Hover' })
vim.keymap.set('n', 'gd', vim.lsp.buf.definition, { desc = 'Go to definition' })
vim.keymap.set('n', '<leader>f', vim.lsp.buf.format, { desc = 'Format document' })
vim.keymap.set('n', '<leader>r', vim.lsp.buf.rename, { desc = 'Rename' })
vim.keymap.set('n', '[d', vim.diagnostic.goto_prev, { desc = 'Previous diagnostic' })
vim.keymap.set('n', ']d', vim.diagnostic.goto_next, { desc = 'Next diagnostic' })
vim.keymap.set('n', '<leader>d', vim.diagnostic.open_float, { desc = 'Show diagnostic' })

-- Enable completion
vim.opt.completeopt = {'menu', 'menuone', 'noselect'}

-- Auto-start XML LSP server for XML files
vim.api.nvim_create_autocmd("FileType", {
  pattern = "xml",
  callback = function()
    local lsp_path = vim.fn.getcwd() .. '/target/release/xml'

    -- Check if LSP binary exists
    if vim.fn.filereadable(lsp_path) == 0 then
      vim.notify("XML LSP binary not found at: " .. lsp_path, vim.log.levels.ERROR)
      vim.notify("Run: cargo build --release", vim.log.levels.INFO)
      return
    end

    local client_id = vim.lsp.start({
      name = 'xml-lsp',
      cmd = { lsp_path, 'lsp', '--stdio' },
      root_dir = vim.fn.getcwd(),
      filetypes = { 'xml' },
      settings = {
        xml = {
          validation = { enabled = true },
          format = {
            indentSize = 2,
            formatOnSave = false,  -- Set to true to enable auto-format on save
          },
          completion = { enabled = true },
        }
      },
      on_attach = function(client, bufnr)
        vim.notify("XML LSP attached to buffer " .. bufnr, vim.log.levels.INFO)

        -- Print server capabilities
        print("Server capabilities:")
        print("  - textDocumentSync: " .. tostring(client.server_capabilities.textDocumentSync ~= nil))
        print("  - formatting: " .. tostring(client.server_capabilities.documentFormattingProvider ~= nil))
        print("  - symbols: " .. tostring(client.server_capabilities.documentSymbolProvider ~= nil))
        print("  - hover: " .. tostring(client.server_capabilities.hoverProvider ~= nil))
        print("  - completion: " .. tostring(client.server_capabilities.completionProvider ~= nil))
        print("  - folding: " .. tostring(client.server_capabilities.foldingRangeProvider ~= nil))
      end,
    })

    if client_id then
      vim.notify("XML LSP started with client ID: " .. client_id, vim.log.levels.INFO)
    else
      vim.notify("Failed to start XML LSP server", vim.log.levels.ERROR)
    end
  end,
})

-- Print instructions
vim.api.nvim_create_autocmd("VimEnter", {
  once = true,
  callback = function()
    print("\n=== XML LSP Testing Mode ===")
    print("Key mappings:")
    print("  K            - Show hover information")
    print("  <leader>f    - Format document")
    print("  [d / ]d      - Navigate diagnostics")
    print("  <leader>d    - Show diagnostic float")
    print("\nCommands:")
    print("  :LspInfo     - Show LSP status")
    print("  :lua vim.lsp.buf.document_symbol() - Show symbols")
    print("  :lua vim.diagnostic.setloclist()   - List all diagnostics")
    print("\nLog file: " .. vim.lsp.get_log_path())
    print("============================\n")
  end,
})
