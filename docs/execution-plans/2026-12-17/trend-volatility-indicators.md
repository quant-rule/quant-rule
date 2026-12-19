# Trend and Volatility NEW Indicators — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Approved: Human, 2026-12-17 (UTC), instruction `aprove proceed`
- Verified: Sequential same-agent verifier pass, 2026-12-17 (UTC); full gate and governance check passed; not independent external review
- Claim type: Behaviour Claim
- Plan and AI log: `docs/execution-plans/2026-12-17/trend-volatility-indicators.md`, `docs/ai-transparency-log/2026-12-17/trend-volatility-indicators.md`
- Workflow: [Model Change](../../workflows/model-change.md) + [Model Research](../../workflows/model-research.md)
- Records: `PROGRAM-2026-12-17-01` (`trend` TR-09/TR-10; `volatility` VO-09/VO-10)
- Contracts: [`multi-model-contracts.md`](../../model/2026-12-17/multi-model-contracts.md), [`trend-volatility-indicators.md`](../../model/2026-12-17/trend-volatility-indicators.md)

## 1. Intent

Implement the four `NEW` indicators required by the approved `trend` and
`volatility` premises before their wave can be chartered: `supertrend`
with `signal.supertrend_flip`, `ichimoku` with
`signal.ichimoku_cloud_break`, `bollinger_bands` with
`signal.bollinger_breakout`, and `chaikin_volatility`. The engine remains pure
and causal; `model:price-core@2026-12-13` formulas and accepted baseline
`MODEL-2026-12-15-01` are not changed by this implementation.

## 2. Scope

- Add fixed-parameter registry entries, source codes, event codes, and
  validation claims (pending at the 2026-12-17 plan date; later evaluated and
  closed with no accepted claim).
- Implement deterministic OHLCV readings and event detectors with causality,
  determinism, golden, and edge tests.
- Publish new columns only through domain artifacts; preserve the legacy
  `readings.csv` header.
- Add the formula/event contract and MAD ADR for `bollinger_bands` because
  square-root/standard-deviation operations are outside the signal-path
  arithmetic set.
- Update verification evidence/matrices, docs, changelog, and AI log.

Excluded: other `NEW` indicators, evaluator extensions, claim/config freezing,
any outcome run, confirmation data, or baseline acceptance.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V-01 | Contracts/ADR | Exact formulas, inputs, availability, events, and MAD decision documented | Review `docs/model/2026-12-17/trend-volatility-indicators.md`, `docs/adr/2026-12-17/bollinger-mad.md` | Present | Present | Pass | Agent | 2026-12-17 | |
| V-02 | Registry/codes | 4 active indicators, 3 active events, sources/parameters, validation and verification resolve | `cargo run --quiet -p quantrule-governance -- check --all`; `verification build` | `governance check ok` | 56 indicators / 157 events; `governance check ok` | Pass | Agent | 2026-12-17 | |
| V-03 | Engine tests | Golden, causality, determinism, edge, and event row tests pass | `cargo test -p quantrule-model` | Pass | 579 lib + integration tests pass | Pass | Agent | 2026-12-17 | |
| V-04 | Artifact boundary | New columns present in domain artifacts and absent from legacy header | `cargo test -p quantrule-app artifact::model_bundle` | Pass | 23 tests pass | Pass | Agent | 2026-12-17 | |
| V-05 | Full gate | Format, clippy, workspace tests, docs, governance, web | `tools/gate.sh` | Pass | Pass | Pass | Agent | 2026-12-17 | Full gate passed; web 335 pass |
