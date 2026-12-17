# AI Transparency Log — Model Premise Screening

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `model-premise-screening`; no issue number assigned
- Record: `docs/reports/2026-12-17/model-premise-screening.md`
- Branch: `docs/model-premise-screening`

## Intent and boundary

Screen the 150-premise inventory `PROGRAM-2026-12-17-01` against the retired
10-premise, 100-premise, RVOL characterization, legacy `no_edge`, accepted
baseline, and invalidation records. Replace exact overlaps and record protocol
findings. No outcome was read, no indicator/model code changed, no claim or
baseline was accepted, and no confirmation data was accessed.

## Verification

Observed 2026-12-17: the governance check is run in the worktree before merge;
its result is recorded in the PR verification table. This is a
documentation/research-record change only.

## Learning and rejected suggestions

- Three exact retired overlaps were found and replaced: `TR-08` duplicated
  retired `CELL-02` (`adx` → `abs_return_atr`), `SE-02` duplicated retired
  `CELL-09` (`signal.opening_range_fade` direction), and `ST-03` duplicated
  legacy `level.break` structure evidence. They were not silently retained.
- Same-source claims with a different typed target or a new state condition
  were classified as new typed hypotheses with rationale, following the typed
  claim contract; no retired cell was re-registered as a variant.
- The evaluator lacks `interaction_delta`, structure `path_reaction`, and an
  indicator-state directional predictor; those gaps are recorded as
  implementation gates rather than simulated with fabricated evidence.
