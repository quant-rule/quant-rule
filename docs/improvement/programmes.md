# Programmes

- Date: 2026-12-12 (UTC)
- Updated: 2026-12-17 (UTC) with the RVOL methodology advisory
- Status: Current; `PROGRAM-2026-12-31-01` is closed `no_edge` with both ELPM cells retired; no claim or baseline accepted
- Charter template: [`docs/governance/2026-11-04/program-charter-template.md`](../governance/2026-11-04/program-charter-template.md)
- Mandate: [`docs/governance/2026-11-04/research-mandate.md`](../governance/2026-11-04/research-mandate.md)
- Claim type: programme registry; no edge claim

A programme is a premise plus a bounded set of pre-registered hypotheses. A
programme starts only after the human approves its charter. There is no active
programme after the 2026-12-12 reset.

The model-amplification programme
[`PROGRAM-2026-12-14-01`](../governance/2026-12-14/model-amplification.md) was
approved on 2026-12-14 and closed `no_edge`. `CELL-03` (POC cross in
`context_code=1`) passed the exploratory screen but failed the one-shot
`model_validation`: +1.89% lift, -1.49% LCB, random p 0.1658, shuffle p 0.1229.
The cell is retired; no baseline is accepted. The records are
[`model-amplification-campaign.md`](../reports/2026-12-14/model-amplification-campaign.md)
and [`cell-03-validation.md`](../reports/2026-12-14/cell-03-validation.md).

The ten-premise exploratory programme
[`PROGRAM-2026-12-15-01`](../governance/2026-12-15/model-ten-premise-campaign.md)
closed `development_only` on 2026-12-15. `CELL-10` (`rvol_regime=1` on
`signal.momentum_zero_cross`) passed the exploratory `model_dev` screen: 322
entries, state lift +9.86%, LCB +2.14%, increment +8.25%, grade A at corrected
alpha 0.005, two positive instruments. Its one-shot validation preflight on
`model_validation` was underpowered: 162 eligible entries < 200 minimum, so
outcomes were not evaluated. No baseline is accepted and the strategy tier
remains closed. The evidence is
[`model-ten-premise-campaign.md`](../reports/2026-12-15/model-ten-premise-campaign.md)
and [`cell-10-validation.md`](../reports/2026-12-15/cell-10-validation.md).

The hundred-premise continuation
[`PROGRAM-2026-12-15-02`](../governance/2026-12-15/model-hundred-premise-campaign.md)
evaluated `CELL-11`..`CELL-100` on `model_dev` with cumulative 100-cell
Bonferroni correction (alpha 0.0005). Three development candidates passed the
screen: `CELL-15` `rvol_fast` magnitude, `CELL-52` `bars_since_low` magnitude,
and `CELL-57` `signal.rvol_expansion` event magnitude. One-shot validation on
`model_validation` 2021–2022 with three-cell Bonferroni correction (alpha
0.01667) passed `CELL-15` and `CELL-57` and retired `CELL-52` on the corrected
lower bound. The human accepted the validated claim set as model baseline
`MODEL-2026-12-15-01` on 2026-12-15 and the claims are registered in
`docs/registry/validation.json`; no strategy or portfolio baseline is accepted
and no strategy run is submitted. The evidence is
[`model-hundred-premise-campaign.md`](../reports/2026-12-15/model-hundred-premise-campaign.md),
[`model-hundred-premise-validation.md`](../reports/2026-12-15/model-hundred-premise-validation.md),
and
[`model-baseline-acceptance.md`](../reports/2026-12-15/model-baseline-acceptance.md).
The first post-baseline strategy hypothesis
[`STRATEGY-2026-12-15-01`](../governance/2026-12-15/strategy-rvol-expansion-charter.md)
tested the 1h `signal.rvol_expansion` follow rule on `strategy_dev` 2018–2022
across BTCUSD, ETHUSD, and EURUSD (15 annual cells, 6 bps round trip). The
pre-registered development gate failed: pooled net P&L -$8,032.28
(-5.3549%), profit factor 0.8584, 4/15 cells positive, 1/3 instruments
positive, 0/5 annual slices positive, and 14/15 cells halted. The hypothesis is
retired; the 9 bps sensitivity and `strategy_validation` 2024 were not opened,
and no strategy baseline exists. The evidence is
[`strategy-rvol-expansion-result.md`](../reports/2026-12-15/strategy-rvol-expansion-result.md).
The 15 v3 records remain `submitted` pending the human `no-edge` decision.

The model-change research programme
[`PROGRAM-2026-12-16-01`](../governance/2026-12-16/model-rvol-characterization.md)
was closed `no_edge` on 2026-12-16 after the approved amended protocol ran on
14 admissible 2018–2020 year-slice model bundles: no cell passed (12 failed
claims retired, 14 underpowered claims remain pending/unvalidated). The
candidate edition `model:price-core@2026-12-16` did not replace the then-accepted
baseline `MODEL-2026-12-15-01` (successively superseded by `MODEL-2026-12-24-01` and `MODEL-2026-12-25-01`); `model_confirmation` validation access was not
opened. The closeout is
[`rvol-characterization-closeout.md`](../reports/2026-12-16/rvol-characterization-closeout.md)
and the development evidence is
[`rvol-characterization-development.md`](../reports/2026-12-16/rvol-characterization-development.md).
The diagnosis driving it is
[`ASSESS-2026-12-15-04`](../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md).
On 2026-12-17 the append-only
[RVOL methodology advisory](../reports/2026-12-17/rvol-characterization-methodology-advisory.md)
qualified that closeout: the historical `no_edge` decision stands, but the 12
failed cells are not confirmatory negatives and the 14 underpowered cells were
not evaluated because the frozen evaluator did not implement the sound
protocol. No claim is upgraded, the accepted baseline is unchanged, and the
separate v2 evaluator does not retroactively validate the old results.
The four implementation plans under `docs/execution-plans/2026-12-16/` remain
the tooling/governance record; there is no active programme.

