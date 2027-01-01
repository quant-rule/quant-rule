# Model Index

- Status: Current
- Model: `model:price-core@2027-01-07`
- Registry: [`docs/registry/README.md`](../registry/README.md), version `2027-01-07.1`
- Identity contract: [`docs/architecture/identity-and-naming.md`](../architecture/identity-and-naming.md)

This folder holds the analytical model contract and the evidence that the
implementation follows it. The registry is the source of truth for indicator and
event counts; the verification matrices are generated from it.

| Contract | Status | Path |
|---|---|---|
| `price-core` model | Current; flat per-timeframe model with momentum, volatility, and risk families plus range-aware volume-profile scopes and multi-leg Fibonacci retracements, extensions, and confluence; the 2027-01-07 edition makes `chaikin_oscillator` null at and after the first zero-range or missing-volume bar through the shared AD line and evaluates `confirmed_pivot_rejection` against the latest confirmed major high and low independently with high rejection precedence on a same-bar tie; the 2027-01-06 edition fixes retest invalidation with missing/zero ATR, side-specific ELPM pressure denominators, and deduplication preservation; the 2027-01-05 edition requires value-area re-entry close inside `[VAL, VAH]` and publishes crossed boundary/band primary with close reference for Ichimoku and Bollinger events; the 2027-01-04 edition fixes `signal.cmf_cross` direction to follow the CMF cross and keys measured-move target state and once-per-target hit emission by numeric target price; the 2027-01-03 edition made `level.vwap_cross` strict on equality and published neutral direction `0` for zero transitions of `signal.vwap_slope`, `signal.obv_slope`, and `signal.profile_skew`; no baseline is accepted for this edition; the historical accepted baseline `MODEL-2026-12-25-01` remains for `model:price-core@2026-12-25` | [`2027-01-07/price-core.md`](2027-01-07/price-core.md) |
| Volume profile and Fibonacci | Current; exact allocation, scopes, structure, lifecycles, events, parameters, session-boundary and leg-scoped event rules, previous-bar ATR band semantics, value-area re-entry interval membership, neutral zero-transition `signal.profile_skew` direction, and edge cases for indicators 12 and 48 | [`2027-01-07/volume-profile-fibonacci.md`](2027-01-07/volume-profile-fibonacci.md) |
| Multi-model portfolio contracts | Current for Phase 0/1 and all 15 executable models (14 single-series plus the panel `cross-asset` line); four contract boundaries, candidate 15-line inventory, canonical OHLCV and causal availability requirements | [`2026-12-17/multi-model-contracts.md`](2026-12-17/multi-model-contracts.md) |
| Claim, evidence, and four-schema contract | Current; indicator/event/claim/evidence separation, dependency-relationship registry, grading rubric, strategy v12 validation | [`2026-12-17/claim-contract.md`](2026-12-17/claim-contract.md) |
| New OHLCV construct contracts | Current; D3/D4 decisions, canonical renamed constructs, reconstructed VWAP/profile allocation, availability/ambiguity rules | [`2026-12-17/model-constructs.md`](2026-12-17/model-constructs.md) |
| Liquidity and ELPM model contract | Current; `model:liquidity@2026-12-31` owns ELPM fixed mass, distribution, derived shares, and signal event; historical ELPM contract remains readable | [`2026-12-31/liquidity-elpm.md`](2026-12-31/liquidity-elpm.md) |
| ELPM production model contract (historical) | Superseded by the unified `liquidity` contract; original grid, outputs, availability, and conservation | [`2026-12-20/elpm.md`](2026-12-20/elpm.md) |
| ELPM anchored activity and mass contracts | Current; typed sparse activity output and exact binary64-to-`u128` conversion | [`2026-12-20/anchor-activity-and-mass.md`](2026-12-20/anchor-activity-and-mass.md) |
| ELPM Record A research design | Approved research design `ELPM-RD-001`; Record B incomplete | [`2026-12-20/elpm-research-design.md`](2026-12-20/elpm-research-design.md) |
| ELPM diagnostic claim definition | Current; descriptive claim `CLM-0448` for `anchored_price_activity`; not accepted and not strategy-eligible | [`2026-12-20/elpm-diagnostic-claim.md`](2026-12-20/elpm-diagnostic-claim.md) |
| Trend/volatility NEW indicator contracts | Current; `supertrend`, `ichimoku`, `bollinger_bands` MAD envelope, and `chaikin_volatility` formulas, availability, and events | [`2026-12-17/trend-volatility-indicators.md`](2026-12-17/trend-volatility-indicators.md) |
| Trend research wave contract | Closed on `model_dev` 2026-12-18; all primary cells retired after the frozen screen | [`2026-12-17/trend-research-wave.md`](2026-12-17/trend-research-wave.md) |
| Typed model claims | Current; direction, magnitude, risk, context, structure, and diagnostic claims; direction is one claim type | [`2026-12-14/typed-claims.md`](2026-12-14/typed-claims.md) |
| Indicator verification matrix | Current; 88 rows, generated from the evidence map | [`2026-11-06/indicator-verification.md`](2026-11-06/indicator-verification.md) |
| Event verification matrix | Current; 188 rows, generated from the evidence map | [`2026-11-06/event-verification.md`](2026-11-06/event-verification.md) |
| Indicator and parameter registry | Current; 88 indicators, 188 active events, 466 validation claims, 169 parameters | [`docs/registry/README.md`](../registry/README.md) |
| Model change workflow | Current; contract, registry, implementation, tests, validation, verification | [`docs/workflows/model-change.md`](../workflows/model-change.md) |
| Model research workflow | Current; hypothesis, pre-registration, validation boundary | [`docs/workflows/model-research.md`](../workflows/model-research.md) |
| Simulation research | Current; chart-first hindsight research consumes a recorded bundle | [`docs/workflows/simulation-research.md`](../workflows/simulation-research.md) |
| Shell HTTP tutorial | Current; the gateway client over profiles, runs, model, strategy, portfolio, research, simulation, and account verbs | [`docs/tutorials/2026-11-14/shell-http.md`](../tutorials/2026-11-14/shell-http.md) |
| Run a backtest tutorial | Current; the distributed stack through the browser and `make` | [`docs/tutorials/2026-11-12/01-run-a-backtest.md`](../tutorials/2026-11-12/01-run-a-backtest.md) |
| Verify determinism tutorial | Current; the canonical digest and a repeat run | [`docs/tutorials/2026-11-12/02-verify-determinism.md`](../tutorials/2026-11-12/02-verify-determinism.md) |
| Stage to backtest tutorial | Current; model, strategy, and portfolio stages to a promoted coupled run | [`docs/tutorials/2026-11-17/stage-to-backtest.md`](../tutorials/2026-11-17/stage-to-backtest.md) |

The pre-`price-core` model contracts and research records are in Git history.
They are not current contracts and are not linked from this index.
