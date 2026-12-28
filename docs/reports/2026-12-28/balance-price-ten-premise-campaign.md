# Balance-Price Ten-Premise Campaign — Evidence Result

- Date: 2026-12-28 (UTC)
- Program: `PROGRAM-2026-12-28-01`
- Status: Closed `no_edge`; 9/10 cells evaluated and failed, 1 evaluator stop; all failed/stopped premises retired; no claim or baseline accepted; no validation or confirmation access
- Owner: Quant Researcher / Quant Developer / sequential same-agent Quant Validator pass (not independent review)
- Workflow: [Model Research](../../workflows/model-research.md), [Improvement Workflow](../../workflows/improvement-workflow.md)
- Charter: [`balance-price-ten-premise-campaign.md`](../../governance/2026-12-28/balance-price-ten-premise-campaign.md)
- Pre-registration: [`claims.json`](../../../config/research/PROGRAM-2026-12-28-01/claims.json), [`program.json`](../../../config/research/PROGRAM-2026-12-28-01/program.json)
- Raw evidence: [`balance-price-results/`](balance-price-results/) (`CELL-01`..`CELL-10`, evaluation manifests)
- Prerequisite Model Change: [`balance-price-model-change.md`](../../execution-plans/2026-12-28/balance-price-model-change.md)
- Claim type: Behaviour Claim; exploratory model research, no edge claim

## 1. Purpose and boundary

Evaluate the ten pre-registered model-tier premises once on `model_dev` after the
prerequisite Model Change froze `model:price-core@2026-12-29` / registry
`2026-12-29.1` with the seven derived `balance_price` readings, the diagnostic
`level.balance_price_test` event, and the two fixed parameters. The campaign
reads no validation, confirmation, strategy, or portfolio partition; it accepts
no claim, changes no accepted baseline, and keeps `balance_price` diagnostic.

## 2. Inputs and method

| Field | Value |
|---|---|
| Model / registry | `model:price-core@2026-12-29` / `2026-12-29.1` |
| Evaluation bundles | Five fresh `model_dev` 1h bundles: BTCUSDT 2018–2020, EURUSD 2018–2019 |
| Bundle source | `qr-governance improvement evaluation-bundle --source price-core=<model_report bundle>`; one `price-core` source per bundle with all new derived columns and events |
| Claims config | `config/research/PROGRAM-2026-12-28-01/claims.json` SHA-256 `d3e566066d885c7821b45b8d40b45b2e7ff9d446532d8c69049f37aee6b15cec` |
| Program manifest | `config/research/PROGRAM-2026-12-28-01/program.json` (post-run closeout in the same pull request) |
| Partition | `model_dev` 2018-01-01..2020-12-31 |
| Horizon / costs / seed | 20 bars / 0 bps / 0 |
| Correction | Cumulative recorded search ledger 897 prior + 10 new = 907 opportunities; alpha `0.05 / 907 = 0.000055126791620727676` |
| Evaluator invocation | `qr-governance improvement model-claim --primary-cells 907 --partition model_dev --split-start 2018-01-01 --split-end 2020-12-31 --timeframe 3600 --cost-bps 0 --seed 0 --min-instruments 2 --random-draws 2000`; `--shuffle-draws 2000` only for the three direction claims; omitted for magnitude, risk, structure, and interaction claims per evaluator rules. The evaluator raised permutation draws to 18,139 for the corrected alpha where controls apply. |

The ten claims are unchanged in `claims.json` after the first run; no threshold,
horizon, state, target, or cost was retuned. `CELL-01`..`CELL-05` were executed
with `cargo run -q -p quantrule-governance -- improvement model-claim`; the
risk cell exceeded the debug command timeout before completion and `CELL-06`..
`CELL-10` were executed with the release build of the same tree
(`target/release/qr-governance improvement model-claim`), once each.

### 2.1 Evaluation manifests

| Bundle | Readings columns / rows | Events rows | Manifest SHA-256 |
|---|---|---|---|
| BTCUSDT-2018 | 136 / 8,690 | 102,509 | `649e0faefc5625f332cbef32d65d47aad802c4dbd78c00ad661c0b0aef9e781a` |
| BTCUSDT-2019 | 136 / 8,728 | 105,527 | `6d854952906817f29f143a35ba0a12eb0d0d66089ba2b8ecf0ab190efc991b0d` |
| BTCUSDT-2020 | 136 / 8,760 | 103,458 | `4d04f7692aeebbfc92078f1df8017d207a03bc875bdfeae43401aedefc85ffba` |
| EURUSD-2018 | 136 / 6,142 | 69,685 | `999f09d1679c28a6266e3a477ca2d9deed7d15542de299b3e69872c64e0731e9` |
| EURUSD-2019 | 136 / 6,074 | 69,894 | `f8a5b63c06b04ee86ac2489c76e9928ec8e24cf6d7bdd4f168aad2271971351b` |

