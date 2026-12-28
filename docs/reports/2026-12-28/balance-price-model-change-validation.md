# Balance Price Derived Constructs — Quant Validator Record

- Date: 2026-12-28 (UTC)
- Model: `model:price-core@2026-12-29`
- Registry: `2026-12-29.1`
- Claims: `CLM-0449` (`balance_price`, diagnostic) and `CLM-0450`
  (`level.balance_price_test`, diagnostic)
- Plan: [`balance-price-model-change.md`](../../execution-plans/2026-12-28/balance-price-model-change.md)
- Campaign: [`balance-price-ten-premise-campaign.md`](balance-price-ten-premise-campaign.md)
- Claim type: Behaviour Claim; model contract and exploratory campaign evidence only
- Verdict: Pass with observed limitations, including the `CELL-10` evaluator stop
- Disclosure: This was a sequential same-agent Quant Validator pass; no separate
  independent agent or model judgment was available. It is not an independent
  review.

## 1. Boundary and non-claims

The record verifies the approved prerequisite Model Change for
`PROGRAM-2026-12-28-01` and the single-pass exploratory evaluation of its ten
cells. The human authorized the `model:price-core@2026-12-29` edition date
under a one-freeze-per-day exception; the work was recorded on 2026-12-28 UTC.
No strategy access, claim acceptance, baseline acceptance, validation, or
confirmation partition is claimed or opened. `balance_price` and
`level.balance_price_test` remain diagnostic.

## 2. Reproduction and evidence

| Check | Command | Observed result |
|---|---|---|
| Model suite | `cargo test -q -p quantrule-model` | All model unit and integration tests passed, including new balance_price formula/row/golden/event tests; no failures |
| New row contracts | `cargo test -q -p quantrule-model --test per_row_balance_price_event --test per_row_extended_indicators --test extended_readings_golden --test event_validation` | 2, 4, 4, 70 passed; ignored deliberate regenerators remain ignored |
| Interaction evaluator | `cargo test -q -p quantrule-governance improvement::model_claim` | 65 passed, 0 failed (includes structure-target interaction and v2 claim-subject regression tests) |
| Claim boundary | `cargo test -q -p quantrule-backtest strategy::claim` | Passed; `CLM-0449` and `CLM-0450` are diagnostic and rejected as `ClaimIneligible`; event 179 is `EventRole::Diagnostic` |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok`; registry has 88 indicators, 175 active events, 450 claims, 154 parameters |
| Programme manifest | `cargo run -q -p quantrule-governance -- research program --program config/research/PROGRAM-2026-12-28-01/program.json --check` | `ok PROGRAM-2026-12-28-01 cells=10 primary=10 phase=dev retired` |
| Fresh bundles | Five `cargo run -q -p quantrule-app --example model_report` runs and five `qr-governance improvement evaluation-bundle --source price-core=...` runs | Five 1h bundles, 136 reading columns, new readings present, event 179 and event 37 present; manifests committed and hashes recorded in the campaign report |
| Prior reading columns | Compare `HEAD` and working `extended_readings_golden.csv` columns 1..109 | Identical; 109 old columns unchanged, 7 new columns appended (116 total) |
| Prior event records | Filter code 179 from regenerated `extended_events_golden.csv` and compare fields 2..12 with `HEAD` | Identical old event records; 16 new code-179 records added |
| Model-service oracle | `cargo test -q -p quantrule-model-service --test model` | 8 passed; identity `model:price-core@2026-12-29` / registry `2026-12-29.1`, oracle hash `sha256:402b6202e2c75dd86f0d6125d2de81385e131863e4576393941e7542f54c0ca6`, bytes 67,624 |
| Coupled worker oracle | `cargo test -q -p quantrule-backtest-service a_queued_run_matches_the_coupled_baseline` | Passed with deliberately updated digest `sha256:d8bd4c0cb1b910c6cc7a0f59dcb09c4fb89f4a681736514d70f76ac12079f169` |
| v5 end-to-end | `cargo test -q -p quantrule-app --test run_v5_e2e` | 3 passed with deliberately updated golden digest `sha256:4377ba5ec03d8d332601e26e833a79e552d79e470500e3091d530a8185f108cb` |
| Workspace tests | `cargo test -q --workspace --no-fail-fast` | Initial run exposed the stale v5 golden digest; after the deliberate update, `run_v5_e2e` passed 3 tests and the full gate's workspace test run passed |
| Cell runs | Ten single `qr-governance improvement model-claim` passes with `--primary-cells 907` and the declared flags | `CELL-01`..`CELL-09` failed the screen and are retired; `CELL-10` is an evaluator stop (`in=2541, out=0`) and is retired; no retuning |
| Quant records | `docs/reports/2026-12-28/balance-price-ten-premise-campaign.md`, `balance-price-results/` | All raw `claim.json`/`claim.md` pairs and CELL-10 error log committed; manifests committed; programme charter and registry closed out |
| Full gate | `tools/gate.sh` | `gate passed: full` with `CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--balance-price-model-change/target/gate`; fmt, clippy `-D warnings`, workspace tests, rustdoc, governance checkers, svelte-check 0 errors/warnings, 382 Bun tests, and vite build passed |

## 3. Construct and campaign assessment

- The seven derived readings match the frozen formulas and null/availability
  rules: displacement/abs displacement/upper stretch and POC relation use the
  base profile and positive ATR; reclaim is a strict two-bar close cross; migration
  and compression use a fixed 20-bar lookback. All are causal and deterministic.
- `level.balance_price_test` (code 179) is diagnostic, deterministic, causal,
  occurred = available = bar, inclusive `0.25*ATR` band, upper `+1`/lower `-1`,
  with no intrabar ordering assumption; row and tolerance edge tests pass.
- `interaction_delta` now evaluates a structure event target by mapping
  `path_reaction` to `range_atr`, and v2 claim loading preserves an explicit
  claim subject (needed to evaluate `BP-07-test` and `BP-SUPPORT-va-direction`).
- All ten cells are exploratory. `CELL-01`..`CELL-03` direction claims show
  nominal positive lift but fail the nominal lower bound/control alpha;
  `CELL-04` and `CELL-06` are null/negative; `CELL-05` has a positive nominal
  effect/LCB but fails the two-instrument replication and corrected alpha;
  `CELL-07`..`CELL-09` fail effect/control/replication criteria; `CELL-10`
  cannot split its frozen state gate because the profile median lies inside the
  value area (`in=2541, out=0`) and the evaluator correctly refuses to invent a
  comparison.
- No claim is accepted, no baseline is accepted or changed, and no validation,
  confirmation, strategy, or portfolio partition is opened.

## 4. Limitations and residual risks

- The pass is sequential same-agent review, not independent review.
- `CELL-06`..`CELL-10` used the release build of the same tree after a debug
  attempt of `CELL-06` timed out before producing a result; no completed cell
  was rerun, and no claim or cell was retuned. The evaluator is deterministic.
- The five evaluation bundles are single-source `price-core` model bundles for
  two instruments and five instrument-years, with one timeframe, one 20-bar
  horizon, 0 bps costs, and no execution/portfolio P&L; results are exploratory
  only.
- `CELL-10` is an evaluator stop, not evidence of no edge; the frozen
  pre-registered gate is structurally degenerate for value-area breakouts.
- The accepted baseline `MODEL-2026-12-25-01` remains historical for
  `model:price-core@2026-12-25`; no baseline exists for the current edition.
