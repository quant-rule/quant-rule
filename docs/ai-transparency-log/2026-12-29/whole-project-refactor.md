# AI Transparency Log — Whole-Project Refactor Assessment — 2026-12-29

- Date: 2026-12-29 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1214), sequential same-agent Structure Auditor and Orchestrator passes
- Work item: whole-project refactor assessment at baseline `419dca46f037f58a84c6547aedda3cf0b9ee30e2`
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md) Stages 1–2
- Assessment: [whole-project-refactor.md](../../refactors/2026-12-29/whole-project-refactor.md)
- Plan: [whole-project-refactor.md](../../execution-plans/2026-12-29/whole-project-refactor.md) (Approved 2026-12-30; implementation in progress)
- Intent and boundary: perform a fresh whole-project refactor assessment without consulting prior refactor assessments, then perform the Refactor Planner pass and write a Proposed execution plan. No code, test, issue, commit, PR, or behavior change was made. No finding was implemented; all findings were verified and moved to `Triaged`; `REF-2026-12-29-01` and `-02` are covered by the Proposed plan.

## Verification and evidence

- Captured baseline at `HEAD = 419dca46f037f58a84c6547aedda3cf0b9ee30e2`; `git status` was clean before the assessment files were written.
- Toolchain: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`.
- `CARGO_TARGET_DIR=$PWD/target/gate cargo test --workspace -- --list | grep -c ': test$'` → `5335`.
- `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-governance -- structure --report` → 991 Rust source files, 340065 Rust source lines, 178/79/1 files over 600/800/1000 lines, 9176 `pub` items, 997 `pub(crate)` items, 0 non-test `unwrap`/`expect` lines.
- `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-governance -- check --all` → `governance check ok`.
- `tools/gate.sh` → `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule/target/gate` (exit 0; 247 cargo test result lines ok, 0 failed; Bun 387 passed; tooling checks ok).
- Tracked fixture aggregate hash (`crates/*/tests/fixtures/*`, `docs/port-parity/*`, `docs/registry/model-golden-lock.json`, 307 files) → `571f2bd1891be047ad21b6cbaef7a660957fb89bd796b42171937678abde9b5e`.
- Representative output `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-shell --bin quantrule -- help | sha256sum` → `a85adc1ae80c475919c9ff46ae5cc93353adb4176acd7d939356721ec3376aba`.
- Read-only measurements: `wc -l` on cited files, brace-matched Rust function lengths, `grep` for duplicate statistics helpers and public module faces, and module/doc-map comparison.
- Planner pass: re-read the assessment against the baseline tree, verified all findings, marked all `Triaged`, deduplicated the `domain_tests.rs` mention to REF-10, and selected REF-01/REF-02 for a two-cycle Proposed plan (cap 2). The plan uses the shell `help` output hash, not the structural report hash, because the structural report changes when files split.
- `deploy/v3/evidence` was unreadable (`drwx------ root root`) and excluded; no permission change attempted.

## Learning and corrections

- The largest hard-limit pressure is `quantrule-evidence-service/src/stage/memory.rs` at exactly 1000 lines, where the sibling Postgres store is already split into per-operation modules; this was rated High because any added line fails the file-size gate.
- The broader size signal is concentrated in hand-maintained files between 741 and 999 lines and in long detector/validation functions, not in the generated command table (`command/generated.rs`, exempt by design).
- Existing governance checks pass at baseline; the assessment therefore records structural cost and change risk, not correctness defects.
- No independent reviewer or Quant Validator was invoked; this is a same-agent sequential pass and the report makes no independent-review claim. No model/strategy behavior changed, so no Quant Validator record is required.
