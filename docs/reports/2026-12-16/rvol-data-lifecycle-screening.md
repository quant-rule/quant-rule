# RVOL Data Lifecycle Screening and Candidate Universe

- Date: 2026-12-16 (UTC)
- Status: Screening only; no instrument, partition, or data version is admitted
- Owner: Data Steward / Quant Researcher (sequential pass)
- Workflow: [Data Lifecycle](../../workflows/data-lifecycle.md)
- Plan: [`data lifecycle expansion`](../../execution-plans/2026-12-16/program-2026-12-16-01-data-lifecycle-additional-years.md)
- Charter: [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- Claim type: data screening; no model, strategy, edge, or outcome claim

## 1. Boundary

This report screens existing local M1 sources for a candidate independent model
window from 2023 onward. It reads no forward outcome, computes no RVOL effect,
runs no model or strategy, and admits no source. A candidate must still pass a
Data Lifecycle data-change record, an exact data-version identity, legal/provider
confirmation, and human partition approval.

The existing accepted baseline `MODEL-2026-12-15-01`, current data versions, and
2018–2020/2021–2022 treatment are unchanged.

## 2. Method

The screen used one streaming pass per source over 2023-01-01..2025-12-31 UTC:

- rows, first/last timestamp, cadence violations, duplicate/order checks;
- zero-volume rows and empty volume fields;
- flat candles (`open == high == low == close`);
- gap counts and maximum gap;
- monthly median volume, largest/smallest monthly median ratio, and largest
  month-to-month median step.

The proposed volume gate below is a **proposal for human approval**, not an
admission decision. It follows the existing Data Lifecycle rule and the M3
monthly-median audit:

| Gate | Proposed threshold | Rationale |
|---|---|---|
| Zero-volume fraction | ≤ 0.1% of rows | A series with broad zero volume cannot support an RVOL reading |
| Flat-candle fraction | ≤ 5.0% of rows | Price-flat minutes are recorded, not silently repaired; this bounds illiquidity |
| Monthly median ratio (max/min) | ≤ 10× | The existing M3 10× step-change audit |
| Largest month-to-month median step | ≤ 10× | The same audit, stated as a step rather than a range |

A candidate failing any gate is excluded for the RVOL family. The rule is frozen
before any RVOL outcome; a failure is not re-admitted by changing a threshold.

## 3. Candidate screen (2023-2024 source data)

Rows and quality counts are for calendar 2023 and 2024; volume metrics are the
24 monthly medians. File SHA-256 is the raw local source hash, not a catalog
data version.

| Instrument | Class | Source family | 2023 rows | 2024 rows | Zero vol. | Flat | Median ratio | Max step | Screen |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| `EURUSD` | FX | Existing Dukascopy-style M1 archive | 371,105 | 372,798 | 105 | 13,440 | 3.25 | 2.37 | Candidate |
| `XAUUSD` | Metals | Existing Dukascopy-style M1 archive | 352,949 | 355,787 | 0 | 781 | 6.98 | 5.83 | Candidate |
| `XAGUSD` | Metals | Existing Dukascopy-style M1 archive | 348,508 | 354,351 | 0 | 8,687 | 4.57 | 4.11 | Candidate |
| `ESANDP500` | Equity index | Existing Dukascopy-style M1 archive | 332,216 | 334,911 | 0 | 17,595 | 8.54 | 8.01 | Candidate |
| `AAPLUSUSD` | Single-name equity | Existing local M1 archive | 97,049 | 97,557 | 0 | 1 | 3.10 | 2.59 | Candidate |
| `GOOGLUSUSD` | Single-name equity | Existing local M1 archive | 97,049 | 97,557 | 0 | 2 | 2.20 | 2.00 | Candidate |
| `NVDAUSUSD` | Single-name equity | Existing local M1 archive | 97,055 | 97,557 | 0 | 1 | 3.38 | 2.75 | Candidate |
| `TSLAUSUSD` | Single-name equity | Existing local M1 archive | 97,050 | 97,558 | 0 | 1 | 3.39 | 3.04 | Candidate |
| `BTCUSD` | Crypto | Dukascopy archive | 487,479 | 521,623 | 770 | 4,265 | 17.38 | 9.14 | Excluded: volume range >10×; large gaps |
| `BTCUSDT` | Crypto | Binance spot | 525,520 | 527,040 | 72 | 72 | 32.07 | 17.44 | Excluded: volume range/step >10× |
| `ETHUSD` | Crypto | Dukascopy archive | 476,078 | 522,806 | 0 | 7,869 | 53.63 | 29.20 | Excluded: volume range/step >10× |
| `COPPERCMDUSD` | Commodity | Existing local M1 archive | 339,114 | 342,466 | 282,843 | 25,134 | undefined | undefined | Excluded: zero volume on most rows |

The eight candidates are genuinely distinct instruments: FX (1), metals (2),
equity index (1), and single-name equities (4). They span four asset-class
groups. The four single-name equities are correlated with each other and with
the index; the report does not count them as four independent asset classes.

`GBPUSD` has only a one-month 2025 source and is not a candidate. `SOLUSD` has
only 2025 coverage and would collide with the portfolio holdout; it is excluded.
`XAGUSD`, `AAPLUSUSD`, `GOOGLUSUSD`, and `NVDAUSUSD` have no 2025 source, so a
2023–2025 window would shrink the universe to four instruments and fail the
5–10 target. A 2023-only or 2023–2024 window is therefore the viable candidate.

## 4. Proposed new partition (requires human approval)

| Field | Proposal |
|---|---|
| Name | `model_confirmation` |
| Window | 2023-01-01..2023-12-31 UTC |
| Use | One-shot independent model magnitude confirmation after development and before any strategy use |
| Instruments | The eight candidates above, subject to admission |
| Holdout | false (it is a model-tier confirmation window, not a portfolio holdout) |
| Overlap | No overlap with `model_dev` 2018–2020, `model_validation` 2021–2022, `strategy_validation` 2024, or `portfolio_holdout` 2025 |
| 2023 exclusion | Remove the blanket 2023 exclusion; all existing windows already stop at 2022 or start at 2024, so only `model_confirmation` covers 2023 |

The one-year window avoids consuming 2024, which remains the strategy and
portfolio development/validation year. The trade-off is one calendar year of
regimes; the human may instead approve 2023–2024 if the 2024 overlap is accepted
and the strategy/portfolio separation is redefined. That alternative is **not**
recommended here.

## 5. Evidence and reproducibility

The screen is deterministic: one pass per file, UTC ordering, fixed 2023-2025
filter, and the proposed gate above. The candidate raw files are:

| Instrument | Raw file | SHA-256 |
|---|---|---|
| `EURUSD` | `EURUSD_M1_2018-01-01_2024-12-31.csv` | `52dd8d1656fffdcb81921dc0dc27c175a6b74f42100c1d139eabee4142cafd50` |
| `XAUUSD` | `XAUUSD_M1_2018-01-01_2024-12-31.csv` | `819814a8be35f46ba19989850822df49df15edfb27dc0a5b838ca48d0859df4f` |
| `XAGUSD` | `XAGUSD_M1_2018-01-01_2024-12-31.csv` | `524a7b86b63daf13179f5d54918c03c1c2d73ffbfd3ebb13e2ad69f193f8e642` |
| `ESANDP500` | `ESANDP500_M1_2018-01-01_2024-12-31.csv` | `7f6a903a8afe8c4dce4e833fd433a5e022d45d72ad6eae8fb8467384d6e3385d` |
| `AAPLUSUSD` | `AAPLUSUSD_M1_2018-01-01_2024-12-31.csv` | `a17250a0b7bf42d2cdc0453ed7ed0697c569323073a182fb461cdd6d44fafc88` |
| `GOOGLUSUSD` | `GOOGLUSUSD_M1_2018-01-01_2024-12-31.csv` | `dccafeb3f7ed2707339943c51202202e7e25028d623cb485aede7ba2294d7e44` |
| `NVDAUSUSD` | `NVDAUSUSD_M1_2018-01-01_2024-12-31.csv` | `dfa5f75728252457bc5d5b71d04e6b3ee01763f0a674cf114acbfae91c203c13` |
| `TSLAUSUSD` | `TSLAUSUSD_M1_2018-01-01_2024-12-31.csv` | `f9cd667fa2bd27cde35d89c9ca21e0ae153540bd9c90c4f11498c86dee5934c4` |

These hashes identify the raw local files used for screening. A catalog data
version is assigned only after ingestion and normalization; it is not claimed
here.

## 6. Blockers and next gates

| Gate | State |
|---|---|
| Human approval of the eight-instrument universe and volume gate | Approved 2026-12-16 |
| Human approval of `model_confirmation` and removal of the blanket 2023 exclusion | Approved 2026-12-16 |
| Data Steward provider/legal record for each candidate | Pending; the existing README names the source families but is not a per-file legal record |
| Ingestion and catalog data-version assignment | Not performed |
| Partition enum/consumer implementation | Implemented 2026-12-16; `tools/gate.sh` passed |
| RVOL outcome evaluation | Not authorized and not performed |

If any candidate fails admission after the provider/quality record, the plan
stops as a data blocker rather than falling back to a two-instrument universe or
lowering the gate.

## 7. Recommended decision

The human approved the eight-instrument 2023-01-01..2023-12-31
`model_confirmation` partition and the proposed volume gate on 2026-12-16. The
partition contract is implemented. Next: Data Lifecycle provider/legal
verification, ingestion, and catalog data-version admission. Do not open 2024 or
2025 for model confirmation.
