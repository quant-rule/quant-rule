# RVOL Characterization Inference and Evidence Tooling Contract

- Date: 2026-12-16 (UTC)
- Status: Historical v1 contract retained for reproduction; superseded for future acceptance gates by the separate v2 evaluator
- Schema: `quantrule.model-characterization/v1`, `quantrule.model-characterization-observations/v1`, `quantrule.model-characterization-result/v1`
- Command: `qr-governance improvement model-characterization`
- V2 evaluator: [`rvol-evaluator-v2.md`](../2026-12-17/rvol-evaluator-v2.md)
- Charter: [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- Claim type: governance tooling; no RVOL outcome or edge claim

## 1. Boundary

The tooling evaluates a frozen 26-cell claim family from prepared observations.
It reads no raw candle file, no model bundle, no clock, and no unseeded
randomness. A prepared observation file may come from a fixture or from a future
separately approved evaluator integration; running the real RVOL programme is
not authorized by this contract.

The existing `model-claim` and `model-prediction` outputs are unchanged.

## 2. Command

```text
qr-governance improvement model-characterization \
  --protocol <protocol.json> \
  --observations <observations.json> \
  --out <directory>
```

The command validates the protocol, runs the count-only preflight and power/MDE
gate first, and computes outcome statistics only for cells that pass both. It
writes `<directory>/characterization.json` with deterministic key order and
byte-identical output across repeated runs.

## 3. Protocol

`protocol.json` uses `quantrule.model-characterization/v1`:

```json
{
  "schema": "quantrule.model-characterization/v1",
  "correction": "bonferroni",
  "family_alpha": 0.05,
  "primary_cells": 26,
  "draws": 100000,
  "seed": 20261216,
  "min_entries": 200,
  "min_clusters": 20,
  "min_non_overlap": 50,
  "min_matched_pairs": 200,
  "variance_sigma": 1.0,
  "design_effect": 1.5,
  "cells": []
}
```

Each cell carries `claim_id`, `cell_id`, `experiment` (`A`–`E`), `metric`,
`timeframe` (`15m` or `1h`), `horizon_hours` (`20`), and `min_effect`. The
parser requires:

- `primary_cells` equal to the number of frozen cells, unique `cell_id`;
- `draws >= 100000`, `correction` `bonferroni`, positive preflight minima,
  positive finite `variance_sigma` and `design_effect`;
- `4h` rejected as deferred;
- A/B/C/E metrics `abs_return_atr` or `range_atr`; D metrics
  `segment_return_atr` or `segment_range_atr` with exact intervals
  `(1,5)`, `(6,10)`, `(11,20)`, `(21,40)`;
- A/B/C 1h at 20 bars; D 1h at 40 bars (its four intervals extend to bar 40);
  E 15m at 80 bars (20h) or 1h at 20 bars.
- A cells carry four strictly increasing `cutpoints`; B/C cells carry a positive
  `tolerance`; C cells carry a positive `threshold`; D cells carry one exact
  `interval`. The protocol must carry these frozen parameters before extraction.

The corrected alpha is `family_alpha / primary_cells`; the two-sided critical
value is `z_(1 - alpha_corr/2)`. The p-value resolution floor is
`1 / (draws + 1)`.

## 4. Prepared observations

`observations.json` uses `quantrule.model-characterization-observations/v1`:

```json
{
  "schema": "quantrule.model-characterization-observations/v1",
  "cells": [
    {
      "cell_id": "RVOL-CHAR-A-ABS",
      "matched": false,
      "observations": [
        {
          "instrument": "EURUSD",
          "year": 2023,
          "timeframe_secs": 3600,
          "block_id": 0,
          "bar_index": 0,
          "positive": true,
          "value": 1.25
        }
      ]
    }
  ]
}
```

- `stratum` is `(provenance instrument id, year, timeframe_secs)`.
- `block_id` is `floor(entry_bar_index / L)` with claim-specific `L`; the helper
  `block_id(entry_bar, block_len)` implements it.
- A matched pair is represented by a positive event entry and a negative
  control entry with the same `block_id` and `bar_index`.
- `value` is a finite forward outcome in ATR produced by the exact metrics:
  whole-horizon `forward_return_atr`/`forward_range_atr`, or D
  `segment_return_atr`/`segment_range_atr`.
- Observations are sorted canonically by stratum, bar, block, and group before
  inference; the input order does not affect output.

## 5. Frozen procedures

- **Stratum and block order:** ascending `(instrument, year, timeframe)`,
  blocks in ascending `block_id`; one PRNG stream consumes strata in that order.
- **Seeds:** randomization `seed`, shuffle `seed + 1`, bootstrap `seed + 2`,
  wrapping modulo `2^64`.
- **Cluster contrast:** influence sums per `(stratum, block)`, finite-sample
  factor `J/(J-1)` per stratum, summed variance across strata, two-sided
  corrected lower bound `effect - z_(1 - alpha_corr/2) * SE`.
- **Bootstrap:** within-stratum block resampling with replacement; empirical
  `alpha_corr/2` lower quantile.
- **Randomization:** within-stratum block resampling with replacement;
  upper-tail p-value `(1 + extreme) / (1 + draws)`.
- **Shuffle:** within-stratum contiguous block chunks in sorted `block_id`
  order; deterministic Fisher-Yates `Random::shuffle`; assign outcomes
  sequentially to entries sorted by `bar_index`; same p-value rule.
- **Non-overlap:** within each stratum take the first eligible bar, then the
  next bar at least `S` later; `S = 20` for 1h A/B/C/E, `S = 80` for 15m E,
  `S = 40` for D. All entries at a selected paired bar are retained.
- **Purge:** `is_purged(entry, forward_bars, next_boundary, gaps)` excludes a
  forward window crossing a partition/year boundary or a recorded gap. Bundle
  extraction also requires every bar in the forward window to be consecutive and
  the entry/end timestamps to share a UTC year; an incomplete window is counted
  as purged.
- **Matching:** one-to-one within stratum, nearest value inside tolerance, ties
  break by earliest control bar; unmatched events are counted.
- **Preflight:** count-only; minimum entries, clusters, non-overlapping windows,
  and matched pairs per cell. A failure reports `underpowered` without
  computing an outcome effect.
- **Power:** `MDE = (z_(1-alpha_corr/2) + z_0.80) * sigma *
  sqrt(design_effect / n)`; a cell is underpowered when `MDE > min_effect`.
  Counts and power are separate gates; pooling never rescues a failing cell.

## 6. Result

`characterization.json` uses `quantrule.model-characterization-result/v1`:

| Field | Contents |
|---|---|
| `protocol` | family alpha, primary cells, corrected alpha, z, draws, seeds, p floor, variance/design-effect, method names |
| `cells[]` | claim/cell identity, experiment, metric, timeframe, horizon, minimum effect, preflight counts/pass, power MDE/pass |
| `cells[].status` | `underpowered`, `inconclusive`, `pass`, or `fail` |
| `cells[].purged` / `unmatched_events` | Extraction purge count and unmatched event count |
| `cells[]` outcome fields (only after gates pass) | effect, cluster SE, corrected LCB, bootstrap LCB, randomization p, shuffle p, non-overlap contrast, minimum/control/sensitivity booleans; for C, `conditional_high` and `conditional_low` pair contrasts |

A claim passes only when the lower bound is positive, the effect reaches the
minimum effect, both controls are at or below corrected alpha, and the block
bootstrap and non-overlapping sensitivity remain positive. A failed cell does
not open a pooled result. No cell is promoted or accepted by this command.

## 7. Limitations

- The extractor implements A/B/C/D/E cells from published bundle readings with
  protocol-supplied cutpoints/tolerance/threshold and has an independent 15m E
  fixture test; the frozen 26-cell protocol
  and claims addendum with per-instrument cutpoints/tolerance from 2018-2020
  development data have not been created (human-owned pre-registration step).
- C reports conditional pair contrasts alongside the interaction; full
  per-instrument/year/regime tables and golden fixtures remain follow-up work.
- No RVOL data run, validation access, claim acceptance, or baseline change is
  authorized or performed.
