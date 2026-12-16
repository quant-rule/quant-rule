# Model Confirmation Data Admission — 2023 Quality Report

- Date: 2026-12-16 (UTC)
- Status: Quality gate passed, normalized data versions recorded, and catalog upload completed in profile `model-confirmation-2026-12-16`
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

| Instrument | Class | Provider family | Rows | Zero vol. | Flat | Flat % | Median ratio | Max step | Gate | Normalized `data_version` |
|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| `EURUSD` | FX | Existing Dukascopy-style M1 archive | 371,105 | 0 | 6,729 | 1.81% | 1.90 | 1.69 | Pass | `sha256:ad692619a72728a7d410ebccc8b124ef74b2fda790e1163848b753abe0b4c3c5` |
| `XAUUSD` | Metals | Existing Dukascopy-style M1 archive | 352,949 | 0 | 566 | 0.16% | 3.12 | 1.84 | Pass | `sha256:c1f3b54dd6ac59b55d40993d9f08edc3e48517772c2e1c847ea0c323d58d619f` |
| `XAGUSD` | Metals | Existing Dukascopy-style M1 archive | 348,508 | 0 | 5,977 | 1.72% | 3.22 | 2.30 | Pass | `sha256:1ab086f91d5d851026153734c4f67ccac9b35419402404945cf49b05e639f80b` |
| `ESANDP500` | Equity index | Existing Dukascopy-style M1 archive | 332,216 | 0 | 8,605 | 2.59% | 8.54 | 4.89 | Pass | `sha256:aa38691bc90329159cad5dad9faf62071baa839e363e006a2d9af9c2112ac6fd` |
| `AAPLUSUSD` | Single-name equity | Existing local M1 archive | 97,049 | 0 | 0 | 0.00% | 2.15 | 2.15 | Pass | `sha256:cfe10f296b1c71197263c8ddd3d3e5b49b15ee531c056ca27995b3f16258c39f` |
| `GOOGLUSUSD` | Single-name equity | Existing local M1 archive | 97,049 | 0 | 2 | 0.00% | 1.80 | 1.80 | Pass | `sha256:8d5d0605e7e0f0800fbe565945e46e639357575c5288993c367184bd86bf26c3` |
| `NVDAUSUSD` | Single-name equity | Existing local M1 archive | 97,055 | 0 | 0 | 0.00% | 2.28 | 1.66 | Pass | `sha256:3b9d733df102290725d1c95aa250cdae4a47bf22074689d61901405b0d30c5d6` |
| `TSLAUSUSD` | Single-name equity | Existing local M1 archive | 97,050 | 0 | 0 | 0.00% | 1.77 | 1.63 | Pass | `sha256:0aac464fd9730fc90927d0d1c16e6bba6f7460c3e8215759bc53ab5cb5396847` |

Coverage spans 2023-01-02/03 through 2023-12-29 in UTC; market-closure gaps are
recorded, not filled. The full 2023 screen uses one streaming pass per file with
the same monthly-median method as the screening report.

## 4. Source and normalized identity

Approved 2023 slices were created in an external scratch directory from the
existing sources (header plus 2023 rows; no source file edited) and passed
through the data-service `ingest_file` normalization to compute their
content-addressed `data_version`:

| Instrument | 2023 slice raw SHA-256 | Candles | Canonical bytes | Normalized `data_version` |
|---|---|---:|---:|---|
| `EURUSD` | `c79705ca8cdd42269accd079a59fae429dafbf726ee3593d44b22208dd60c806` | 371,105 | 18,185,629 | `sha256:ad692619a72728a7d410ebccc8b124ef74b2fda790e1163848b753abe0b4c3c5` |
| `XAUUSD` | `4786a6503b3fd01599a301184fa4bff538199bd3abffae6394ccdb989b2e024c` | 352,949 | 19,352,286 | `sha256:c1f3b54dd6ac59b55d40993d9f08edc3e48517772c2e1c847ea0c323d58d619f` |
| `XAGUSD` | `48d76ac122791d8cae6a1a5a753eef3c3d3a578c186d7cec7511a592e09c7f7f` | 348,508 | 15,820,295 | `sha256:1ab086f91d5d851026153734c4f67ccac9b35419402404945cf49b05e639f80b` |
| `ESANDP500` | `6d6611156f3c2fb7dfd80e3d08646aa43441e914690f52eedf5b067ef0135c43` | 332,216 | 17,944,441 | `sha256:aa38691bc90329159cad5dad9faf62071baa839e363e006a2d9af9c2112ac6fd` |
| `AAPLUSUSD` | `bdbbf656b49a5f3076abe2a2c0528b29ef9fec17330440844724fa8e1f8cf17b` | 97,049 | 4,732,159 | `sha256:cfe10f296b1c71197263c8ddd3d3e5b49b15ee531c056ca27995b3f16258c39f` |
| `GOOGLUSUSD` | `800e4f8fe71cf8853a5422d5f8a7ff4728032caec1ec5c246455fd697015b871` | 97,049 | 4,757,055 | `sha256:8d5d0605e7e0f0800fbe565945e46e639357575c5288993c367184bd86bf26c3` |
| `NVDAUSUSD` | `a7771aa88fc8651f7fc785b0b2b58523c653d31f82ed56d31e520f967980f8e3` | 97,055 | 4,829,255 | `sha256:3b9d733df102290725d1c95aa250cdae4a47bf22074689d61901405b0d30c5d6` |
| `TSLAUSUSD` | `780732fe341c1ff5fb14673eb278584e2868a2e8f4bb72f5f285a7a5c50f2526` | 97,050 | 4,831,664 | `sha256:0aac464fd9730fc90927d0d1c16e6bba6f7460c3e8215759bc53ab5cb5396847` |

The coverage first/last bars are recorded in the ingest output and fall inside
2023-01-01..2023-12-31 UTC. The raw full-file SHA-256 values remain in the
screening report; the 2023 slice hashes are the admission inputs.

Provider family and legal usability are recorded from the existing
`data/sources/README.md` and repository research-use policy. No new vendor
contract, source file edit, or in-place transformation was made.

## 5. Admission status

| Step | State |
|---|---|
| Human universe/gate/partition approval | Approved 2026-12-16 |
| Quality gate (this report) | Pass for all eight 2023 instrument-years |
| Provider/legal record | Existing source-family record; no new procurement |
| Normalized `data_version` identity | Computed for all eight 2023 slices with data-service `ingest_file` |
| Catalog/object-store upload | Completed 2026-12-16 via `quantrule dataset upload` into profile `model-confirmation-2026-12-16`; 8 datasets listed with matching `data_version`, candle counts, coverage, byte sizes, and `datasets/<digest>` object keys |
| Partition membership | Contract implemented for `model_confirmation` 2023-01-01..2023-12-31 |
| RVOL outcome read | Not performed; not authorized |

Every upload returned `created: true` and the recorded `data_version` matched
the normalized digest in the table above. The active shell profile was returned
to `full-run-2026-12-09` after the upload; the confirmation datasets remain under
`model-confirmation-2026-12-16`.

The remaining precondition before an RVOL execution is the separately approved
frozen protocol/claims addendum and research execution step; this report itself
authorizes no outcome read. Any future upload mismatch or defect is a data
blocker; no substitution or threshold change is permitted.
