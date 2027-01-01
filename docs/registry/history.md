# Current-Architecture History Index

- Date: 2026-12-30 (UTC)
- Status: Current boundary after the identity and model-family reset
- Purpose: record the reset and point to Git history for retired artifacts

## 1. Current surface

The working product keeps the current flat model `model:price-core@2027-01-07`
and the current domain model `model:liquidity@2026-12-31` (ELPM unified into
`liquidity`). The registry is version `2027-01-07.1`; the flat contract is
[`docs/model/2027-01-07/price-core.md`](../model/2027-01-07/price-core.md) and
the liquidity contract is
[`docs/model/2026-12-31/liquidity-elpm.md`](../model/2026-12-31/liquidity-elpm.md).
Version `2027-01-07.1` fixes `chaikin_oscillator` zero-range/missing-volume AD
null semantics through the shared accumulation/distribution line and
`confirmed_pivot_rejection` latest confirmed high/low selection with bearish
high rejection precedence on a same-bar tie (88 indicators, 188 active events,
466 claims, 169 parameters); the prior record
Version `2027-01-06.1` fixes retest boundary invalidation with missing/zero ATR,
side-specific ELPM pressure denominators, and event deduplication primary and
availability preservation; the prior record
Version `2027-01-05.1` moves ELPM under `liquidity`, adds four derived pressure
readings, `signal.liquidation_pressure_imbalance` (code 192/source 95), three
fixed parameters, and pending claims `CLM-0465`/`CLM-0466` (88 indicators, 188
active events, 466 claims, 169 parameters). The prior flat record
`2027-01-04.1` required `level.profile_va_reentry` close inside `[VAL, VAH]`
and published Ichimoku/Bollinger crossed boundary/band primary with close
reference (88 indicators, 187 active events, 464 claims, 166 parameters);
`model:price-core@2027-01-04` / registry `2027-01-03.1` fixed
`signal.cmf_cross` direction to follow the CMF cross and keyed measured-move
target state and once-per-target hit emission by numeric target price;
`model:price-core@2027-01-03` / registry `2027-01-02.1` made
`level.vwap_cross` strict on equality and published neutral direction `0` for
zero transitions of `signal.vwap_slope`, `signal.obv_slope`, and
`signal.profile_skew`; `model:price-core@2027-01-02` / registry
`2027-01-01.1` makes `signal.profile_session_va_acceptance` emit once per
consecutive-close streak and clarifies one reaction per retracement test episode;
`model:price-core@2027-01-01` / registry `2026-12-31.1` fixes previous-bar band
ATR evaluation and expires Fibonacci reaction/break episodes through missing or
non-positive ATR; `model:price-core@2026-12-31` / registry `2026-12-30.1` corrected Fibonacci
leg-identity event state and session-boundary profile event semantics and added
indicator claims `CLM-0463`..`CLM-0464`; `model:price-core@2026-12-30` / registry `2026-12-29.2` added
range-aware volume-profile scopes and multi-leg Fibonacci measurements with 12
new events, 12 fixed parameters, and claims `CLM-0451`..`CLM-0462` (88
indicators, 187 active events, 462 claims, 166 parameters) and remains
historical; `model:price-core@2026-12-29` and registry `2026-12-29.1` remain
historical. Version `2026-12-29.1` added the seven derived diagnostic `balance_price`
readings, the diagnostic `level.balance_price_test` event, two fixed
parameters, and claim `CLM-0450` (88 indicators, 175 active events, 450 claims,
154 parameters); the constructs remain not strategy-readable. Version
`2026-12-28.1` added the diagnostic `balance_price` volume-profile median
reading and claim `CLM-0449` (88 indicators, 174 active events, 449 claims, 152
parameters) without events, new parameters, or strategy eligibility; the
`2026-12-28` contract and `model:price-core@2026-12-28` edition remain
historical. Version `2026-12-25.1` froze the 2026-12-25 audit correction set
and bumped the changed indicator/event implementation revisions; the
`2026-12-24` contract and `model:price-core@2026-12-24` edition remain
historical. Version `2026-12-24.1` froze the audited model corrections under the 2026-12-24 edition and bumped the changed indicator/event implementation revisions; the
2026-12-13 contract remains historical.
Version `2026-12-17.1` added the wave-one `trend`/`volatility` indicators and
events (`supertrend`, `ichimoku`, `bollinger_bands` MAD, `chaikin_volatility`)
with the additive gate disabled on the frozen `price-core` path; version `2026-12-17.2` adds the wave-two candidate-model OHLCV readings, events, construct claims, and claim relationship registry (86 indicators, 174 active events, 300 claims, 145 parameters), still gated away from the frozen `price-core` output; validation records were extended on 2026-12-18 to 447 with the remaining 14 wave protocol/support claims `CLM-0301`..`CLM-0447`; version `2026-12-20.1` adds the diagnostic ELPM indicator `anchored_price_activity`, the `liquidation_pressure` taxonomy, the additive typed sparse output contract, and claim `CLM-0448` (87 indicators, 174 active events, 448 claims, 152 parameters), still diagnostic-only and strategy-ineligible; version
`2026-12-13.1` promotes the London opening-range breakout and fade to
coupled `signal` events and keeps the rest of the session family spec-only.
Version `2026-12-12.2` retired four duplicate level-break events and marked the
cross-asset and session families as spec-only diagnostics; `2026-12-12.1` is the
prior active-event surface.

