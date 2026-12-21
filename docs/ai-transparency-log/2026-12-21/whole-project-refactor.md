# Whole-Project Refactor Assessment — AI Transparency Log

- Date: 2026-12-21 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1214)
- Assessment: [`docs/refactors/2026-12-21/whole-project-refactor.md`](../../refactors/2026-12-21/whole-project-refactor.md)

## 1. Intent and boundary

Run Refactor Workflow Stage 1 (Structure Auditor, read-only) for the whole
repository at baseline `fe6b6678a104b43f5c93b6617c64af40a000cf07`, under the
human instruction to run the refactor workflow for the whole project and not
to look at old refactor assessments. No old `docs/refactors/<date>/` assessment
was opened. No product code, tests, issues, commits, or pull requests were
modified; the deliverables are this log and the dated assessment document in
the task worktree `quant-rule--whole-project-assessment` on branch
`refactor/whole-project-assessment`.

## 2. Proposed versus implemented

- Proposed in the read-only preflight: inspect the current tree, capture the
  baseline commit/toolchain/fixture hashes/structure scorecard/gate evidence,
  and record current structural findings.
- Implemented at assessment: scanned the 19 Rust crates, the browser client, and
  repository tooling; ran `qr-governance structure --report` and `check --all`;
  ran the full workspace gate inside the task worktree; wrote the assessment
  with 14 `Open` findings and this log. At the assessment boundary, no
  implementation plan, fix issue, or code change was made.
- No model, strategy, or portfolio behavior was changed; no Quant Validator
  record is required for this assessment.

## 3. Verification and evidence

- `cargo run --quiet -p quantrule-governance -- structure --report`: observed
  911 Rust source files, 315,239 source lines, 163 files over 600 lines, 78
  over 800, 1 over 1,000 (generated shell table), 9,099 `pub`, 892
  `pub(crate)`.
- `target/debug/qr-governance check --all`: returned `governance check ok`,
  exit 0 (before the assessment document was added).
- `tools/gate.sh`: `gate passed: full` (exit 0): fmt, clippy with `-D
  warnings`, workspace tests (4,779 passed, 0 failed, 55 ignored), rustdoc with
  `-D warnings`, `governance check ok`, browser svelte-check (0 errors, 0
  warnings), `bun test` (336 passed), Vite build.
- `CARGO_TARGET_DIR=$PWD/target/gate cargo test --workspace -- --list`: 4,834
  tests listed.
- Representative output: `target/gate/debug/quantrule help metrics` exit 0,
  282 lines, SHA-256
  `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142`.
- Fixture baseline: 312 fixture files (297 under `crates/**/tests/fixtures`, 14
  under `tests/fixtures`, 1 under `docs/port-parity`) hashed with `sha256sum`;
  sorted manifest digest
  `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f`.
- `tools/gate.sh` completed `gate passed: full` in the task worktree on the
  baseline commit; observed tests: 4,779 passed, 0 failed, 55 ignored; 336
  browser tests passed; rustdoc and governance checks passed.
- Limitations: no Composed, Multi-host, HA, port-parity comparison, or
  Playwright e2e tier was run; no benchmark was run; `quantrule-governance`'s
  improvement algorithms were not reviewed line by line; no prior refactor
  assessment was consulted.

## 4. Learning

- `include!` of a non-Rust `.inc` file hides both code and line count from the
  `.rs`-only size gate and rustfmt; the assessment records it as High.
- The `file-size` checker only walks `crates/**/*.rs`, so the largest
  non-generated source file in the repository is a browser Svelte component
  outside that gate.
- The structure report's `unwrap`/`expect` line count includes inline
  `cfg(test)` modules; manual non-test library inspection found only three
  runtime `expect` sites in `quantrule-governance`.
- No finding was carried from a prior assessment; stale observations were not
  reused.

## 5. Campaign execution (2026-12-21, after human `aproved proceed`)

- Intent and boundary: the human instruction `aproved proceed` authorized
  proceeding after the assessment. The bounded campaign is recorded in
  [`docs/execution-plans/2026-12-21/whole-project-refactor.md`](../../execution-plans/2026-12-21/whole-project-refactor.md)
  with three cycles: `REF-2026-12-21-01`, `REF-2026-12-21-05`, and
  `REF-2026-12-21-04`. No other finding was changed, no behavior/API/schema/
  dependency change was made, and no commit, push, PR, or board write was
  performed.
- Implemented: moved `model_prediction/eval_body.inc` into normal modules
  `model_prediction/eval.rs` (643 lines) and `eval_metrics.rs` (454 lines),
  with the parent at 774 lines; extracted `runtime/src/config/secret.rs` (184
  lines) and `config/bind.rs` (68 lines), leaving `config.rs` at 765 lines with
  unchanged secret re-exports; split `model-service/src/routes.rs` into
  `routes/{mod,inputs,compute,elpm,events,bundle,tests}.rs` with all seven
  routes unchanged. The selected findings are `Refactored`, not `Verified`.
- Verification and evidence: `cargo fmt --all -- --check`; targeted
  `cargo test` for governance, runtime, model-service, and gateway;
  `qr-governance check --all` (`governance check ok`); `tools/gate.sh` returned
  `gate passed: full` (exit 0; 4,779 passed, 0 failed, 55 ignored; 336 browser
  tests); `cargo test --workspace -- --list` still lists 4,834 tests; the
  312-file fixture digest
  `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` and
  `quantrule help metrics` SHA-256
  `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` are
  unchanged. The verification table has `Pass` rows for the sequential
  self-checks and `Pending` rows for independent verification and git/board
  closure; sequential self-checks are not independent verification.
- Learning: rustfmt expanded the formerly unformatted evaluator body past the
  1,000-line limit, so the moved code was split by concern into eval and
  eval_metrics; the runtime config needed a small private bind-helper submodule
  to meet the under-800 target; `REF-2026-12-21-02` (High) remains open for a
  later approved campaign.
