# REM-01 Close-Timestamp Convention — Quant Validator Record

- Date: 2026-12-21 (UTC)
- Status: Verification record
- Role: Sequential same-agent Quant Researcher / Quant Developer / Quant Validator pass, disclosed as not independent
- Plan: [`docs/execution-plans/2026-12-21/whole-project-audit-remediation.md`](../../execution-plans/2026-12-21/whole-project-audit-remediation.md)
- Issue: [#1762](https://github.com/quant-rule/quant-rule/issues/1762)
- Findings: `AUD-2026-12-21-01`, `AUD-2026-12-21-03`, `AUD-2026-12-21-04`
- Claim type: Behaviour Claim
- Scope: Contract restoration for `timestamp_convention = "close"`; no claim or baseline acceptance

## 1. Contract ruling and boundary

The existing contract in [`docs/config/2026-12-17/canonical-ohlcv.md`](../../config/2026-12-17/canonical-ohlcv.md)
defines `bar_start = timestamp - timeframe_secs`, `bar_end = timestamp`, and
`available_at = timestamp` under the close convention. Option A of the audit
findings was implemented:

- M1 rows are bucketed into higher timeframes by `bar_start`; derived bars are
  stamped with the convention's canonical timestamp and become available only
  after their last M1 input closes.
- Strategy context alignment in both the coupled feed (`RunFeed`) and the
  published bundle (`ModelBundle`) selects bars by `bar_end` at or before the
  execution bar's `bar_end`.
- `FlatReport`, domain/ELPM/cross-asset bundle provenance, and session coverage
  compute open-time fields from `bar_start`. Model bundle provenance records
  `timestamp_convention`; merging bundles with different conventions fails
  closed.
- Strategy and backtest summaries compute `first_open_time`/`last_open_time`
  from the feed/bundle convention.

The open convention is unchanged. No indicator, event, progression, strategy
condition, execution rule, or portfolio rule was altered. No claim, baseline,
validation partition, or confirmatory partition was accessed.

## 2. Reproduction evidence

Commands were run in worktree `fix/1762-data-close-timestamp-convention`:

| Check | Command | Observed |
|---|---|---|
| Data engine | `cargo test -p quantrule-data` | 151 unit tests and 2 doctests passed |
| Model report | `cargo test -p quantrule-model` | All runnable unit, integration, and doctest tests passed |
| Application and strategy | `cargo test -p quantrule-app` | 471 unit tests plus integration and doctest suites passed |
| Backtest and services | `cargo test -p quantrule-backtest -p quantrule-model-service -p quantrule-backtest-service -p quantrule-strategy-service` | All runnable tests passed |
| Clippy | `cargo clippy -p quantrule-data -p quantrule-model -p quantrule-app -p quantrule-model-service -p quantrule-backtest -p quantrule-backtest-service -p quantrule-strategy-service --all-targets -- -D warnings` | Passed with no warnings |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full with CARGO_TARGET_DIR=.../target/gate`; Postgres-only concurrency tests ignored without `QR_TEST_DATABASE_URL` |

No existing golden fixture changed under the open convention. New
close-convention exact-value assertions were added in:

- `crates/quantrule-data/src/timeframe_set/tests.rs`: M5/H1 timestamp, close,
  availability, prefix causality, H1 completeness, and repeated-run determinism.
- `crates/quantrule-model/src/report/flat/tests.rs`: `first_open_time`,
  `last_open_time`, `latest.open_time`, and weekly session coverage at the
  open boundary.
- `crates/quantrule-app/src/stages/strategy/bundle_test_cases.rs`: 5m execution
  with 1h and 15m context, exact context bar selection, prefix causality, and
  merge rejection of mismatched conventions.
- `crates/quantrule-app/src/stages/backtest.rs`: coupled `RunFeed` context bar
  selection at the execution close.
- `crates/quantrule-app/src/artifact/model_bundle/domain_tests.rs`: close
  provenance actual-period open times and close bar bounds/availability.
- `crates/quantrule-model-service/src/model/series.rs`: close-convention series
  bucketing in the model service.

## 3. Causality and determinism

- Appending later M1 rows leaves the already-complete M5 prefix unchanged under
  the close convention.
- Appending a later execution bar and context bar leaves the context bar
  selected for the earlier execution bar unchanged.
- An H1 bucket is not emitted after 59 M1 rows and is emitted at its close
  timestamp after the 60th M1 row.
- Rebuilding the same close-convention set twice produces identical series.
- The implementation adds no wall-clock read, randomness, unordered iteration,
  or thread-order dependence.

## 4. Residual risks and limitations

- Independent review was not available; the Quant Researcher, Quant Developer,
  and Quant Validator passes were performed sequentially by the same agent and
  are not represented as independent review.
- Postgres-only concurrency tests, composed, multi-host, HA, and Playwright tiers
  were not run; only the runnable gate suites were observed.
- Data-service `inspect`/`ladder` routes and the model-service `event_batch`
  route read stored canonical bytes without a data-config metadata input and
  remain open-convention; they are outside the REM-01 file scope and need a
  separate contract decision if close-timestamp datasets are served through
  those routes.
- Strategy decision records and execution order coordinates continue to use the
  canonical bar timestamp; only summary/provenance open-time fields and context
  selection were changed in this work package.
