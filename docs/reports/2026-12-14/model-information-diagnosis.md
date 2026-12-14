# Model Information Diagnosis — Phase 0

- Date: 2026-12-14 (UTC)
- Status: Complete; the data-admissibility gate failed; no model or strategy baseline
- Owner: Quant Researcher / Quant Validator (sequential same-agent pass)
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md), [Data Lifecycle](../../workflows/data-lifecycle.md)
- Contract: [decision-layers.md](../../architecture/decision-layers.md), [model-research.md](../../workflows/model-research.md), [data-lifecycle.md](../../workflows/data-lifecycle.md)
- Claim type: Behaviour Claim; model-information diagnosis, no edge claim

## 1. Question and boundary

Does the current `price-core` model contain forward information in its
directional event families on `model_dev`? Phase 0 measured conditional lift,
coverage, cluster counts, and stability on the development partition only. It
did not read strategy P&L, open `model_validation`, submit a pipeline run, or
accept a baseline.

The result is a data diagnosis first: the available `model_dev` series does not
pass the coverage gate for every instrument-year, so the lift result is
conditional, not a clean statement that the model has no information.

## 2. Inputs and method

| Field | Value |
|---|---|
| Model | `model:price-core@2026-12-13` |
| Registry | `2026-12-13.1` |
| Object version | `2.0.7` |
| Model config | `config/defaults/model.json`, SHA-256 `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Spec | `quantrule.model-spec/v2`, all 69 signal-role events, London session 08:00–16:00 local (DST-aware), opening range 2 bars |
| Partition | `model_dev`, 2018-01-01..2020-12-31, 1h, no 2023 |
| Instruments | BTCUSD, XAUUSD, EURUSD, ESANDP500 |
| Outcome | Barrier, target 2 ATR, stop 1 ATR, horizon 20 bars, cost 0 bps |
| Controls | Direction-matched base, 1,000 random and 1,000 shuffle draws, back-lag 20 |
| Correction | 22 taxonomy tests, alpha 0.05/22; six family tests, alpha 0.05/6; the all-signal aggregate is descriptive |

The model bundle publishes 347,549 signal-event records (334,502 directional)
over 63,614 hourly bars. Each event is assigned once by its registry taxonomy;
the broad families are a reporting aggregation, not a new model definition.
There are 154 active events in the registry; the 85 context and diagnostic
events are not directional entries and were not treated as such.

The retired shell `report model` command is no longer available. The local
diagnosis called the existing, tested `AppService::run_model_report` use case
through an untracked 15-line example. No product code, model code, or event
definition changed.

## 3. Data coverage gate

The 1h bars are complete-bucket counts from the model bundle. The dense-source
admission used a 95% full-bar gate; the current BTCUSD series is the Dukascopy
source, and its documented full 15m coverage is 64.5% (2018), 85.8% (2019), and
92.3% (2020) in
[`binance-btcusdt-data-validation.md`](../2026-11-09/binance-btcusdt-data-validation.md).

| Instrument | 2018 bars | 2019 bars | 2020 bars | Coverage finding |
|---|---:|---:|---:|---|
| BTCUSD | 5,320 | 6,863 | 7,802 | Fail; 24×7 coverage is 60.7%, 78.3%, 88.8% |
| XAUUSD | 5,721 | 5,436 | 5,866 | Near weekly session coverage; 2019 is below 95% before holidays; confirm gaps |
| EURUSD | 6,142 | 6,074 | 5,877 | Near weekly session coverage; 2020 is below 95% before holidays |
| ESANDP500 | 2,105 | 2,081 | 4,327 | Fail; no declared session calendar, and 2020 is 2.1× the 2019 count |

`data/partitions.json` declares the instruments and windows. The data change
`DATA-2026-11-09-SESSION-COVERAGE-01` declares the BTCUSD, XAUUSD, and EURUSD
calendars; it does not cover ESANDP500. The clear failures are BTCUSD and
ESANDP500. XAUUSD 2019 and EURUSD 2020 are also below 95% before holidays, so
they need Data Steward confirmation before they are admitted or excluded.

BTCUSD 2018 also has 311 gaps longer than one minute; the longest is 4,320
minutes (three days) starting 2018-03-12. This is a recorded gap, not a
complete series.

**Gate result: fail.** A model-information result computed on this series is
not admissible as a model-tier conclusion.

## 4. Family result

Unique-bar density is the share of the 63,614 hourly bars with a non-zero family
prediction. Lift, LCB, and back-lag are percentage points. The all-signal
aggregate fires on 85.3% of bars, so it is a state-like aggregate, not a sparse
entry rule.

| Family | Unique-bar density | n | Clusters | Lift | LCB | Random p | Shuffle p | Back-lag lift | Grade |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `trend` | 40.5% | 25,672 | 12 | +0.82% | +0.04% | 0.0050 | 0.1493 | -1.13% | D |
| `momentum` | 47.9% | 30,370 | 12 | +0.39% | -0.33% | 0.0846 | 0.1990 | +0.59% | D |
| `structure` | 74.1% | 46,919 | 14 | +0.10% | -0.24% | 0.2637 | 0.6269 | +3.44% | D |
| `volume` | 56.6% | 35,847 | 13 | +0.56% | +0.29% | 0.0100 | 0.0448 | -0.90% | D |
| `session` | 5.4% | 3,412 | 1,883 | +0.09% | -2.08% | 0.4627 | 0.4080 | +1.75% | C |
| `volatility` | 4.0% | 2,511 | 1,275 | +0.08% | -2.47% | 0.4925 | 0.4627 | -11.75% | C |
| `all` | 85.3% | 54,034 | 12 | +0.01% | -0.39% | 0.4677 | 0.7562 | +1.00% | D |

`trend` and `volume` have a small positive lift and a positive lower bound, but
each collapses to 12 or 13 overlap clusters because the events fire densely; the
sample gate fails. `session` and `volatility` are sparse but their lift is
indistinguishable from the base. No family passes the information gate.

## 5. Taxonomy result

The 22 signal-event taxonomies are the finer test. `volume_profile` is the only
taxonomy with a positive LCB and both controls below the corrected alpha; it
still fails the back-lag control, so the event timing does not add information
beyond a persistent state.

| Taxonomy | Unique-bar density | n | Clusters | Lift | LCB | Random p | Shuffle p | Back-lag lift | Grade |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `volume_profile` | 18.7% | 11,883 | 584 | +2.14% | +0.39% | 0.0010 | 0.0010 | +7.07% | C |
| `ema` | 3.2% | 2,022 | 836 | +2.11% | -1.41% | 0.0310 | 0.0110 | +8.44% | C |
| `dmi` | 8.0% | 5,045 | 1,064 | +1.29% | -0.61% | 0.0210 | 0.2817 | -5.15% | C |
| `context` | 1.0% | 653 | 438 | +0.95% | -5.67% | 0.3097 | 0.3397 | +5.54% | C |
| `rvol` | 13.9% | 8,816 | 327 | +0.88% | -0.73% | 0.0350 | 0.0220 | -2.82% | C |
| `vwap` | 12.7% | 8,059 | 882 | +0.87% | -0.91% | 0.0440 | 0.1449 | -2.90% | C |
| `macd` | 34.1% | 21,588 | 15 | +0.81% | +0.06% | 0.0020 | 0.3666 | -1.29% | D |
| `volume_climax` | 2.9% | 1,869 | 1,289 | +0.71% | -2.62% | 0.2787 | 0.3556 | -17.18% | C |
| `obv` | 17.3% | 10,978 | 734 | +0.60% | -0.71% | 0.0869 | 0.4625 | -3.52% | C |
| `momentum` | 38.7% | 24,507 | 16 | +0.56% | -0.46% | 0.0190 | 0.0999 | +1.61% | D |
| `fibonacci` | 60.6% | 38,384 | 255 | +0.52% | -0.55% | 0.0100 | 0.1009 | +4.03% | C |
| `adx` | 1.9% | 1,222 | 851 | +0.33% | -4.13% | 0.4286 | 0.5335 | +18.99% | C |
| `pivots` | 61.8% | 39,163 | 20 | +0.28% | -0.80% | 0.0779 | 0.5345 | +2.50% | C |
| `rsi` | 19.3% | 12,231 | 371 | +0.21% | -0.98% | 0.3227 | 0.6394 | -2.55% | C |
| `opening_range` | 5.4% | 3,412 | 1,883 | +0.09% | -2.42% | 0.4505 | 0.3606 | +1.75% | C |
| `mfi` | 19.3% | 12,228 | 312 | -0.01% | -1.41% | 0.5155 | 0.6893 | -4.44% | D |
| `ad_line` | 15.1% | 9,565 | 789 | -0.03% | -1.36% | 0.5375 | 0.5455 | -3.65% | D |
| `atr_term` | 2.9% | 1,868 | 1,237 | -0.30% | -3.53% | 0.6094 | 0.6813 | -17.91% | D |
| `absorption` | 0.0% | 18 | 18 | -0.32% | -33.63% | 0.6084 | 0.8991 | +5.24% | D |
| `cmf` | 14.6% | 9,233 | 907 | -0.46% | -2.24% | 0.8312 | 0.9481 | -2.38% | D |
| `horizontal_band` | 12.6% | 8,025 | 471 | -0.78% | -3.91% | 0.9271 | 0.9221 | +0.10% | D |
| `pivot_sequence` | 2.6% | 1,620 | 727 | -1.21% | -5.32% | 0.8601 | 1.0000 | +22.47% | D |

`volume_profile` is a persistent-positioning signal, not an event-timed one:
the same direction is stronger 20 bars earlier (+7.07%) than at the event
(+2.14%). It is positive in 11 of 12 instrument-years, so the reading is
stable, but the timing claim is not supported. It is a candidate for a
**state-based** volume-profile measurement after the data gate passes, not
evidence for a strategy today. The `ema` and `macd` nominal lifts do not survive
the cluster, control, or back-lag checks.

## 6. Context gates and sensitivity

The registered context gates do not improve the all-signal aggregate. The
largest state increment is +0.49% (`context_code=1`), below the 1% minimum, and
every gate has a negative LCB.

| Gate | State n | State lift | Increment | State LCB |
|---|---:|---:|---:|---:|
| `context_code=1` | 13,181 | +0.50% | +0.49% | -0.79% |
| `context_code=2` | 19,725 | -0.62% | -0.63% | -1.74% |
| `context_code=3` | 11,064 | +0.32% | +0.31% | -1.07% |
| `context_code=4` | 9,908 | +0.10% | +0.10% | -1.45% |
| `adx_regime=0` | 27,442 | +0.34% | +0.34% | -0.63% |
| `adx_regime=1` | 26,494 | -0.35% | -0.36% | -1.31% |
| `adx_regime=2` | 0 | — | — | — |

Removing BTCUSD leaves the family lifts flat: trend +0.61%, momentum +0.27%,
structure +0.23%, volume +0.40%, session +0.70%, volatility +0.35%, all +0.03%.
Every family still fails, so the flat result is not only the BTCUSD gap; the
remaining ESANDP500 and XAUUSD/EURUSD coverage still limits the conclusion.

## 7. Diagnosis

| Field | Value |
|---|---|
| Phase 0 outcome | `data_or_program_defect` |
| Route | Data Lifecycle, then re-run Phase 0 |
| Model amplification | Blocked; no cell authorized |
| Strategy Research | Blocked; the model baseline is not accepted |
| Baseline | None accepted |
| Edge claim | None |

The outcome is not `information_missing`: the input is not admissible, so the
flat lift cannot be attributed to the model. It is not `information_present but
rule failed`: the only nominal lead fails the event-timing control. The data
gate must be resolved before the model question is asked again.

## 8. Recommendation and human decision

The Data Steward should establish an admissible `model_dev` series before any
model cell:

- **A. Dense BTC replacement.** Admit the checksum-verified BTCUSDT series to
  `model_dev` as a new data version (the human must approve the partition
  change), and declare the ESANDP500 session calendar.
- **B. Repair BTCUSD.** Repair or replace the Dukascopy BTCUSD source to clear
  the 95% full-bar gate, and declare the ESANDP500 calendar.
- **C. Narrow the diagnosis.** Restrict to instrument-years that pass the gate;
  this loses BTC and likely ES, so breadth and the 24×7 test are lost. Not
  recommended.

Recommendation: **A or B**, then repeat the same Phase 0 protocol with no model
or event changes. Only a clean re-run can justify the proposed
model-amplification charter. No strategy or portfolio tier opens.

## 9. Limitations

- One timeframe (1h), one horizon (20 bars), one barrier (2 ATR target, 1 ATR
  stop), and four instruments. Lower timeframes, other horizons, and the
  remaining model_dev instruments are untested.
- Event-family aggregation is a diagnostic vote, not a strategy rule. Dense
  events collapse into few overlap clusters; this is a property of the current
  event set, not a significance result.
- The local `data_version` strings are labels, not data-service catalog
  identities. A formal run must upload the source and record the catalog digest.
- Context and diagnostic events were not treated as directional entries. The
  risk and volatility families are context, not direction claims.
- The 95% coverage gate is the Data Steward's dense-source admission rule; it is
  not a universal statistical threshold. The ESANDP500 calendar is undeclared,
  so its coverage cannot be scored against a session expectation.
- The review is a sequential same-agent pass, not an independent Quant Validator
  record. No baseline or edge is claimed.

## 10. Reproduction

| Item | Value |
|---|---|
| BTCUSD source SHA-256 | `53db6ea057839029e073cdc1b20813037e19de09354d7105c3530a6994fcf520` |
| XAUUSD source SHA-256 | `819814a8be35f46ba19989850822df49df15edfb27dc0a5b838ca48d0859df4f` |
| EURUSD source SHA-256 | `52dd8d1656fffdcb81921dc0dc27c175a6b74f42100c1d139eabee4142cafd50` |
| ESANDP500 source SHA-256 | `7f6a903a8afe8c4dce4e833fd433a5e022d45d72ad6eae8fb8467384d6e3385d` |
| Model config SHA-256 | `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Example config hash (BTCUSD 2018) | `sha256:875f2f6b8364ec97259dedf465e1f0356614a2c97b23b4a0a47b7bab6d7cf10e` |
| Reproducibility | XAUUSD 2018 rerun: `readings.csv`, `events.csv`, `prediction.csv`, `levels.csv`, and `legs.csv` byte-identical; readings SHA-256 `b3facaaa2a62506bbcca3476bbee1952e2256748bbe705e177fd0b671c8d2beb` |

The evaluator command shape was:

```text
qr-governance improvement model-prediction \
  --spec-id phase0-<family> --family <family> --partition model_dev \
  --split-start 2018-01-01 --split-end 2020-12-31 --timeframe 3600 \
  --horizon 20 --outcome barrier --target-atr 2.0 --stop-atr 1.0 \
  --cost-bps 0 --primary-cells <6 or 22> --seed 0 --back-lag 20 \
  --bundle <instrument>-<year>=<bundle> ... --out <out>
```

The local analysis artifacts are under `data/research/phase0/` and are not
tracked. They are archived at cleanup; the tables above are the durable record.
The untracked harness called the existing use case and is reproduced below for
audit, not as product code:

```rust
let output = quantrule_app::service::AppService::run_model_report(
    &quantrule_app::stages::model::ModelReportRequest {
        config: &config,
        spec: Some(&spec),
        out: Some(&out),
    },
)?;
```