Manifest files are committed under
`docs/reports/2026-12-28/balance-price-results/evaluation-manifests/`.

## 3. Results

`Effect` is the evaluator effect (direction lift, magnitude/risk rank effect, or
interaction inside-minus-outside difference). `LCB95` is the nominal lower
bound; `Corr LCB` is the campaign-corrected bound at alpha `5.5127e-5` where the
evaluator emits it. The pre-registered screen requires `campaign_verdict == pass`
plus the declared sample, effect, control, replication, and risk-calibration
criteria.

| Cell | Claim | Type / metric | n | Clusters | Effect | LCB95 | Corr LCB / control | Positive instruments | Verdict / campaign | Screen |
|---|---|---|---:|---:|---:|---:|---|---|---|---|
| `CELL-01` | `BP-01-side` | D / `barrier_net` | 33,005 | 214 | +1.96% | -0.77% | random p `0.000551` | BTCUSDT, EURUSD | fail / fail | fail; retired |
| `CELL-02` | `BP-02-reclaim` | D / `barrier_net` | 2,124 | 447 | +0.32% | -3.02% | random p `0.451158` | BTCUSDT, EURUSD | fail / fail | fail; retired |
| `CELL-03` | `BP-03-migration` | D / `barrier_net` | 31,228 | 230 | +1.84% | -0.87% | random p `0.000882` | BTCUSDT, EURUSD | fail / fail | fail; retired |
| `CELL-04` | `BP-04-compression` | M / `range_atr` | 32,940 | 212 | -0.0710 | -0.3272 | -0.5982 / p `0.715050` | 0 | fail / fail | fail; retired |
| `CELL-05` | `BP-05-stretch` | M / `range_atr` | 33,006 | 214 | +0.2213 | +0.0017 | -0.2305 / p `0.017365` | 1 (BTCUSDT) | fail / fail | fail; retired |
| `CELL-06` | `BP-06-downside-risk` | R / `downside_atr` | 33,006 | 214 | rank-IC -0.0188 | -0.0516 | rank-IC LCB corrected -0.0880; ratio LCB corrected 0.7398; p `0.715711` | 0 | fail / fail | fail; retired |
| `CELL-07` | `BP-07-test` | S / `path_reaction` | 3,775 | 432 | -0.2069 | -0.3969 | -0.5979 / p `0.989581` | 1 (EURUSD) | fail / fail | fail; retired |
| `CELL-08` | `BP-08-poc-skew` | C / `interaction_delta` | 2,080 | — | -0.0483 | -0.1252 | -0.2065 | 0 | fail / fail | fail; retired |
| `CELL-09` | `BP-09-test-volume` | C / `interaction_delta` | 3,775 | — | +0.0290 | -0.2903 | -0.6280 | 1 (EURUSD) | fail / fail | fail; retired |
| `CELL-10` | `BP-10-va-side` | C / `interaction_delta` | — | — | — | — | evaluator stop | — | no result | stopped; retired |

### 3.1 Cell notes

- `CELL-01`..`CELL-03` direction claims all show nominal positive lift but do not
  clear the nominal lower bound (all LCB95 < 0) and their random control p-values
  exceed the corrected alpha `0.0000551`; all fail. All three have both
  instruments positive in the instrument summary, but the nominal verdict fails.
- `CELL-04` and `CELL-06` are null/negative; `CELL-06` meets the coverage
  threshold (`coverage 0.990`) but fails rank-IC and top-bottom ratio
  calibration (`rank_ic_lcb -0.0516`, `top_bottom_ratio 0.974`, corrected ratio
  LCB `0.740`, monotonicity `-0.6`, stability 1/5 bundles positive).
- `CELL-05` has a positive nominal effect and nominal LCB (`+0.0017`) but only
  one positive instrument (BTCUSDT; EURUSD 2018/2019 negative), which fails the
  pre-registered two-instrument replication gate and therefore its nominal
  verdict; the corrected LCB is negative and random p `0.0174` exceeds the
  corrected alpha. It is retired.
