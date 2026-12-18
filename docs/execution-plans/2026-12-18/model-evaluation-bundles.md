# Model Evaluation Bundles and Trend Wave Execution — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `foix everything` (continue WP5 development execution on `model_dev` only; no confirmation access)
- Claim type: Behaviour Claim
- Workflow: Model Research + Execution Plan
- Records: `PROGRAM-2026-12-17-01` trend wave (`TR-01`..`TR-10`)
- Plan and AI log: `docs/execution-plans/2026-12-18/model-evaluation-bundles.md`, `docs/ai-transparency-log/2026-12-18/model-evaluation-bundles.md`

## 1. Intent

A closed domain-model artifact intentionally omits readings owned by another
model, including the shared ATR outcome denominator and context events used by
another model's premises. The initial trend-wave evaluation showed that all
trend direction claims produced zero evaluable entries and magnitude claims
errored because the closed `trend` artifact has no `atr` column. Make
`model_dev` research evaluation reproducible by deterministically composing
closed model artifacts into an evaluation bundle, and use it to execute the
registered trend wave.

## 2. Scope

Included:

1. Add `qr-governance improvement evaluation-bundle --source NAME=DIR
   [--source NAME=DIR ...] --out DIR` that joins closed artifacts' readings
   columns and owned event rows on the common `timeframe_secs`/`bar` identity:
   require identical base OHLCV identity values, reject conflicting or duplicate
   non-base columns, reject differing event headers, sort output rows and
   columns deterministically, and write `readings.csv`, `events.csv`, and
   `evaluation-manifest.json` with source and output SHA-256 digests.
2. Add a committed Rust example `crates/quantrule-app/examples/model_report.rs`
   to run the existing `AppService::run_model_report` use case locally for
   domain model artifacts without reintroducing the retired `report model`
   shell command.
3. Generate the five `model_dev` instrument-year trend artifacts, compose the
   volatility-ATR companion into evaluation bundles, and execute the ten
   preregistered trend claims plus their four support direction claims with
   `qr-governance improvement model-claim` (`primary-cells 150`, 2,000
   random/shuffle draws, seed 0).
4. Record observed trend wave results, limitations, and evidence in a dated
   report; no claim is accepted, no baseline is created, and
   `model:price-core@2026-12-13` / `MODEL-2026-12-15-01` stay frozen.

Excluded:

- Validation/confirmation partition access; claim acceptance; baseline changes.
- Drafting or executing other model waves in this package (WP5 continuation).
- Any change to model formulas, domain artifact columns, or `price-core`.

## 3. Decisions and assumptions

- The evaluation join is research-only; runtime artifacts remain closed slices.
- The owning model artifact supplies the claim's measurements; the volatility
  artifact supplies the single canonical ATR denominator; no formula is
  reimplemented by the evaluator.
- Output determinism is by sorted base columns, sorted non-base columns, sorted
  source labels for header provenance, and sorted event rows with deterministic
  per-timeframe event indices.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| EB-01 | Join tool | Sources validate, conflicts fail, output deterministic and order-independent | `cargo test -q -p quantrule-governance improvement::evaluation_bundle` | Tests pass | 4 evaluation_bundle tests passed; corrected-alpha/random-control tests 27 model_claim tests passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| EB-02 | Bundle generator | Example writes a domain model artifact through the app use case | `cargo run -q -p quantrule-app --example model_report` | Artifact written | Generated five trend and five volatility `model_dev` artifacts (`out-<instrument>-<year>-<line>/model`) | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| EB-03 | Trend wave | All 14 registered trend claims evaluate with nonzero entries from composed bundles | `qr-governance improvement model-claim` | Outputs written, no missing-entry error | 14 claims evaluated with nonzero entries; 10/10 primary cells failed frozen screen and retired; `CLM-0291` rerun byte-identical; report `docs/reports/2026-12-18/model-premise-trend-wave.md` | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| EB-04 | Docs and gate | Docs/changelog updated; fmt, clippy, workspace tests, governance and full gate pass | `cargo fmt --all`, `tools/gate.sh` | All pass | `cargo fmt --all -- --check` passed; `governance check ok`; `tools/gate.sh` passed full; web 335 passed | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
