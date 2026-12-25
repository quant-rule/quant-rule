# Model Baseline Revalidation — `MODEL-2026-12-25-01`

- Date: 2026-12-25 (UTC)
- Status: Revalidated; human decision recorded by instruction `aproveproceed`
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Change](../../workflows/model-change.md)
- Model edition: `model:price-core@2026-12-25`
- Registry: `2026-12-25.1`
- Supersedes: `MODEL-2026-12-24-01` (`model:price-core@2026-12-24`) and the prior `MODEL-2026-12-15-01` (`model:price-core@2026-12-13`)
- Records: [previous revalidation](../2026-12-24/model-baseline-revalidation.md); [original acceptance](../2026-12-15/model-baseline-acceptance.md); audit record `docs/audits/2026-12-25/whole-project-audit.md`
- Claim type: baseline revalidation; no strategy edge, EV, or profitability claim

## 1. Decision and scope

The 2026-12-25 audit remediation changed five model measurement behaviors under
the prior `model:price-core@2026-12-24` identity: `opening_range_extension`
completion gating, sticky measured-move target state/single target-hit,
strict TSI/Force Index zero-cross signs, registered `band_atr` for
`equal_highs_lows`, and missing-RVOL suppression for `signal.profile_va_breakout`.
The human approved the WP-02 model-edition freeze and baseline revalidation
(instruction `aproveproceed`, 2026-12-25). This record freezes the new edition
as `model:price-core@2026-12-25` with registry `2026-12-25.1` and revalidates
the accepted magnitude claim set. The old baseline rows remain as superseded
history; no historical report, claim definition, or release record was
rewritten.

## 2. Revalidation evidence

The accepted claim definitions remain `CLM-0038` (`rvol` / `CELL-15`:
`rvol_fast` → `abs_return_atr`) and `CLM-0172` (`signal.rvol_expansion` /
`CELL-57`: event → `range_atr`). Their immutable validation-registry definitions
retain their original registration metadata. The implementation paths that
compute `rvol_fast` and `signal.rvol_expansion` are unchanged by the 2026-12-25
model corrections; the model golden fixtures and full model test suite pin
those columns and event records, and the registry bumps only the changed
implementation revisions (`opening_range_extension`, `measured_move_targets`,
`tsi`, `force_index`, `equal_highs_lows`, and `volume_profile`/owned events).

The archived `model_validation` bundles (2021–2022, 1h, BTCUSDT and EURUSD) were
evaluated with the current `qr-governance improvement model-claim` evaluator
using the frozen protocol values (`cost-bps 0`, `seed 0`, `primary-cells 3`,
`random-draws 2000`, `min-instruments 2`):

| Cell | Claim | Verdict | Effect | Current corrected LCB | Current random p | n / clusters |
|---|---|---:|---:|---:|---:|---:|
| `CELL-15-VALIDATION` | `rvol_fast` → `abs_return_atr` | pass | +0.186199 ATR | +0.119096 | 0.00049975 | 18,328 / 269 |
| `CELL-57-VALIDATION` | `signal.rvol_expansion` → `range_atr` | pass | +0.276027 ATR | +0.166437 | 0.00049975 | 1,562 / 341 |

The effects and counts match the original validation record; the LCBs and
cluster counts reflect the 2026-12-23/25 evaluator corrections (notably
overlap-aware cluster counting and split-aware outcome purging). Both cells
continue to pass the pre-registered corrected criterion. The raw one-shot
validation numbers were not retuned, and no new validation partition or
confirmation data was accessed.

Reproduction command shape (bundles at
`/home/zantgo/quant-rule-data/tmp/model-hundred-premise-2026-12-15/validation/bundles`):

```bash
qr-governance improvement model-claim \
  --bundle BTCUSDT-2021=<bundle> --bundle BTCUSDT-2022=<bundle> \
  --bundle EURUSD-2021=<bundle> --bundle EURUSD-2022=<bundle> \
  --claim-id rvol_fast --claims config/research/PROGRAM-2026-12-15-02/claims.json \
  --registry docs/registry/indicators.json --partition model_validation \
  --split-start 2021-01-01 --split-end 2022-12-31 --timeframe 3600 \
  --cost-bps 0 --seed 0 --primary-cells 3 --random-draws 2000 --min-instruments 2 \
  --out <cell-out>
```

The same command with `--claim-id signal.rvol_expansion` reproduces the second
cell. The raw output directories are not committed.

## 3. Baseline row

`MODEL-2026-12-25-01` is seeded by forward migration `0047`, with
`model_version = model:price-core@2026-12-25`, `accepted_on = 2026-12-25`,
`supersedes = MODEL-2026-12-24-01`, and the revalidated magnitude claim scope.
`docs/improvement/baselines.md`, the evidence service's memory seed, the shell
fixture, and the run/full-run records agree on six seeded model baseline rows
(three pre-reset historical rows, superseded `MODEL-2026-12-15-01`,
superseded `MODEL-2026-12-24-01`, and current `MODEL-2026-12-25-01`).

## 4. Limits

This is a sequential AI Quant Validator pass, not an independent human or
second-agent review. It makes no profitability, directional, or cost-inclusive
edge claim. The strategy and portfolio tiers remain without accepted baselines.
