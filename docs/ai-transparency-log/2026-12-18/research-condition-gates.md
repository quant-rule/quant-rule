# AI Transparency Log — Research Condition Gates

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `research-condition-gates`; no issue assigned
- Plan: `docs/execution-plans/2026-12-18/research-condition-gates.md`
- Branch: `feat/research-condition-gates`

## Intent and boundary

Add the evaluator condition gates required by the approved 150-premise
inventory before freezing the remaining 14 wave protocols. Research tooling
only; no claim acceptance, baseline, model formula, role promotion, or
confirmation access.

## Implemented

- Context `state_all` validation and `model-prediction` evaluation now accept
  `oppose_prediction`, `match_column`, and `oppose_column`; `direction.rs`
  forwards the new keys into the state gate.
- `interaction_delta` parses and applies `state_all`, reports nominal and
  campaign-corrected bounds plus `campaign_verdict`, and honors
  `expected_direction: decrease`.
- Event magnitude/risk claims filter `events.csv` entries through a single
  reading filter (`state_column` with `state_values` or bounds), validated by
  `event_state.rs`.
- Event risk claims use a directional verdict over effect, corrected bound,
  randomization p-value, and calibrated coverage; indicator risk retains the
  rank-IC/ratio calibration. Verdict helpers moved to
  `model_claim/verdict.rs`; condition-gate tests moved to
  `model_claim/tests/gates.rs` to keep source files under 1,000 lines.
- Added focused validation, prediction, and claim tests; updated the claim
  contract and changelog.

## Verification

- `cargo test -q -p quantrule-governance model_prediction` — 15 passed.
- `cargo test -q -p quantrule-governance checks::validation` — 15 passed.
- `cargo test -q -p quantrule-governance model_claim` — 32 passed.
- `cargo test -q -p quantrule-governance` — 391 lib tests plus integration
  suites passed (sequential same-agent verification; not independent).
- `cargo fmt --all -- --check` and `qr-governance check --all` — passed.
- `tools/gate.sh` — passed (full gate with the worktree-local target; all tests, clippy, docs, governance, and web checks passed).
