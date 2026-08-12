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

### Justfile Conventions

- `just` and `just --list` are the discoverable command surface. Keep recipe comments and `[group(...)]` attributes current instead of maintaining a separate hand-written help recipe.
- Release recipes use `just` attributes for safety: `[arg(...)]` validates semver arguments, `quote()` escapes shell interpolation, and `[confirm(...)]` guards the tagging step.

### Nix

The producer's committed `flake.lock` defines the cached package identity.
Install the latest cache-ready release with:

```bash
nix run github:flowerornament/mcp/release
nix profile add github:flowerornament/mcp/release
```

The flake advertises the public `flowerornament.cachix.org` cache. Nix may ask
you to approve that configuration on first use; `cachix use flowerornament`
configures it persistently. Source builds remain available when the cache is
unavailable.

Installed as a flake input in `~/.nix-config`. To update after a cache-ready
release:

```bash
cd ~/.nix-config
nix flake update mcp
nx rebuild
```

## Release Flow

Release automation is local-first and tag-driven. Day-to-day work lands on `main`; release commits are ordinary commits on `main`; downstream flake consumers that want the latest published release should track `refs/heads/release`.

The `release` branch is generated state. `just release-tag` moves it to the new annotated version tag with `--force-with-lease` after the tag push.

Before bumping, verify shipped behavior is reflected in the docs agents and users read:

- `CHANGELOG.md` — entry for the target version, scaffolded by `release-bump`
- `AGENTS.md` — release/process changes, when agent workflow or user-facing behavior changed

Write docs as if they were always correct, without "added" or "updated" language.

Canonical sequence:

```bash
just release-bump 0.2.0
# Fill CHANGELOG.md and update docs for shipped user-facing behavior.
git add Cargo.toml Cargo.lock flake.nix CHANGELOG.md AGENTS.md
git commit -m "Release v0.2.0"
just release-verify
git push origin main
just release-tag 0.2.0
git ls-remote origin refs/heads/release 'refs/tags/v0.2.0^{}'
```

`just release-verify` intentionally requires a clean worktree. Commit the release-prep changes before running it so the Nix build sees the same git-tracked source that will be tagged.

`just release-verify` checks version alignment across `Cargo.toml`, `Cargo.lock`, and `flake.nix`; CHANGELOG readiness with no `TODO`/`TBD` placeholders; then runs `just check`, `just build`, `nix build .`, `nix run . -- --help`, and `./target/release/mcp --help`.

After pushing the release commit, wait for the Nix Cache workflow and run
`just cache-verify`. `just release-tag` repeats that cache gate before creating
the tag or moving `origin/release`.

`just release-tag` creates and pushes `vX.Y.Z`, then publishes `origin/release` at the same commit. It prompts before running because this is the public release step; use `just --yes release-tag X.Y.Z` only for explicit automation. The final `git ls-remote` check should show matching object IDs for `refs/heads/release` and the peeled tag.

## Notes

- Depends on `mcpproxy` being on PATH (installed via Homebrew)
- Handles Go-style map output from mcpproxy and recursively unwraps nested JSON responses
