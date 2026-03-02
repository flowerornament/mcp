# mcp

LLM-friendly wrapper for mcpproxy. Simplifies tool calling, server listing, and response unwrapping.

## Quick Start

```bash
mcp servers                  # list connected MCP servers
mcp list <server>            # list tools on a server
mcp 'server:tool' '{"key": "value"}'  # call a tool
```

## Structure

- `src/main.rs` - Single-file CLI: argument parsing, mcpproxy invocation, JSON response unwrapping
- `flake.nix` - Nix flake for building and installing via nix-darwin

## Build & Quality

This is a **Rust** project. Use `just` for all build operations.

```bash
just check            # fmt + lint + test (the one command you need)
just fmt              # cargo fmt
just lint             # cargo clippy --all-targets
just lint-strict      # clippy with warnings as errors (-D warnings)
just test             # cargo test
just build            # cargo build --release
```

### Toolchain

Managed via `rust-toolchain.toml` — stable channel with rustfmt and clippy components. No manual rustup needed.

### Freshness

Use the latest stable Rust edition. When adding dependencies, use `cargo add <crate>` to pull the latest version — do not hardcode version strings from memory, as they may be outdated.

### Nix

Installed as a flake input in `~/.nix-config`. To update after changes:

```bash
cd ~/.nix-config
nix flake update mcp
nx rebuild
```

## Notes

- Depends on `mcpproxy` being on PATH (installed via Homebrew)
- Handles Go-style map output from mcpproxy and recursively unwraps nested JSON responses
