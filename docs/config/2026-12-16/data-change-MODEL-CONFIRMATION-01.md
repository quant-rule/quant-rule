# Data Change — Model Confirmation Partition and RVOL Candidate Universe

- Date: 2026-12-16 (UTC)
- ID: `DATA-2026-12-16-MODEL-CONFIRMATION-01`
- Status: Partition contract approved; 2023 quality gate passed; catalog versions pending
- Owner: Data Steward / Quant Researcher (sequential pass); human approval 2026-12-16
- Workflow: [Data Lifecycle](../../workflows/data-lifecycle.md)
- Plan: [`data lifecycle expansion`](../../execution-plans/2026-12-16/program-2026-12-16-01-data-lifecycle-additional-years.md)
- Screening: [`rvol-data-lifecycle-screening.md`](../../reports/2026-12-16/rvol-data-lifecycle-screening.md)
- Quality: [`rvol-data-admission-quality.md`](../../reports/2026-12-16/rvol-data-admission-quality.md)
- Claim type: data/partition change; no outcome or edge claim

## 1. Approved change

| Field | Value |
|---|---|
| New partition | `model_confirmation` |
| Window | 2023-01-01..2023-12-31 UTC inclusive |
| Tier | `model` |
| Use | One-shot independent model magnitude confirmation after development and before strategy use |
| Holdout | false; holdout access remains `none` |
| Instruments | `EURUSD`, `XAUUSD`, `XAGUSD`, `ESANDP500`, `AAPLUSUSD`, `GOOGLUSUSD`, `NVDAUSUSD`, `TSLAUSUSD` |
| 2023 exclusion | The blanket 2023-01-01..2023-12-31 excluded window is removed; existing partition windows still exclude 2023 structurally |

The human approved the eight-instrument universe, the volume gate, and the
2023-01-01..2023-12-31 window on 2026-12-16. The proposal and evidence are in the
screening report; the approval is recorded here.

## 2. Frozen volume and quality gate

Before any RVOL outcome:

| Gate | Threshold |
|---|---|
| Zero-volume fraction | ≤ 0.1% of rows |
| Flat-candle fraction (`O == H == L == C`) | ≤ 5.0% of rows |
| Largest/smallest monthly median volume ratio | ≤ 10× |
| Largest month-to-month median step | ≤ 10× |

A candidate failing any gate is excluded for instrument-year. The threshold is
not changed after an RVOL result. `COPPERCMDUSD` fails zero volume;
`BTCUSD`, `BTCUSDT`, and `ETHUSD` fail volume stability on 2023-2024 screening.
No crypto series is admitted to this RVOL family by this change.

## 3. Distinctness and provenance

Distinctness is keyed by canonical provenance instrument identity, not bundle or
file names. The eight candidates are one FX instrument, two metals, one equity
index, and four single-name equities. The four single-name equities are
disclosed as correlated and count as one asset-class group, not four independent
asset classes.

The screening uses the existing local provider-family records. Per-file legal
and provider confirmation remains a Data Steward admission step before catalog
ingestion; this record does not manufacture a provider or legal decision.

## 4. Partition contract changes

- `data/partitions.json` adds the four new canonical instruments (`XAGUSD`,
  `AAPLUSUSD`, `GOOGLUSUSD`, `NVDAUSUSD`), adds `model_confirmation`, and clears
  `excluded_windows`.
- `quantrule-api` `ImprovementPartition` adds `ModelConfirmation` in the
  `model` tier with the 2023 window and the eight instruments.
- Qualification, manifest, program, data-service coverage, and evidence access
  consumers include the new partition; existing windows and historical records
  retain their meaning.
- `model_confirmation` is a gated one-shot model partition: the evidence-service
  access key uses the hypothesis, like the other validation partitions.

## 5. Admission status

The 2023 quality report passes all four frozen gates for all eight
instrument-years. Provider family is recorded from the existing source README
and research-use policy; no new vendor contract was made.

Still pending before an RVOL run:

- catalog ingestion and a `data_version` digest from normalized candle bytes for
  each source or approved 2023 slice;
- recording those immutable digests in the data change and partition admission
  records;
- final membership confirmation in `model_confirmation`.

No source file was edited or ingested by this record. If ingestion reveals a
defect, the plan stops as a data blocker or returns to the human; it does not
silently substitute the historical two-instrument universe.

## 6. Baseline and history

`MODEL-2026-12-15-01`, `model:price-core@2026-12-13`, existing data versions,
2018–2020 development, and 2021–2022 historical comparison are unchanged. No
RVOL outcome, model run, strategy run, or validation access occurred in this
change.
