# Model Baseline Revalidation — `MODEL-2026-12-24-01`

- Date: 2026-12-24 (UTC)
- Status: Revalidated; human decision recorded by instruction `aproved proceed with your recomendation`
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Change](../../workflows/model-change.md)
- Model edition: `model:price-core@2026-12-24`
- Registry: `2026-12-24.1`
- Supersedes: `MODEL-2026-12-15-01` (`model:price-core@2026-12-13`)
- Records: [original acceptance](../2026-12-15/model-baseline-acceptance.md); audit record `docs/audits/2026-12-24/whole-project-audit.md`
- Claim type: baseline revalidation; no strategy edge, EV, or profitability claim

## 1. Decision and scope

The 2026-12-24 whole-project audit (AUD-2026-12-24-01) found that model
behavior had changed under the frozen `model:price-core@2026-12-13` identity.
The human approved the audit recommendation to freeze a new edition and
revalidate/supersede the baseline (instruction `aproved proceed with your
recomendation`, 2026-12-24). This record revalidates the accepted magnitude
claim set under the new edition. The old baseline row remains as superseded
history; no historical report, claim definition, or release record was
rewritten.

## 2. Revalidation evidence

The accepted claim definitions remain `CLM-0038` (`rvol` / `CELL-15`:
`rvol_fast` → `abs_return_atr`) and `CLM-0172` (`signal.rvol_expansion` /
`CELL-57`: event → `range_atr`). Their immutable validation-registry
definitions retain their original 2026-12-15 registration metadata.
The implementation paths that compute `rvol_fast` and
`signal.rvol_expansion` are unchanged by the 2026-12-24 corrections; the model
golden fixtures and full model test suite still pin those columns and event
records.

The archived `model_validation` bundles (2021–2022, 1h, BTCUSDT and EURUSD)
were evaluated with the current `qr-governance improvement model-claim`
evaluator using the frozen protocol values (`cost-bps 0`, `seed 0`,
`primary-cells 3`, `random-draws 2000`, `min-instruments 2`):

| Cell | Claim | Verdict | Effect | Current corrected LCB | Current random p |
|---|---|---:|---:|---:|---:|
| `CELL-15-VALIDATION` | `rvol_fast` → `abs_return_atr` | pass | +0.186199 ATR | +0.104238 | n/a |
| `CELL-57-VALIDATION` | `signal.rvol_expansion` → `range_atr` | pass | +0.276027 ATR | +0.142172 | 0.00049975 |

The effects and counts match the original validation record
(`n` 18,328 / 1,168 clusters and 1,562 / 924 clusters). The confidence-bound
values differ because the accepted 2026-12-23 evaluator remediation replaced
the old cluster-contrast bound with the documented HAC Bartlett bound; both
cells continue to pass the pre-registered corrected criterion. The raw
one-shot validation numbers were not retuned, and no new validation partition
or confirmation data was accessed.

## 3. Baseline row

`MODEL-2026-12-24-01` is seeded by forward migration `0046`, with
`model_version = model:price-core@2026-12-24`, `accepted_on = 2026-12-24`,
`supersedes = MODEL-2026-12-15-01`, and the revalidated magnitude claim scope.
`docs/improvement/baselines.md`, the evidence service's memory seed, the shell
fixture, and the run/full-run records agree on five seeded model baseline rows
(three pre-reset historical rows, superseded `MODEL-2026-12-15-01`, and current
`MODEL-2026-12-24-01`).

## 4. Limits

This is a sequential AI Quant Validator pass, not an independent human or
second-agent review. It makes no profitability, directional, or cost-inclusive
edge claim. The strategy and portfolio tiers remain without accepted baselines.
