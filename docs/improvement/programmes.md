# Programmes

- Date: 2026-12-12 (UTC)
- Updated: 2026-12-16 (UTC) with the proposed RVOL characterization charter
- Status: Current; no active programme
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

The model-change research charter
[`PROGRAM-2026-12-16-01`](../governance/2026-12-16/model-rvol-characterization.md)
is **Approved as a research specification, Revision 2** (human, 2026-12-16,
instruction `aproved proceed`); prerequisite implementation plans remain
pending. It characterizes the accepted RVOL magnitude claims (`rvol_fast` and
`signal.rvol_expansion`) across predefined value groups, incremental
information, four forward intervals, and native-timeframe 15m/1h portability on
a separately versioned candidate; the approval authorizes no model
implementation, registry migration, data ingestion, research run, validation
access, or baseline change. The diagnosis driving it is
[`ASSESS-2026-12-15-04`](../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md).
Four separate implementation plans under `docs/execution-plans/2026-12-16/`
are **Proposed** and awaiting their own approvals: typed strategy consumption,
immutable claim registry, inference and evidence tooling, and data lifecycle
with additional validation years. None authorizes implementation or research
execution. There is no active programme.

Pre-reset programme charters and run records were purged from the current tree.
They remain in Git history and are not current evidence.
