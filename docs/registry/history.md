# Current-Architecture History Index

- Date: 2026-11-05 (UTC)
- Updated: 2026-11-08 for the MR5 research-family aliases; 2026-11-15 for the
  DIST-105 tooling retirement; 2026-11-16 for the local research-memory
  retirement; 2026-12-08 for the run-v2 and lab tutorial retirement
- Status: Current boundary; P0.1–P8 complete; M3 preflight underpowered; M4 no edge; MR5 planned
- Freeze commit: `32e6fb2`
- Manifest commit: `8acf857`
- Work item: [#468](https://github.com/quant-rule/quant-rule/issues/468)
- Deletion manifest: [`deletion-manifest.md`](deletion-manifest.md)
- Purpose: the single index of artifacts removed from the current surface and
  the history that remains

## 1. Boundary

The working product keeps one current architecture: the flat per-timeframe
model, the model-spec/config surface, the registry, and the surviving shell
commands. Historical evidence is kept in ADRs, audits, improvement records,
model/strategy/portfolio/policy run records, AI transparency logs, execution
plans, releases, and reports.

This file records what is removed from the current surface and where its
evidence remains. It is not a current architecture contract.

## 2. Keep as the current surface

| Path | Why |
|---|---|
| `crates/quantrule-data/**` | Data engine |
| `crates/quantrule-model/src/readings/**` | Indicator readings |
| `crates/quantrule-model/src/events/**` | Level, divergence, and signal events |
| `crates/quantrule-model/src/panel.rs`, `sessions.rs` | Panel and session inputs |
| `crates/quantrule-model/src/spec/**` | Model-spec evaluation |
| `crates/quantrule-model/src/timeframe.rs`, `run.rs`, `input.rs`, `kernel.rs` | Flat per-timeframe model and run |
| `crates/quantrule-backtest/src/{execution,portfolio}/**` | Execution and portfolio engines |
| `crates/quantrule-backtest/src/{strategy,benchmark}/**`, `intent.rs`, `side.rs` | Generic strategy, benchmark, and intent vocabulary retained for S3.x |
| `crates/quantrule-shell/src/{config,command,source}` | Current shell surface |
| `docs/registry/**` | Registry, validation, history |
| `docs/model/2026-11-05/**` | Current model family and spec contracts |
| `docs/architecture/**` | Current architecture |
| `docs/workflows/**`, `docs/governance/**` | Current and S3.x operating contracts; each document states its own status |

`docs/model/2026-11-05/model-m1.0.md` is the `M1.0` contract after the P2 rename.

## 3. Delete from the current surface

### 3.1 Old model modules

| Path | Why |
|---|---|
| `crates/quantrule-model/src/axes/direction.rs` | Retired Direction axis |
| `crates/quantrule-model/src/axes/momentum.rs` | Retired Momentum axis |
| `crates/quantrule-model/src/axes/structure/**` | Retired Structure score |
| `crates/quantrule-model/src/axes/mod.rs` | Axis wrapper |
| `crates/quantrule-model/src/dashboard/**` | Retired four-axis dashboard |
| `crates/quantrule-model/src/report/assemble.rs`, `report/chart.rs` | Retired axis report |
| `crates/quantrule-model/src/state/**` | Retired MarketState view |
| `crates/quantrule-model/src/consensus.rs` | Retired cross-axis consensus |
| `crates/quantrule-model/src/aggregate/**` | Retired cross-timeframe reporting aggregates |

Keep `axes/progression/**` only if it is moved to a flat `progression` module and
keeps the registered progression indicator. Keep `context.rs` as a flat reading.
Keep `report/flat.rs` only as the flat projection, not the old axis report.

### 3.2 Old shell commands

Delete: `market-state`, `market-dashboard`, `market-report`, `axis`, `legs`,
`model-series`, old store commands, old research-export commands, old market
chart command, old strategy/backtest commands that depend on the retired
strategy schemas.

Keep/rewrite: `report model`, `events`, data/fetch commands, `policy check`,
`help`.

### 3.3 Old config parsers and configs

The `quantrule.model/v1`–`/v3` parsers and the strategy parser surface were
removed. `quantrule.model/v4` is the current flat model schema.

`config/defaults/**` and `config/examples/**` are the current config set. The
example strategy/analytics files and `config/v5-swing/**` were deleted in P4.

These directories are kept as evidence, not current run configs:

| Path | Why |
|---|---|
| `config/model-v4/**` | Accepted M1.0 baseline |
| `config/compression/**` | Compression-breakout evidence |
| `config/compression-range/**` | Accepted compression-range baseline |
| `config/compression-range-5m/**` | Accepted 5m compression-range evidence |
| `config/compression-range-onset/**` | Accepted fresh-onset evidence |
| `config/compression-range-onset-5m/**` | Accepted 5m onset evidence |
| `config/research/**` | Historical M2.x programme evidence |

The evidence directories may reference retired strategy/analytics paths. They are
not expected to load through the current `run.json` loader. See
`config/README.md`.

### 3.4 Old tests and fixtures

The axis, dashboard, market-report, consensus, and aggregate goldens and tests
were removed with their modules. The flat readings, events, levels, panel,
session, spec, prediction, and edge-case tests remain; the exact list is in the
execution plan.

### 3.5 Old current-architecture docs

Delete old model contracts, old dashboard/market-report contracts, old model
config contracts, old tutorials, and old strategy config contracts:

- `docs/model/2026-10-21/**`
- `docs/model/2026-10-25/**`
- `docs/model/2026-10-27/**`
- `docs/model/2026-10-30/**`
- `docs/model/2026-11-01/**`
- `docs/model/2026-11-03/model-v3.md`
- `docs/config/2026-10-28/**`
- `docs/config/2026-10-30/model-v2.md`
- `docs/config/2026-10-30/migration-v2-to-v3.md`
- `docs/config/2026-10-30/per-engine-config.md`
- `docs/tutorials/**`

Keep model/strategy evidence documents under `docs/model/2026-11-03/` and
`docs/model/2026-11-04/` as historical evidence unless they are current
contracts. The current `M1.0` contract is the moved model-v4 path.

### 3.6 P6 retired contracts

P6 removed the current-contract documents for surfaces that no longer exist:

- `docs/config/2026-10-30/strategy-v3.md`
- `docs/config/2026-10-30/execution-v3.md`
- `docs/config/2026-10-30/trade-intent.md`
- `docs/config/2026-11-03/portfolio-benchmarks.md`
- `docs/reports/2026-10-28/per-engine-reports.md`
- `docs/reports/2026-10-31/diagnosis-v1.md`
- `docs/analytics/2026-10-24/research-output.md`
- `docs/analytics/2026-10-24/dataset-report.md`
- `docs/analytics/2026-10-25/dataset-verification.md`

They remain in Git at `392ce80`. ADRs, audits, execution plans, verification
reports, and run records remain the history of those decisions.

### 3.7 P7 orphan fixtures

P7 removed nine fixtures that no current Rust test read and that the Progression
oracle no longer rendered:

- `crates/quantrule-model/tests/fixtures/dashboard_readings_golden.csv`
- `crates/quantrule-model/tests/fixtures/dashboard_direction_tenure_golden.csv`
- `crates/quantrule-model/tests/fixtures/dashboard_progression_pace_golden.csv`
- `crates/quantrule-model/tests/fixtures/market_report_golden.txt`
- `crates/quantrule-model/tests/fixtures/consensus_golden.csv`
- `crates/quantrule-model/tests/fixtures/direction_golden.csv`
- `crates/quantrule-model/tests/fixtures/momentum_golden.csv`
- `crates/quantrule-model/tests/fixtures/structure_golden.csv`
- `crates/quantrule-model/tests/fixtures/structure_levels_golden.csv`

They remain in Git at `787a1f1`; the plans, audits, and transparency logs that
created them remain the history of their contracts.

### 3.8 DIST-105 retired research tooling

DIST-105 removed the Python simulation, chart, oracle, and trade tooling after
the Rust `simulation` service and the browser client passed parity. The checked-in
fixtures remain the evidence; the last commit that contains the tools is
`4bbf7749`.

| Path | Replaced by | Evidence |
|---|---|---|
| `tools/simulation/` | `crates/quantrule-simulation`, `quantrule-simulation-service`, and the browser Simulation screens | `PORT-001`; the seven-column mark schema |
| `tools/charts/` | The client-side SVG simulation chart | ADR-2026-11-12-09, ADR-2026-11-12-10 |
| `tools/oracle/` | Retired; the checked-in Progression fixtures remain and the Rust golden test compares against them | `crates/quantrule-model/tests/fixtures/progression_golden.csv` |
| `tools/trades/` | Retired; the artifact contract is historical | `docs/config/2026-11-09/trade-context.md` |

The golden fixtures needed no move: the Progression fixture already lives under
`crates/quantrule-model/tests/fixtures/`, and the simulation fixture already
lives under `docs/port-parity/`. The run folders under `data/simulation/` are
local data and were not removed. The oracle's regeneration path is gone; the
fixtures are now read-only evidence compared by the Rust tests, not regenerated
by a shipped tool.

### 3.9 Local research memory

The SQLite research memory was removed from `quantrule-app` on 2026-11-16
(`AUD-2026-11-16-13`, decision D3=A). The evidence service owns research
memory; `docs/config/2026-11-11/research-memory-v1.md` is kept as history.

| Path | Replaced by | Evidence |
|---|---|---|
| `crates/quantrule-app/src/memory/**` | The evidence service `runs` and `research` schemas | `AUDIT-2026-11-11-app-service-memory`; `docs/config/2026-11-11/research-memory-v1.md` |
| `AppService::record_run`, `record_run_with_model` | Gateway `run submit` and `run fetch` | The 27-command surface in `docs/architecture/command-surface.md` |

### 3.10 Run-v2 configs and the lab tutorial surface

The current `run submit` accepts `quantrule.run/v4` and `quantrule.run/v5`; it
refuses `quantrule.run/v2`. On 2026-12-08 the remaining runnable-looking v2/lab
paths were removed from the current tree. The files are recoverable from
`45788c52`; the historical configs and records remain.

| Path | Removed | Replaced by | Evidence |
|---|---|---|---|
| `tools/experiment/README.md`, `tools/experiment/run-matrix.sh` | The v2 matrix runner | `run submit` per config; the evidence service | Last present at `45788c52` |
| `data/labs/README.md` | The lab guide and its retired commands | `run submit`, `run fetch`, and a run workspace | `docs/workflows/backtest.md` |
| `docs/tutorials/2026-11-06/*.md` | The eight v0.3.0 lab procedures | `docs/tutorials/2026-11-17/stage-to-backtest.md` and the manual | Last present at `45788c52` |
| `docs/tutorials/2026-11-07/workflow-lab.md` | The v0.3.0 workflow lab | `docs/workflows/README.md` | Last present at `45788c52` |

The `config/sr*/`, `config/compression*`, `config/model-v4/`, and
`config/research/` trees remain as read-only v2 evidence. `data/labs/` remains
local historical data. Release notes, AI logs, audits, and execution plans that
mention the retired commands remain as history.

Do not recreate a lab or a v2 runner. Current evidence is a `run_id` with a
canonical digest; current raw output is a run workspace under
`$QUANTRULE_DATA_ROOT`.

The pre-M1.0 role manuals under `docs/roles/2026-10-29/` remain as role history;
their `lab`, Python, and local-stage commands are retired and are not a run path.

## 4. Keep as history

| Path | Why |
|---|---|
| `docs/adr/**` | Decision history |
| `docs/audits/**` | Audit evidence |
| `docs/improvement/**` | Improvement and programme records |
| `docs/ai-transparency-log/**` | AI usage history |
| `docs/execution-plans/**` | Plans of record |
| `docs/releases/**`, `docs/reports/**` | Release and report history |
| `docs/model/2026-11-03/{adx-verification,claim-validation,path-validation}.md` | Model evidence |
| `docs/model/2026-11-04/compression-*.md`, `barrier-path-5m-onset.md`, `path-validation-v4.md` | Model evidence |
| `data/improvement/**`, `data/research/**` | Model/strategy/portfolio/policy run evidence |

Old names and old architecture references are allowed in these paths because
they are history.

## 5. Naming

| Kind | Convention | Current / next |
|---|---|---|
| Model | `M<major>.<minor>` | `M1.0` baseline; `M2.1–M2.5` historical no-edge; `M3.x` next |
| Strategy | `S<major>.<minor>` | `S1.1–S1.5` historical; `S2.x` closed; `S3.x` after an M3 baseline |
| Portfolio | `P<major>.<minor>` | `P3.x` after an accepted S3 strategy |
| Policy | `POL<major>.<minor>` | `POL3.x` after an accepted P3 portfolio |
| Execution | `E<major>.<minor>` | `E3.x` with the accepted stack |

Technical schema versions (`quantrule.data/v3`, `quantrule.execution/v2`,
`quantrule.model-spec/v2`) are file-format versions, not model or strategy
identities. Current configs gain an `id` field with the M/S/P/POL identity.

## 6. Legacy-token allowlist

The P2 legacy check may report old names only in:

- `docs/adr/**`
- `docs/audits/**`
- `docs/improvement/**`
- `docs/ai-transparency-log/**`
- `docs/execution-plans/**`
- `docs/releases/**`
- `docs/reports/**`
- `docs/model/2026-11-03/{adx-verification,claim-validation,path-validation}.md`
- `docs/model/2026-11-04/{barrier-path-5m-onset,compression-*,path-validation-v4}.md`
- `data/improvement/**`
- `data/research/**`

Current `crates/**`, `config/**`, `docs/architecture/**`, `docs/model/2026-11-05/**`,
`docs/config/**`, `docs/tutorials/**`, and `README.md` must not contain old model,
strategy, or architecture labels after P2–P7.

## 7. Deletion order

1. P2 records aliases and renames the current contract.
2. P3 deletes old model modules and their tests.
3. P4 deletes old commands, parsers, and configs.
4. P5 replaces panel/session and formula contracts.
5. P6 deletes old docs and tutorials.
6. P7 runs the legacy scan and closeout.

## 8. Naming aliases

This is the only current-surface file that maps old names to current IDs. Other
current docs, code, tests, and README tables use the prefixed ID only.

| Old name | Current ID | Kind | Note |
|---|---|---|---|
| model v4 | `M1.0` | Model | Current model engine |
| model v3 | historical model label | Model | Pre-family; not part of M1.x or M2.x |
| strategy v6 | `S1.1` | Strategy | Confirmed-level breakout |
| strategy v7 | `S1.2` | Strategy | Failed-level-test fade |
| strategy v8 | `S1.3` | Strategy | Event composite |
| strategy v9 | `S1.4` | Strategy | 1m compression breakout |
| strategy v10 | `S1.5` | Strategy | Compression bracket family |
| `M2.x` | `MR2.x` (historical) | Model research | Research family 2 on `M1.0`; historical IDs retained |
| `M3.x` | `MR3.x` (historical) | Model research | Research family 3 on `M1.0`; historical IDs retained |
| `M4.x` | `MR4.x` (historical) | Model research | Research family 4 on `M1.0`; historical IDs retained |
| `MR5.x` | `MR5.x` | Model research | Research family 5 on `M1.0`; current forward convention |
| `MR5.1-C01` | `MR5.1-C01` | Model research | Hypothesis 1, configuration variant 01 |

The `M2.x`–`M4.x` records keep their original IDs. The `MR2`–`MR4` aliases are
for cross-reference only; they are not written back into historical artifacts.
The `MR` prefix separates research families from model versions: `M1.0` is the
model, `MR5.1-C01` is a research cell on it.


No deletion starts before the P0 inventory is approved.
