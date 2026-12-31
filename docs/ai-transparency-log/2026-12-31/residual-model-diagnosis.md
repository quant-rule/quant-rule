# Residual Model-Feature Phase 0 Diagnosis — AI Transparency Log

- Date: 2026-12-31 (UTC)
- Tool: OpenCode (deepseek-v4.1-flash)
- Workflow: Model Research (`docs/workflows/model-research.md`)
- Status: Complete; exploratory diagnosis recorded; no code or model behavior change
- Report: [`docs/reports/2026-12-31/residual-model-diagnosis.md`](../../reports/2026-12-31/residual-model-diagnosis.md)

## Intent and boundary

After the human instruction `APROVE PROCEED` on 2026-12-31 confirmed proceeding
with the next research premise, I screened the remaining untested features of
`model:price-core@2027-01-05` on `model_dev`. The work was read-only with respect
to the model and repository behavior, opened no validation or strategy
partition, and accepted no claim or baseline.

## Work performed

- Rebuilt the five current-edition 1h evaluation bundles from the restored
  admitted sources and verified their readings/events manifests.
- Screened the 12 new volume-profile/Fibonacci events (`180..191`) as
  direction and event-vs-non-event `range_atr` magnitude claims, and checked the
  14 pending registered claims `CLM-0451`..`CLM-0464`.
- Screened seven new reading states as magnitude claims and two volume-profile
  states as direction claims.
- Applied the cumulative search-ledger correction (950 opportunities) and
  recorded all 43 exploratory tests, including failures and the four invalid
  context-claim definitions.

## Verification and evidence

- Artifacts are under `/home/zantgo/quant-rule-data/tmp/phase0-2027-01-05/` and
  `/home/zantgo/quant-rule-data/tmp/phase0-current/diag/`.
- All `model-claim` runs reported `verdict=fail` / `campaign_verdict=fail`; no
  cell passed and no candidate exists.
- No model, registry, config, or code file was changed; no validation or
  confirmation partition was read.

## Learning and corrections

- The earlier `profile_va_acceptance`, Fibonacci, and volume-profile event
  screens and the new reading-state screens show no event-timed directional
  candidate; the only positive nominal cell (`R-01`) fails the control and
  corrected bound.
- Registered event-context claims `CLM-0452`..`-0455` and `-0457` evaluate the
  same `poc_distance_atr` state regardless of their stated event subject; they
  must not be treated as event-specific evidence.
- The residual feature set is retired as `no_edge`; a future attempt requires a
  new premise and charter, not a retuned variant.
