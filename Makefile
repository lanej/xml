.PHONY: test test-lsp test-lsp-deps clean-lsp-deps test-lsp-verbose build-lsp

# Run all tests (unit + integration + LSP)
test: test-unit test-lsp

# Run unit tests
test-unit:
	@echo "Running unit tests..."
	@cargo test --lib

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

# Build release
build-release:
	@cargo build --release

# Run benchmarks
bench:
	@cargo bench

# Run clippy
lint:
	@cargo clippy -- -D warnings

# Format code
fmt:
	@cargo fmt

# Clean build artifacts
clean:
	@cargo clean
	@rm -rf deps
