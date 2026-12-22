# Whole-Project Audit 2026-12-22 Remediation — AI Transparency Log

- Date: 2026-12-22 (UTC)
- Tool: OpenCode coding agent (`deepseek-v4.1-flash` via `opencode-go`)
- Plan: [`docs/execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md`](../../execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md)
- Audit: [`docs/audits/2026-12-22/whole-project-audit.md`](../../audits/2026-12-22/whole-project-audit.md)
- Claim type: Problem Claim

## Intent and boundary

The human approved the draft whole-project audit and instructed `approved proceed`
on 2026-12-22 UTC. The work closed the six findings in that audit: the choppiness
indicator contract (AUD-01), research route support for run v5 and referenced
config filenames (AUD-02/03), and three documentation drifts (AUD-04/05/06).
The audit document was read as the baseline evidence; no historical audit
document was read or reused. No commit, push, pull request, merge, release,
deployment, issue creation, or board update was performed.

## Work performed

- Implemented the choppiness fix as a sequential same-agent Quant Researcher /
  Quant Developer / Quant Validator pass. The reading is decoupled from the
  `path_window` gate, uses the configured 14-bar window, and accumulates 14 true
  ranges (first bar seeded by high-low). The golden fixture was regenerated
  deliberately; only the `choppiness_index` column changed. A dedicated
  availability regression test was added. The validation record is
  [`docs/reports/2026-12-22/choppiness-index-availability-quant-validation.md`](../../reports/2026-12-22/choppiness-index-availability-quant-validation.md).
- Changed the evidence-service research routes to accept run v5 `strategy_pack`
  configs, derive and propagate the cited model artifact id, and resolve data and
  execution document names from `run.json` instead of hardcoding legacy names.
- Added regression tests for v5 fold-mode research create/submit, v5 model
  artifact propagation, custom config filenames, and preflight context.
- Updated the stale model contract snapshot labels, the data-plane model output
  key, and the `output_root` contract wording. Added a changelog entry.

## Verification and evidence

Observed on the working tree (not committed):

- `cargo fmt --all -- --check` — pass.
- `CARGO_TARGET_DIR="$PWD/target/gate" cargo test -p quantrule-model` — pass
  (643 unit tests plus integration and doctest suites; 0 failed).
- `CARGO_TARGET_DIR="$PWD/target/gate" cargo test -p quantrule-evidence-service`
  — pass (0 failed; Postgres-only tests ignored without `QR_TEST_DATABASE_URL`).
- `CARGO_TARGET_DIR="$PWD/target/gate" cargo clippy --workspace --all-targets -- -D warnings`
  — pass.
- `RUSTDOCFLAGS="-D warnings" CARGO_TARGET_DIR="$PWD/target/gate" cargo doc --workspace --no-deps`
  — pass.
- `cargo run --quiet -p quantrule-governance -- check --all` — `governance check ok`
  after the plan, AI-log, and test-file-split corrections.
- `CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace --no-fail-fast` —
  pass (4,894 passed, 0 failed, 59 ignored).
- `cd apps/web && bun run check && bun test && bun run build` — pass (0 errors,
  0 warnings; 353 tests passed; production build succeeded).
- `awk` fixture check: `first_nonempty_bar=13`; a column comparison against the
  baseline fixture confirmed only `choppiness_index` changed.

Limitations: the Quant Researcher, Quant Developer, and Quant Validator passes
were sequential same-agent passes, not independent review or independent model
judgment. No composed, multi-host, HA, or browser E2E tier was run. No claim,
baseline, or validation partition was accepted or invalidated.

## Learning and corrections

- The first implementation of the config filename lookup required a `data` field
  in `run.json`, which broke existing research-route test fixtures that omitted
  it. The helper was adjusted to fall back to `data.json` only when the field is
  absent, preserving existing synthetic fixtures while still honoring arbitrary
  relative names when present.
- The governance check caught that the new plan needed the exact
  `## Verification table` heading, an AI-log link, and that the evidence test
  file exceeded 1,000 lines. The plan heading/link were corrected and the new
  route tests were moved to `research_v5_routes.rs` instead of weakening the
  file-size limit.
- Rejected option for AUD-01: changing the registry formula to match the
  implementation. The registry availability and 14-TR definition were treated as
  authoritative; the implementation was corrected instead.
