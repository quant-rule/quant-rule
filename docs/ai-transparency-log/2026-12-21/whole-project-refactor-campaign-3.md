# Whole-Project Refactor Campaign 3 — AI Transparency Log

- Date: 2026-12-21 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1214)
- Plan: [`docs/execution-plans/2026-12-21/whole-project-refactor-campaign-3.md`](../../execution-plans/2026-12-21/whole-project-refactor-campaign-3.md)
- Assessment: [`docs/refactors/2026-12-21/whole-project-refactor.md`](../../refactors/2026-12-21/whole-project-refactor.md)

## 1. Intent and boundary

Run a third bounded Refactor Workflow campaign under the human instruction
"aproved proceed" after the Campaign 2 report. Selected findings:
`REF-2026-12-21-02` (extended-reading hub split, Option B), `REF-2026-12-21-13`
(remove `#[path]` overrides and glob re-exports), and `REF-2026-12-21-14`
(remove residual library `expect` calls). No behavior/API/schema/dependency
change; no git closure operation.

## 2. Proposed versus implemented

- Proposed: three behavior-neutral seams in the Campaign 3 plan.
- Implemented: extended-reading config/readings/engine split with a thin root
  and preserved re-exports; moved test/support modules to standard paths,
  updated relative fixture paths, and replaced deploy glob re-exports with
  explicit exports; replaced the two library `expect` sites with explicit
  errors/purge handling. The flat output type remains as the published
  per-bar contract; family field ownership is recorded as residual.

## 3. Verification and evidence

- `cargo fmt --all -- --check`; `cargo check --workspace --all-targets`;
  `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`;
  `qr-governance check --all` (`governance check ok`); `tools/gate.sh` returned
  `gate passed: full` (exit 0; 4,780 passed, 0 failed, 56 ignored; 336 browser
  tests). `cargo test --workspace -- --list` lists 4,836 tests; the 312-file
  fixture digest
  `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` and
  `quantrule help metrics` hash
  `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` are
  unchanged. All 10 `#[path]` overrides and both glob re-exports are gone.

## 4. Learning

- Splitting a module can move a test file deeper in the tree, so relative
  `include_str!` paths must be corrected with the move.
- Keeping the flat `ExtendedReadings` output contract preserves all callers and
  golden outputs, but family field ownership remains residual; the finding is
  `Refactored`, not `Verified`, and the residual is reported for human decision.
- Removing the last two library `expect` sites required only explicit error or
  purge paths, with no behavior change for valid callers.
