# Data Change DATA-2026-12-14-BTCUSDT-MODEL-DEV-01

- Date: 2026-12-14 (UTC)
- Status: Active
- Owner: Data Steward
- Workflow: [data-lifecycle.md](../../workflows/data-lifecycle.md)
- Claim type: data lifecycle; no model, strategy, or edge claim

## Source

| Field | Value |
|---|---|
| Provider | Binance public spot archive |
| Instrument | `BTCUSDT` (BTC spot vs USDT) |
| Timeframe | 1m source; derived 1h |
| Coverage | 2018-01-01..2025-12-31 |
| Cadence | 1m |
| Data version | `binance-spot-btcusdt-m1-2018-01-01_2025-12-31-v1` |
| Local file | `data/sources/BTCUSDT_M1_2018-01-01_2025-12-31.csv` |
| SHA-256 | `46af1a54a82a809cc4eb8e14ddda9dfbe04c0670ad143faaaad1c2bf7fb7c1b1` |
| Rows | 4,199,615 |
| Existing record | [`DATA-2026-11-09-BINANCE-BTCUSDT-01`](../2026-11-09/data-change-BINANCE-BTCUSDT-01.md) |

The source was already admitted for cross-venue robustness. This change adds it
to the model-tier partitions; it is not spliced into BTCUSD.

## Quality

| Check | Result |
|---|---|
| Header | `Date,Open,High,Low,Close,Volume` |
| Parse | all rows parse |
| Order | strictly increasing; 0 out-of-order |
| Duplicates | 0 |
| Gaps | 31; 8,065 missing minutes; longest 2,010 minutes from 2018-02-08 00:28 to 2018-02-09 09:59 UTC |
| Zero volume | 307 flat zero-volume bars |
| Coverage, full 1h | 2018 99.201%; 2019 99.635%; 2020 99.727% |
| Volume unit stability | not used for the Phase 0 directional test; the source record remains the cross-venue admission |

The full 1h coverage clears the 95% dense-source gate in every model_dev year.
The 2018-02 gap is recorded, not filled.

## Partition

| Field | Value |
|---|---|
| Partition | `model_dev`, `model_validation` |
| Instruments added | `BTCUSDT` |
| Instruments removed | `BTCUSD`, `XAUUSD`, `ESANDP500` from `model_dev` and `model_validation` |
| Aliases | no new alias; `BTC` still resolves to `BTCUSD` |
| Holdout | unchanged |

`BTCUSD` remains the USD series in the strategy and portfolio partitions. The
model-tier replacement is explicit: the dense USDT series is a different
instrument, not a repaired BTCUSD series.

## Admissibility

| Rule | Result |
|---|---|
| 24×7 full 1h coverage at least 95% | BTCUSDT 99.201/99.635/99.727% passes; BTCUSD 60.7/78.3/88.8% fails |
| Session-bound full 1h coverage at least 95% under the declared calendar | EURUSD 98.4/97.3/93.5% before holidays; 2020 is below the gate, so EURUSD 2020 is excluded from the Phase 0 rerun |
| Session-bound full 1h coverage at least 95% under the declared calendar | XAUUSD 91.7/87.1/93.3% before holidays fails; excluded |
| Declared session calendar | ESANDP500 has none; its span coverage is 24.1/23.8/49.5%, so it fails and is excluded |

The Phase 0 rerun therefore uses BTCUSDT 2018-2020 and EURUSD 2018-2019. The
EURUSD 2020 exclusion is conservative: the 93.5% raw session coverage may rise
once the holiday calendar is recorded, but the holiday record is not present in
this change.

## Affected baselines

| Baseline | Action |
|---|---|
| Accepted model baselines | None accepted; no re-baseline |
| Strategy or portfolio baselines | None accepted |
| Phase 0 diagnosis 2026-12-14 | The original data-gate diagnosis remains; the rerun is a new record |

## Records

- Data contract: [`data-v3.md`](../2026-10-30/data-v3.md)
- Partition file: [`data/partitions.json`](../../../data/partitions.json)
- Quality record: [`model-dev-data-validation.md`](../../reports/2026-12-14/model-dev-data-validation.md)
- Baseline registry: [`baselines.md`](../../improvement/baselines.md)
- Invalidation: [`INVALIDATIONS.md`](../../improvement/INVALIDATIONS.md)
- Changelog row: `CHANGELOG.md` Unreleased Changed
- AI log: [`data-lifecycle-btcusdt-model-dev.md`](../../ai-transparency-log/2026-12-14/data-lifecycle-btcusdt-model-dev.md)
