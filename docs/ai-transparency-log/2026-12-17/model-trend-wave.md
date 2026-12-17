# AI Transparency Log — Trend Claim Wave

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `model-trend-wave`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/model-trend-wave.md`
- Branch: `feat/model-trend-wave`

## Intent and boundary

Prepare the ten approved `trend` premises (`TR-01`..`TR-10`) for research
evaluation: extend claim validation and the typed-claim evaluator for
indicator-state direction and composite/alignment state conditions, register
the trend claims pending, and create the missing `PROGRAM-2026-12-17-01`
preregistration files. No outcome was read, no claim accepted, and
`model:price-core@2026-12-13` was not changed.

## Verification

Observed 2026-12-17: `cargo test -q -p quantrule-governance --lib` 372
passed; `cargo test --workspace --no-fail-fast` passed; `cargo clippy
--workspace --all-targets -- -D warnings` passed; `RUSTDOCFLAGS="-D warnings"
cargo doc --workspace --no-deps` passed; `qr-governance check --all` printed
`governance check ok`; `tools/gate.sh` passed full (web 335 passed). Claims
are registered pending and ineligible for strategy selection; no outcome was
read and no claim or baseline was accepted.

## Learning and rejected suggestions

- Registering the remaining 140 premises would fabricate claims against
  unimplemented indicators/events; the wave was limited to `trend`.
- Evaluating direction claims from an arbitrary `prediction.csv` hid the event
  and indicator-state sources; event-derived and sign-derived predictions use
  published availability and readings directly.
- Treating aligned/agreement conditions as a single state-value gate would
  mis-state the premises; `match_prediction` clauses compare state sign with
  the direction being evaluated.
- Main advanced concurrently with the multi-model completion work while this
  branch was in progress. The merge kept the main `interaction_delta`,
  `path_reaction`, indicator-state direction, four-schema, and orchestration
  implementations, renumbered the trend claims to `CLM-0289`..`CLM-0300`, kept
  the main 150-cell inventory `claims.json`, and moved the trend registration
  details to `trend-protocol.json`. Duplicate or conflicting claim IDs were
  rejected rather than reused.
