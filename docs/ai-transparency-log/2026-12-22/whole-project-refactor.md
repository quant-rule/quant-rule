# AI Transparency Log — Whole-Project Refactor Assessment

- Date: 2026-12-22 (UTC)
- Tool: OpenCode AI agent, model `DeepSeek V4.1 Flash 1214`
- Work item: whole-project refactor assessment and first refactor campaign
- Assessment: `docs/refactors/2026-12-22/whole-project-refactor.md`
- Plan: `docs/execution-plans/2026-12-22/whole-project-refactor.md`
- Intent and boundary: read-only structural assessment of commit `3fcb215c198b69c70a86ae31135062e3bdb5a8e6`, followed by the human-approved three-cycle campaign; no commits, pushes, PRs, issues, or external changes. Old refactor assessments and plans were not consulted, per the human instruction. Roles were performed as sequential passes by one agent, not independent reviewers.

## Verification and evidence

- Baseline `tools/gate.sh`: exit 0 (`gate passed: full`); 229 test-result groups, 4,879 passed, 59 ignored, 0 failed; `governance check ok` (43 checkers); browser 351 tests across 57 files, 0 failed.
- Baseline inventory `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list`: 4,938 `: test` lines.
- Baseline `target/gate/debug/qr-governance structure --report`: SHA-256 `e8c1a905c0826b680004993eb094dab5eb2c47cdef7d8b11455b0b335afe9962`; reported 945 Rust source files, 318,336 lines, 167 over 600, 73 over 800, 1 over 1,000.
- Baseline fixture inventory: 314 fixture/golden files; manifest SHA-256 `99b9c2cc2359d448a8f49ca1b90bcd0da17c9cb74d06baa7d92e9bd408bca144`; verified unchanged after the campaign.
- Baseline representative output: `target/gate/debug/quantrule help`, exit 0, 157 lines / 15,739 bytes, SHA-256 `7c5d19e8f71bebf79d8735d67546df6848ef8ed7df56574a5580420a99fb797c`; verified unchanged after the campaign.
- Cycle 1 `REF-2026-12-22-09`: `cargo test -p quantrule-governance --lib checks::structure` passed 7 tests; `qr-governance structure --report` now reports 1 production `unwrap`/`expect` line (the scanner pattern literal) instead of 2,561.
- Cycle 2 `REF-2026-12-22-03`: `cargo test -p quantrule-runtime advisory` passed 2 tests; `cargo test -p quantrule-evidence-service --lib history_gate` passed 1 test; `cargo test -p quantrule-data-service --lib artifacts::gate` passed (0 matching tests); service wrappers preserve both acquisition policies and lock keys.
- Cycle 3 `REF-2026-12-22-04`: `cargo test -p quantrule-evidence-service` passed 133 library tests plus integration suites and 1 binary test; root `postgres_finalize.rs` removed; fenced finalization under `postgres_runs/finalize/fenced.rs`; shared `update_stage`, `insert_artifact`, and `queue_finalized` helpers; `CHANGELOG.md` Unreleased entry added.
- Full post-change `tools/gate.sh`: exit 0 (`gate passed: full`); 229 test-result groups, 4,886 passed, 59 ignored, 0 failed; `governance check ok`; browser 351 tests across 57 files, 0 failed; fmt, clippy `-D warnings`, rustdoc `-D warnings`, and build passed. Post-change inventory: 4,945 `: test` lines; structure report: 946 Rust source files, 318,677 lines, 1 production `unwrap`/`expect` line.

## Learning

- A raw `grep` count of `.unwrap()`/`.expect(` across `src` initially suggested heavy panic-hygiene debt; excluding inline `#[cfg(test)]` modules and test-directory suffixes showed only the checker's own pattern literal in production. A top-level `#[tokio::test]` function in `mailer.rs` also required recognizing test annotations beyond `#[cfg(test)]`.
- The duplicate scan produced many boilerplate pairs; findings were limited to repeated, behavior-relevant seams after reading the code. Generated `include!` tables and frozen v1/v2 characterization protocols were left as observations rather than findings because they serve existing contracts.
- The three advisory gates already differed in acquisition policy (try-and-retry versus blocking); the campaign extracted the shared primitive while preserving each policy and routing any policy change to Audit.
- The first runtime placement of the shared advisory gate in `src/advisory.rs` failed the runtime adapter boundary test because `sqlx` must be named only in `src/adapters/postgres.rs`; the gate was moved into the Postgres adapter and the boundary test passed. This is recorded as an actual correction, not a planned design.
- The first plan draft said the test inventory would remain 4,938; this was corrected before completion because the approved refactor adds regression tests, and the equivalence contract requires the count not to decrease, not to stay identical. The post-change inventory is 4,945 tests.
- No commits, pushes, PRs, issues, or external changes were made; the planned closure rows remain pending separate Git/board approvals. Browser e2e, composed, multi-host, HA, and cross-machine determinism tiers were not run; no performance benchmark was run.
