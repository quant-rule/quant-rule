# RVOL Inference Tooling — Sequential Quant Validator Record

- Date: 2026-12-16 (UTC)
- Status: Sequential Quant Validator pass; not an independent agent or human review
- Scope: `PROGRAM-2026-12-16-01` inference/evidence tooling (prepared-observation runner)
- Claim type: tooling verification; no RVOL outcome or edge claim

## Boundary

This pass validates the frozen deterministic procedures on prepared fixture
observations. It does not read raw candle sources, run the RVOL family, or
accept any claim. It is a sequential same-agent pass, not an independent review.

## Checks and observations

| Check | Method | Observed |
|---|---|---|
| Protocol | Tests for 26-cell correction, 100,000-draw minimum, cell-count mismatch, 4h rejection, positive power fields | Rejections and exact `0.05/26` alpha/z match |
| Exact metrics | Segment/whole-horizon metric tests with zero-ATR and missing-index cases | Values match formulas; invalid inputs return none |
| Dependence inference | Cluster influence `J/(J-1)` test; single-cluster undefined test | Contrast and SE follow the charter |
| Controls | 100,000-draw bootstrap/randomization/shuffle determinism tests; p floor | Byte-equal repeats; floor `1/100,001` reported |
| Sensitivity/preflight/power | Non-overlap, purge, matching, count-only preflight, MDE tests | Expected inclusions/exclusions and gate outcomes |
| CLI evidence | Repeat-run byte equality; underpowered cell omits outcome fields | Deterministic `characterization.json`; count/power gate precedes outcomes |
| Protocol/claims | Proposed 26-cell protocol validated against empty observations; human approved 2026-12-16; 26 pending claims registered | All cells parse; claims are pending/ineligible; candidate edition `model:price-core@2026-12-16` |
| Full gate | `tools/gate.sh` | Passed |

## Residual risk

- Raw model-bundle observation extraction, frozen 26-cell claim protocol artifact,
  A/B/C cutpoints/matched coverage/conditional spread tables, and golden
  fixtures remain follow-up work.
- The CLI evaluates prepared observations only; this pass does not claim family
  execution or an RVOL result.
