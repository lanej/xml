-- LSP server lifecycle tests for xml-lsp

local eq = assert.are.same

-- Get absolute path to project root
local project_root = vim.fn.getcwd()
local lsp_binary = project_root .. '/target/debug/xml'

describe("XML LSP server - Lifecycle", function()
  local client_id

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

  describe("server initialization", function()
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

    it("provides correct server capabilities", function()
      client_id = vim.lsp.start({
        name = 'xml-lsp',
        cmd = { lsp_binary, 'lsp', '--stdio' },
        root_dir = project_root,
        filetypes = { 'xml' },
      })

      local initialized = _G.wait_for_lsp_client(client_id, 5000)
      assert.is_true(initialized)

      local client = vim.lsp.get_client_by_id(client_id)
      assert.is_not_nil(client)
      assert.is_not_nil(client.server_capabilities)

      -- Check that text document sync is provided
      assert.is_not_nil(client.server_capabilities.textDocumentSync)
    end)

    it("shuts down cleanly", function()
      client_id = vim.lsp.start({
        name = 'xml-lsp',
        cmd = { lsp_binary, 'lsp', '--stdio' },
        root_dir = project_root,
        filetypes = { 'xml' },
      })

      local initialized = _G.wait_for_lsp_client(client_id, 5000)
      assert.is_true(initialized)

      local client = vim.lsp.get_client_by_id(client_id)
      assert.is_not_nil(client)

      -- Stop the client
      client.stop()

      -- Wait for shutdown
      local stopped = vim.wait(2000, function()
        return vim.lsp.get_client_by_id(client_id) == nil
      end)

      assert.is_true(stopped, "Client should stop within 2 seconds")
      client_id = nil
    end)
  end)
end)
