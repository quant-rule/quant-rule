# AI Transparency Log — build-cache disk reduction

- Date: 2026-12-07 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash)
- Work item: reduce the repository build-cache disk footprint; no issue or execution plan
- Boundary: build configuration and operational cleanup only; no engine, model, strategy, client, or data behavior changed.

## Intent and boundary

The human asked for the project to use less than half its disk space without losing features. The agent removed regenerable Cargo build output and set debug-info levels for the dev and test profiles so the gate cache does not regrow to its former size. Source, data, contracts, and runtime behavior were untouched.

## Changes

- Removed `target/`, the regenerable Cargo build cache.
- Set `[profile.dev] debug = 1` and `[profile.test] debug = 0` in `Cargo.toml`.
- Added the changelog entry under `## [Unreleased]`.

## Verification and evidence

- `du -sh` of the project tree fell from 66G to 25G; `df` free space rose from 52G to 67G.
- `cargo metadata --no-deps` passed with the new profiles.
- `cargo test -p quantrule-governance` passed.
- `tools/gate.sh` passed: full (fmt, clippy with `-D warnings`, workspace tests, rustdoc, and governance check).
- The gate cache measured 8.0G after the full gate, down from 41G.
- The evidence-service binary measured 380M with full debug info, 227M with line tables, and 70M with debug info off; the largest gate test binary was about 70M with the test profile.

## Learning

- Full debug info in test binaries, not source or data, caused the 42G `target/` cache.
- Line tables keep development backtraces useful; dropping debug info for test binaries removes most of the gate cache cost.