- `CELL-07` evaluates the new diagnostic `level.balance_price_test` structure
  claim; the measured path reaction is negative (`-0.2069 ATR`) with a
  non-significant control p `0.9896` and one positive instrument; it fails.
- `CELL-08` and `CELL-09` evaluate the pre-registered interaction context
  claims; `CELL-08` is negative (`-0.0483`, 0 positive instruments); `CELL-09`
  is positive but its nominal and corrected bounds include zero and only EURUSD
  is positive (BTCUSDT `-0.1239`, EURUSD `+0.5522`). Both fail.
- `CELL-10` is an evaluator stop: the pre-registered state gate
  `balance_price_displacement_atr` with `match_prediction: true` on the
  `signal.profile_va_breakout` support target produced 2,541 in-state entries
  and 0 out-of-state entries. The profile median lies inside the value area, so
  a value-area breakout close is necessarily on the same side of `balance_price`
  as the breakout direction. The evaluator refuses to fabricate a comparison
  and returned `the interaction claim has no evaluable in/out state entries
  (in=2541, out=0)`. No retuning or replacement state was attempted; the cell is
  retired as an evaluator stop. The raw command/error is recorded in
  `CELL-10/error.txt`.

## 4. Per-instrument evidence

Bundle-level eligible counts are in each `CELL-xx/claim.json`. For the
interaction cells, instrument effects are `inside - outside`:

- `CELL-08`: BTCUSDT `-0.0302` (in 548 / out 1,083); EURUSD `-0.1151` (in 174 /
  out 275).
- `CELL-09`: BTCUSDT `-0.1239` (in 291 / out 2,854); EURUSD `+0.5522` (in 71 /
  out 559).
- `CELL-06`: BTCUSDT rank-IC `-0.0090`; EURUSD rank-IC `-0.0277`.
- `CELL-07`: BTCUSDT `-0.2904` (n 3,145); EURUSD `+0.2664` (n 630).

All ten cells have fewer than two positive instruments where replication
applies, or a failing effect/control/calibration criterion, or no evaluable
result; no cell is a development candidate.

## 5. Reproducibility and verification

- Raw `claim.json`/`claim.md` pairs for `CELL-01`..`CELL-09` and the raw
  `CELL-10/error.txt` are committed under `balance-price-results/`.
- `CELL-01`..`CELL-09` claim JSON SHA-256 values (in cell order): `5564fe62…`,
  `4e57b285…`, `db807adb…`, `edfd58bb…`, `afc0f136…`, `d04ba203…`,
  `660741a4…`, `04233b9f…`, `2549ee2c…` (full digests available with
  `sha256sum` over the committed files).
- Fresh evaluation manifests and SHA-256 hashes are recorded in §2.1; the five
  source `price-core` model bundles are local under
  `/home/zantgo/quant-rule-data/tmp/balance-price-program-2026-12-28/` and only
  the manifests are committed evidence.
- Commands executed: five `cargo run -q -p quantrule-app --example model_report`
  runs; five `qr-governance improvement evaluation-bundle` runs; ten
  `qr-governance improvement model-claim` runs (one per cell; `CELL-06` through
  `CELL-10` used the release build after the debug `CELL-06` attempt timed out
  before producing a result, and no completed cell was rerun); and
  `qr-governance research program --program ... --check` (ok, cells=10,
  primary=10, phase=dev).
- No validation, confirmation, strategy, or portfolio partition was opened; no
  claim or baseline was accepted.

## 6. Limitations and disposition

- Two instruments, five instrument-years, one timeframe, one 20-bar horizon,
  0 bps costs, and no execution, position sizing, or P&L; this is an exploratory
  model-information screen, not a strategy or edge claim.
- Forward windows overlap; clusters are horizon-gapped by the evaluator. The
  cumulative 907-opportunity correction is used to avoid treating repeated
  development searches as independent.
- `CELL-10` is an evaluator stop from a structurally degenerate pre-registered
  state gate, not a negative result and not retried.
- The review is a sequential same-agent pass, not an independent Quant Validator
  review.
- All ten cells are retired; the programme closes `no_edge` with no candidate,
  no accepted claim, no baseline change, and no route to the strategy tier.

## 7. Route and stop

The programme stops under its stop rule: no cell passed the pre-registered
screen, `CELL-10` is an evaluator stop, and the iteration cap of one forbids
retuning. A future premise needs a new approved charter and a new programme;
the failed cells are not re-registered as variants.