The approved model-premise research-specification inventory
[`PROGRAM-2026-12-17-01`](../governance/2026-12-17/model-premise-campaign.md)
records 150 premises (10 per each of the 15 candidate domain models) for the
multi-model campaign and future Expert Assessment evidence. The
[`model-premise-screening.md`](../reports/2026-12-17/model-premise-screening.md)
record completes the retired-evidence screen and replaces three exact overlaps
(`TR-08`, `SE-02`, `ST-03`). The trend wave was
evaluated once on `model_dev` on 2026-12-18 under `trend-protocol.json`; all
ten primary cells and four support claims failed the frozen screen and are
retired (`docs/reports/2026-12-18/model-premise-trend-wave.md`). The remaining
14 model waves were frozen and evaluated once on `model_dev` under their
protocols on 2026-12-18 (147 registerable primary/support claims
mechanically observed: 0 development pass, 138 fail, 5 insufficient, 4
evaluator stop; final closure: 103 remaining premises development-resolved and
37 human-approved retired outcomes without new evidence: 21 pre-outcome, 12
claim-mismatch/overlap, 4 evaluator stop; all 150 premises have final
dispositions; strategy research formally closed `no_eligible_baseline/no_edge`;
Phase 7 remains on frozen `price-core` with no migration/release;
`docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md`). No claim is
accepted, no model baseline changed, and no confirmation or validation
partition was accessed. The 15 executable domain artifacts are 14 single-series
lines including the unified ELPM `liquidity` line plus the `cross-asset` panel
path (the `liquidation-pressure` line was merged into `liquidity` in v2.6.0),
the wave-two indicators/events and evaluator support are implemented, and exact cell
configs are frozen under `config/research/PROGRAM-2026-12-17-01/`. Wave-one
`trend`/`volatility` indicators (`supertrend`, `ichimoku`, `bollinger_bands`
MAD, `chaikin_volatility`) are implemented; their validation waves were
evaluated and closed with no accepted claim, consistent with the final closure
above.

The closed ten-premise verification campaign
[`PROGRAM-2026-12-20-01`](../governance/2026-12-20/model-verification-ten-premise-campaign.md)
evaluated ten previously untested typed event premises once on `model_dev` on
2026-12-20 under the cumulative 897-opportunity Bonferroni correction
(`alpha = 0.05/897`). All ten cells failed the pre-registered campaign screen
and are retired: `CELL-04` (`signal.volatility_asymmetry_high` magnitude
`abs_return_atr`) had a nominal 95% pass (`effect +0.2408 ATR`, LCB `+0.0023`)
but failed the corrected bound (`-0.2496`) and control p (`0.00535`); all other
cells failed the nominal evaluator verdict. No claim was accepted, no model
baseline changed, no validation or confirmation partition was accessed, and
ELPM remained diagnostic-only with Record B incomplete. The evidence is
[`model-verification-premise-campaign.md`](../reports/2026-12-20/model-verification-premise-campaign.md)
and `docs/reports/2026-12-20/model-verification-results/`.

The balance-price ten-premise campaign
[`PROGRAM-2026-12-28-01`](../governance/2026-12-28/balance-price-ten-premise-campaign.md)
was pre-registered for exploratory model-tier premises using the diagnostic
`balance_price` constructs frozen in `model:price-core@2026-12-29` / registry
`2026-12-29.1`. After the prerequisite Model Change, five fresh `model_dev`
evaluation bundles were composed and ten cells were evaluated once under the
cumulative 907-opportunity correction (`alpha = 0.05/907`). `CELL-01`..`CELL-09`
all failed the pre-registered screen and `CELL-10` is an evaluator stop
(`interaction_delta` had no out-of-state entries in its frozen state gate); all
ten cells are retired, the programme closed `no_edge`, and no claim or baseline
was accepted and no validation, confirmation, strategy, or portfolio partition
was opened. The evidence is
[`balance-price-ten-premise-campaign.md`](../reports/2026-12-28/balance-price-ten-premise-campaign.md)
and `docs/reports/2026-12-28/balance-price-results/`.

The liquidity/ELPM development screen
[`PROGRAM-2026-12-31-01`](../governance/2026-12-31/liquidity-elpm-screen.md)
was pre-registered before outcome read for two claims on the unified
`model:liquidity@2026-12-31` surface. Five `model_dev` evaluation bundles were
composed from the closed `liquidity` and `volatility` artifacts using the
declared ELPM grids. Under the cumulative 960-opportunity correction,
`CELL-01` (indicator magnitude) failed and `CELL-02` (event direction) is an
evaluator stop because EURUSD-2018 had no code-192 predictions; both cells are
retired, the programme closed `no_edge`, and no claim or baseline was accepted.
The evidence is
[`liquidity-elpm-development-screen.md`](../reports/2026-12-31/liquidity-elpm-development-screen.md)
and `docs/reports/2026-12-31/liquidity-elpm-results/`.

Pre-reset programme charters and run records were purged from the current tree.
They remain in Git history and are not current evidence.
