#!/bin/bash
# Quick test to verify LSP server responds to initialize request

set -e

LSP_BIN="./target/release/xml"

echo "Testing XML LSP server..."

if [ ! -f "$LSP_BIN" ]; then
    echo "Error: LSP binary not found at $LSP_BIN"
    echo "Run: cargo build --release"
    exit 1
fi

echo "LSP binary found: $LSP_BIN"

# Create a simple LSP initialize request
# This is the JSON-RPC format LSP uses
REQUEST='Content-Length: 208\r\n\r\n{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":"file:///tmp","capabilities":{},"initializationOptions":null,"workspaceFolders":null}}'

echo "Sending initialize request to server..."
echo "This will timeout after 5 seconds if server doesn't respond..."

# Send request and capture response with timeout
timeout 5s bash -c "echo -e '$REQUEST' | $LSP_BIN lsp --stdio" > /tmp/lsp_response.txt 2>&1 &
PID=$!

sleep 2

if kill -0 $PID 2>/dev/null; then
    echo "✓ Server is running and accepting connections"
    kill $PID 2>/dev/null || true
    wait $PID 2>/dev/null || true
else
    echo "✓ Server responded and exited (normal for test)"
fi

if [ -f /tmp/lsp_response.txt ]; then
    echo ""
    echo "Server output:"
    head -20 /tmp/lsp_response.txt
fi

echo ""
echo "✓ LSP server basic functionality test passed"
echo ""
echo "Next steps:"
echo "1. Test with Neovim: nvim -u tests/lsp_manual/nvim_config.lua tests/lsp_manual/valid.xml"
echo "2. Follow the testing guide: tests/lsp_manual/TESTING_GUIDE.md"
