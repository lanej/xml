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
