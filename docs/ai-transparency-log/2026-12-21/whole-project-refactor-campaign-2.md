# Whole-Project Refactor Campaign 2 — AI Transparency Log

- Date: 2026-12-21 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1214)
- Plan: [`docs/execution-plans/2026-12-21/whole-project-refactor-campaign-2.md`](../../execution-plans/2026-12-21/whole-project-refactor-campaign-2.md)
- Assessment: [`docs/refactors/2026-12-21/whole-project-refactor.md`](../../refactors/2026-12-21/whole-project-refactor.md)

## 1. Intent and boundary

Run a second bounded Refactor Workflow campaign under the human instruction
"aproved proceed" after the Campaign 1 completion report. Selected findings:
`REF-2026-12-21-08` (metrics_helpers split), `REF-2026-12-21-07` (narrow public
module surfaces), and `REF-2026-12-21-10` (gateway auth conformance). No model,
strategy, or portfolio behavior change; no other finding is changed; no git
closure operation is performed without separate authorization.

## 2. Proposed versus implemented

- Proposed: three behavior-neutral seams recorded in the Campaign 2 plan.
- Implemented: split the analysis helpers into `calendar.rs`, `benchmark.rs`,
  and `statistics.rs` with explicit imports; narrowed 15 internal modules across
  the evidence, data, app, and gateway crate roots while preserving root
  re-exports; added `tests/auth_conformance.rs` and shared auth attempt
  constants used by both memory and Postgres stores. The selected findings are
  `Refactored`, not `Verified`; residual test-only/public-error modules remain
  public and are recorded in the assessment.

## 3. Verification and evidence

- `cargo fmt --all -- --check`; `cargo check --workspace --all-targets`;
  `cargo test -p quantrule-research` (71 passed); targeted gateway and evidence
  tests; `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`;
  `qr-governance check --all` (`governance check ok`); `tools/gate.sh` returned
  `gate passed: full` (exit 0; 4,780 passed, 0 failed, 56 ignored; 336 browser
  tests). Test inventory is 4,836 listed; the 312-file fixture digest
  `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` and
  `quantrule help metrics` hash
  `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` are
  unchanged. The new Postgres auth conformance case is ignored without
  `QR_TEST_DATABASE_URL`.

## 4. Learning

- Narrowing a module surface exposes public items that were only reachable
  through the public module; some were test-only or rustdoc-linked error types,
  so those modules were left public and recorded as residual rather than
  deleting or weakening tests or links.
- The auth memory and SQL implementations can share policy constants without
  changing SQL behavior by binding the constants as query parameters.
- `REF-2026-12-21-02` (High) remains open for a later approved campaign.