The current surface is:

| Path | Why |
|---|---|
| `crates/quantrule-data/**` | Data engine |
| `crates/quantrule-model/**` | Model engine and registry-backed readings/events |
| `crates/quantrule-backtest/**` | Execution, portfolio, and generic strategy engines |
| `crates/quantrule-app/**` | Shared application use cases |
| `crates/quantrule-*/**` | Contracts, runtime, services, governance, shell |
| `docs/registry/**` | Registry, validation, verification, this boundary |
| `docs/model/2027-01-07/**` | Current flat price-core contracts |
| `docs/model/2026-12-31/liquidity-elpm.md` | Current liquidity/ELPM domain contract |
| `docs/model/2027-01-06/**` | Historical 2027-01-06 model contract |
| `docs/model/2027-01-05/**` | Historical 2027-01-05 model contract |
| `docs/model/2027-01-04/**` | Historical 2027-01-04 model contract |
| `docs/model/2027-01-03/**` | Historical 2027-01-03 model contract |
| `docs/model/2027-01-02/**` | Historical 2027-01-02 model contract |
| `docs/model/2027-01-01/**` | Historical 2027-01-01 model contract |
| `docs/model/2026-12-31/**` | Current liquidity/ELPM and historical price-core contracts |
| `docs/model/2026-12-30/**` | Historical 2026-12-30 model contract |
| `docs/model/2026-12-29/**` | Historical 2026-12-29 model contract |
| `docs/model/2026-12-28/**` | Historical 2026-12-28 model contract |
| `docs/model/2026-12-25/**` | Historical 2026-12-25 model contract |
| `docs/model/2026-12-24/**` | Historical 2026-12-24 model contract |
| `docs/model/2026-11-06/**` | Current generated verification matrices |
| `docs/architecture/**`, `docs/workflows/**`, `docs/config/**`, `docs/manual/**` | Current system and user documentation |

## 2. Reset

On 2026-12-12 the pre-`price-core` model contracts, model research families,
strategy research charters, old run records, and their config trees were purged
from the current tree. The retired identities included the `M1.x`, `M2.x`–`M4.x`,
`MR5.x`–`MR7.x`, `SR1`–`SR13`, and `SBE-01` forms.

The purge and the feature share commit `4e3bdcf9`; it is not an isolated purge
commit. The generated manifest listed 2,340 paths and the commit changed 2,650
files including the feature additions. The commit message does not carry the
directory and count manifest; this file records it. Reverting `4e3bdcf9`
reverts the whole feature, not only the purge; recover one path from
`4e3bdcf9^:<path>` when only that file is wanted.

The repository's `docs/audits/`, `docs/refactors/`,
`docs/execution-plans/`, `docs/ai-transparency-log/`, `docs/releases/`,
`docs/adr/`, `docs/architecture/`, `docs/workflows/`, `docs/manual/`,
`docs/tutorials/`, and `docs/port-parity/` trees remain historical records and
were not rewritten.

## 3. Recovery

A retired artifact is recovered from Git history, not from the current tree.
The current tree does not parse a retired identity: a config carrying `M1.3`,
`E1.0`, `P1.0`, `POL1.0`, `S1.0`, `SR13`, or `SBE-01` is rejected.

## 4. Boundary

This file records where the current surface begins. It is not a current model,
strategy, or run contract. Current contracts live in the paths named in section
1.
