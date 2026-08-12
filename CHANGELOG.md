# Changelog

All notable changes to `mcp` are documented in this file.

## v0.1.1 - 2026-08-12

### Changed

- publishes producer-locked native Nix packages to the public flowerornament
  Cachix cache and proves substitution before a release can be tagged
- exposes a default flake app and standalone cache-aware Nix installation

## v0.1.0 - 2026-05-29

Initial tagged release.

### Added

- LLM-friendly command-line wrapper around `mcpproxy` that gives agents and
  humans a clean surface for discovering and calling Model Context Protocol
  tools through a local proxy.
- `mcp servers` to list connected MCP servers, `mcp list <server>` to enumerate
  a server's tools, and `mcp 'server:tool' '{...}'` to call a tool through the
  proxy.
- Go-style map output handling and recursive unwrapping of nested JSON
  responses from `mcpproxy` into compact, agent-readable results.
- Local-first, tag-driven release machinery (`scripts/release.py` with `bump`,
  `verify`, and `tag` subcommands, wired through the `justfile`), where cutting
  a tag also force-updates the `release` branch for downstream flake consumers.
