# Model Confirmation Data Admission — 2023 Quality Report

- Date: 2026-12-16 (UTC)
- Status: Quality gate passed for eight instrument-years; catalog data versions pending ingestion
- Owner: Data Steward / Quant Researcher (sequential pass)
- Workflow: [Data Lifecycle](../../workflows/data-lifecycle.md)
- Data change: [`DATA-2026-12-16-MODEL-CONFIRMATION-01`](../../config/2026-12-16/data-change-MODEL-CONFIRMATION-01.md)
- Screening: [`rvol-data-lifecycle-screening.md`](rvol-data-lifecycle-screening.md)
- Claim type: data quality report; no outcome or edge claim

## 1. Boundary

This report applies the approved frozen gate to calendar 2023 raw sources for
the eight approved `model_confirmation` instruments. It reads no forward outcome
and computes no RVOL effect. A pass here is data quality admission evidence, not
a catalog data-version assignment; ingestion and normalized-bytes digests remain
pending.

## 2. Frozen gate

| Gate | Threshold |
|---|---|
| Zero-volume fraction | ≤ 0.1% |
| Flat-candle fraction (`O == H == L == C`) | ≤ 5.0% |
| Largest/smallest monthly median volume ratio | ≤ 10× |
| Largest month-to-month median step | ≤ 10× |

## 3. Per-instrument 2023 results

| Instrument | Class | Provider family | Rows | Zero vol. | Flat | Flat % | Median ratio | Max step | Gate |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| `EURUSD` | FX | Existing Dukascopy-style M1 archive | 371,105 | 0 | 6,729 | 1.81% | 1.90 | 1.69 | Pass |
| `XAUUSD` | Metals | Existing Dukascopy-style M1 archive | 352,949 | 0 | 566 | 0.16% | 3.12 | 1.84 | Pass |
| `XAGUSD` | Metals | Existing Dukascopy-style M1 archive | 348,508 | 0 | 5,977 | 1.72% | 3.22 | 2.30 | Pass |
| `ESANDP500` | Equity index | Existing Dukascopy-style M1 archive | 332,216 | 0 | 8,605 | 2.59% | 8.54 | 4.89 | Pass |
| `AAPLUSUSD` | Single-name equity | Existing local M1 archive | 97,049 | 0 | 0 | 0.00% | 2.15 | 2.15 | Pass |
| `GOOGLUSUSD` | Single-name equity | Existing local M1 archive | 97,049 | 0 | 2 | 0.00% | 1.80 | 1.80 | Pass |
| `NVDAUSUSD` | Single-name equity | Existing local M1 archive | 97,055 | 0 | 0 | 0.00% | 2.28 | 1.66 | Pass |
| `TSLAUSUSD` | Single-name equity | Existing local M1 archive | 97,050 | 0 | 0 | 0.00% | 1.77 | 1.63 | Pass |

Coverage spans 2023-01-02/03 through 2023-12-29 in UTC; market-closure gaps are
recorded, not filled. The full 2023 screen uses one streaming pass per file with
the same monthly-median method as the screening report.

## 4. Source identity

Raw file SHA-256 values are the hashes recorded in the screening report:
`EURUSD` `52dd8d16…fafd50`, `XAUUSD` `819814a8…59df4f`, `XAGUSD`
`524a7b86…f8e642`, `ESANDP500` `7f6a903a…e3385d`, `AAPLUSUSD`
`a17250a0…4fafc88`, `GOOGLUSUSD` `dccafeb3…94d7e44`, `NVDAUSUSD`
`dfa5f757…c203c13`, and `TSLAUSUSD` `f9cd667f…e5934c4`.

Provider family and legal usability are recorded from the existing
`data/sources/README.md` and repository research-use policy. No new vendor
contract, source file edit, or in-place transformation was made.

## 5. Admission status

| Step | State |
|---|---|
| Human universe/gate/partition approval | Approved 2026-12-16 |
| Quality gate (this report) | Pass for all eight 2023 instrument-years |
| Provider/legal record | Existing source-family record; no new procurement |
| Catalog ingestion and normalized `data_version` digest | Pending |
| Partition membership | Contract implemented for `model_confirmation` 2023-01-01..2023-12-31 |
| RVOL outcome read | Not performed; not authorized |

The next Data Lifecycle step is catalog ingestion of the eight sources (or the
approved 2023 slices) to obtain their immutable `data_version` digests, then
recording those digests in the data change and partition admission records. No
substitution or threshold change is permitted if ingestion reveals a defect.
