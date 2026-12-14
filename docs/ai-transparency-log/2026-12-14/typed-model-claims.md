# Typed Model Claims — AI Transparency Log

- Date: 2026-12-14 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/execution-plans/2026-12-14/typed-model-claims.md`
- Pull request: https://github.com/quant-rule/quant-rule/pull/1690
- Claim type: ADR (Architecture Decision)

## Intent and boundary

The human approved the typed model claim contract after the model-research
reviews showed a mismatch: 23 of 69 signal-role events declare a non-directional
`primary_outcome` (`participation`, `structure`, or `volatility`), but the
checker and `model-prediction` evaluate every signal event as a directional
barrier claim.

This work defines direction, magnitude, risk, context, structure, and diagnostic
claims; makes the validation claim type explicit; and prepares a claim-aware
evaluator. It does not add a model indicator/event/state, change a model output,
open `model_validation`, run a strategy, accept a baseline, or claim an edge.

## Proposed work

- Model objective and claim taxonomy in
  `docs/model/2026-12-14/typed-claims.md`.
- ADR in `docs/adr/2026-12-14/typed-model-claims.md`.
- Updates to `price-core`, `decision-layers`, registry README, Model Research,
  Model Change, Improvement Workflow, and the metric dictionary.
- Validation-claim v2 fields, checker rules, and a pilot claim set.
- `qr-governance improvement model-claim` for direction, magnitude, risk, and
  context claims.

## Implemented so far

- Plan of record: `docs/execution-plans/2026-12-14/typed-model-claims.md`.
- Model contract: `docs/model/2026-12-14/typed-claims.md`.
- ADR: `docs/adr/2026-12-14/typed-model-claims.md`.
- Documentation updates in `price-core`, `decision-layers`, registry README,
  Model Research, Model Change, Improvement Workflow, and the metric dictionary.
- Validation schema `quantrule.validation/v2` with `claim_type`, `metric`,
  `source_column`, `target_claim`, `state_column`, `calibration`, and `legacy`.
- Checker rules for direction, magnitude, risk, context, structure, diagnostic,
  and legacy claims; pilot claims typed and the remainder marked `legacy`.
- `qr-governance improvement model-claim` for direction/context dispatch through
  the existing barrier evaluator and for magnitude/risk reading evaluation.
- Unit tests for direction dispatch, risk, magnitude, legacy refusal, missing
  claim, rank correlation, and range outcomes; checker tests for typed claims.
- Changelog entry under `## [Unreleased]`.

## Verification and evidence

| Check | Observed |
|---|---|
| `cargo test -q -p quantrule-governance --lib model_claim::tests` | 11 passed |
| `cargo test -q -p quantrule-governance --lib typed_claim_tests` | 3 passed |
| `cargo clippy -q -p quantrule-governance --all-targets -- -D warnings` | clean |
| `qr-governance check --all` | ok |
| `qr-governance check --checker validation` | ok |
| `qr-governance check --checker file-size` | ok |
| `cargo fmt --all -- --check` | clean |
| `tools/gate.sh` | `gate passed: full` |
| GitHub PR checks | plan_and_check, rust, web, web-e2e, web-cross-browser, Gate pass |

The full workspace gate passed. The model_dev pilot was subsequently completed
in a follow-up branch: yearly bundles were regenerated from the M1 sources, the
15 registered claims were evaluated, and the report is
`docs/reports/2026-12-14/typed-claim-pilot.md`. No edge, EV, or baseline is
claimed.

## Learning

- The current validation manifest already distinguishes non-directional
  outcomes; the defect is in the checker/evaluator, not only in the claims.
- A risk claim must be judged by calibration or discrimination, not by a
  directional hit rate. A context claim is an interaction, not a standalone
  signal.
- The `legacy` bridge keeps the migration reviewable. It is not evidence and
  cannot become a baseline.
- A risk/magnitude indicator claim needs a `source_column`; the claim id is not
  always the artifact column (`atr_term` publishes `extended_atr_ratio` in the
  bundle). This was added before the evaluator tests.
- The validation file schema is now `quantrule.validation/v2`; keeping the
  registry snapshot version `2026-12-13.1` avoids a model identity change.

## Pilot follow-up (2026-12-14)

- Regenerated BTCUSDT 2018–2020 and EURUSD 2018–2019 model bundles from the M1
  sources with the price-core spec.
- Ran the 15 typed pilot claims on `model_dev`; results and limitations are in
  `docs/reports/2026-12-14/typed-claim-pilot.md`.
- Fixed the state gate to accept floating-point `min`/`max` bounds; the
  `poc_distance_atr >= 1.0` context was the first float gate. Added a unit test.
- Corrected the `rvol` claim `state_values` from `[2]` to `[1]` after confirming
  the published high code is `1`; reran the claim. This was a claim-data defect.
- Changed the context claim wrapper to report `state_increment` as `effect` and
  publish `state_lift`, `state_lift_lcb`, and `unconditional_lift`.
- Fixed the block cluster count and means standard error for dense magnitude and
  risk claims: clusters are non-overlapping 20-bar blocks, not transitive
  overlap clusters.
- Pilot result: 2 exploratory magnitude passes (`momentum`,
  `signal.compression_breakout`), 0 direction, 0 risk, 0 context. The
  compression breakout random p 0.011 fails the 15-claim Bonferroni threshold
  0.0033. `context_code=1` fails back-lag; `rvol_regime=1` fails sample. The
  ATR risk target is circular because it divides by ATR itself; risk claims need
  a non-circular target before they are interpretable.

The pilot review is a sequential same-agent pass, not an independent Quant
Validator record. No validation partition, strategy, baseline, or EV claim was
opened.
