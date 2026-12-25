# Whole-Project Audit — 2026-12-25

- Date: 2026-12-25 (UTC)
- Status: Published
- Scope: whole repository at baseline `fc05b7847fed23a4a17bd28b14cd57c47741ee2e` (`main`), excluding prior audit documents as requested
- Method: read-only code and contract inspection, targeted execution of the derived-analysis and chart paths, `cargo fmt --all -- --check`, `cargo run --quiet -p quantrule-governance -- check --all`, and `bun run check` in `apps/web`
- Claim type: Audit record; no model, strategy, or edge claim
- Findings: 42 confirmed (0 Critical, 29 Major, 13 Minor); 0 hypotheses; no code, test, issue, or PR changes made

## Summary

The repository is formatting-clean, passes all governance checkers, and
type-checks the browser client. The audit found 42 confirmed defects across the
derived analysis and chart read models, model/simulation/backtest edge
semantics, evidence research sequencing and retention, client contract parity,
and governance evaluator validation/statistics.

The most consequential defects are:

- Derived benchmark/regime metrics and charts mis-handle the supported close
  timestamp convention and intraday execution grids (`AUD-2026-12-25-01` through
  `-04`).
- Several advertised research metrics are unavailable or computed from the
  wrong provenance/denominator, and Monte Carlo drawdown is not peak-relative
  (`-06`, `-08`, `-09`).
- Model readings/events have availability, state-retention, null-vs-zero, and
  parameter-registry violations (`-12`, `-13`, `-33` through `-35`).
- Evidence-service research create can exhaust ID sequences, and object deletion
  races new blob owners (`-14`, `-15`).
- Client/contract/UI parity gaps hide `model_confirmation`, partition
  instruments, baseline model identity, and mishandle token-mode 401 state
  (`-16` through `-19`, `-38`, `-41`, `-42`).
- Governance evaluators have split leakage, negative-direction rejection,
  bar-index/array-index confusion, input-validation gaps, and panic/overwrite
  paths (`-20` through `-28`).
- Multi-model merge, v5 catalog validation, simulation metadata, and risk
  sizing have confirmed correctness defects (`-10`, `-11`, `-29` through `-32`,
  `-36`, `-39`, `-40`).

This document records the Stage 1 audit; the remediation plan was approved on 2026-12-25 and findings are `In progress` during implementation.


## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-25-01 | Major | analytics | Derived analysis assumes open timestamps and misaligns benchmark/regime evaluation for close-timestamp data | `crates/quantrule-evidence-service/src/routes/runs/artifact_read.rs:34-77`; `crates/quantrule-research/src/analysis/mod.rs:73-78`; `crates/quantrule-research/src/analysis/benchmark.rs:52-70`; `crates/quantrule-data/src/metadata.rs:42-63`; `docs/config/2026-12-17/canonical-ohlcv.md:84-90`; repro below | Every benchmark-derived metric and regime attribution is wrong or stale for supported close-convention datasets | A / B / C | A | Re-run the close-convention reproduction; add benchmark/regime test for close convention | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-02 | Major | analytics | Equity and benchmark charts overlay execution-timeframe candles on daily equity by independent indices | `crates/quantrule-backtest/src/portfolio/ledger.rs:521-538`; `crates/quantrule-evidence-service/src/routes/runs/artifact_read.rs:34-77`; `crates/quantrule-evidence-service/src/routes/runs/charts.rs:312-343,515-550`; `crates/quantrule-research/src/chart.rs:166-183` | Intraday runs show a misleading benchmark line and non-comparable time axes | A / B / C | A | Chart test with H1 execution and daily equity proving daily aligned points | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-03 | Major | analytics | Monthly and yearly return charts pair labels with the wrong period after dropping null returns | `crates/quantrule-evidence-service/src/routes/runs/chart_series.rs:18-56`; `crates/quantrule-evidence-service/src/routes/runs/charts.rs:358-399`; `crates/quantrule-research/src/chart.rs:201-245` | Every monthly and yearly chart labels visible bars with the preceding period | A / B / C | A | Chart test asserting each rendered return label matches its period | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-04 | Major | analytics | Chart manifest advertises charts whose renderer precondition fails, returning `run.invalid` | `crates/quantrule-evidence-service/src/routes/runs/charts.rs:92-107,262-273`; `crates/quantrule-evidence-service/src/routes/runs/chart_series.rs:18-56,76-107`; `crates/quantrule-evidence-service/src/routes/runs/charts.rs:358-399,655-675` | Normal single-year and short runs expose broken chart URLs despite `available: true` | A / B / C | A | Test single-year and short-run manifests and SVG fetches agree | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-05 | Major | docs / workflow | Current contracts still describe an analytics/qualification artifact bundle that no current run path produces; retired stage code remains live | `docs/config/2026-11-06/engine-artifacts.md:435-453`; `docs/config/2026-11-09/analytics-benchmarks.md:1-8,71-82`; `docs/workflows/strategy-research.md:171-177`; `docs/workflows/portfolio-research.md:149-156`; `crates/quantrule-app/src/stages/backtest.rs:409-430`; `crates/quantrule-app/src/service.rs:416-439`; `crates/quantrule-app/src/stages/analytics/run.rs:1-114` | Operators and researchers look for absent artifacts/files and rely on stale stage semantics | A / B | A | Docs link check plus bundle-name conformance test; grep for dead stage callers | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-06 | Major | analytics | Configured risk-per-trade and max-exposure metrics are always unavailable because analysis reads the wrong provenance artifact | `crates/quantrule-evidence-service/src/routes/runs/analysis.rs:44-60,138-152,438-470`; `crates/quantrule-app/src/stages/execution/run.rs:767-780`; `crates/quantrule-app/src/stages/portfolio/run.rs:516-556`; `crates/quantrule-research/src/analysis/metrics_risk.rs:202-230` | Two advertised risk metrics report `not_published` even when execution published them | A / B / C | A | Add a test fixture with execution provenance risk fields and assert the metrics are available | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-07 | Minor | docs | README migration inventory omits migration `0046` | `README.md:36-40`; `crates/quantrule-evidence-service/src/migrations.rs:198-212`; `crates/quantrule-evidence-service/migrations/0046_seed_revalidated_model_baseline.sql:1-28` | The status line understates the unreleased migration set and baseline seed | A / B | A | Recheck README against registered migrations | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-08 | Major | analytics | Research annualization computes the wrong periods-per-year denominator | `crates/quantrule-research/src/analysis/mod.rs:392-413` | Annualized volatility, downside deviation, Sharpe, Sortino, alpha, and information ratio are scaled by a too-small factor | A / B | A | Unit test for 2, 3, and 365 consecutive daily equity points | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-09 | Major | analytics | Monte Carlo max drawdown subtracts return fractions instead of computing peak-to-trough equity drawdown | `crates/quantrule-research/src/analysis/statistics.rs:50-78`; `docs/manual/21-metric-dictionary.md:197-200` | `monte_carlo_max_drawdown_p95` and the chart can report impossible drawdowns | A / B | A | Test `[1.0,-0.5]` paths and assert fractional drawdown | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-10 | Major | simulation | Meta candidate can select a cell whose missing context can never match the check | `crates/quantrule-simulation/src/meta.rs:402-451,455-502,552-577` | High-return missing-context cell is always underpowered in the check | A / B | A | Meta build/check test with `ema_stack=None` and `atr_ratio=None` marks | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-11 | Major | data/API | V5 config catalog validation omits model-identity and ladder cross-checks enforced by the real loader | `crates/quantrule-data-service/src/configs/scan.rs:140-155`; `crates/quantrule-app/src/config/run.rs:134-176,298,389-520`; `crates/quantrule-app/src/config/data.rs:315-365` | Catalog can mark invalid v5 configs valid; runs fail later instead of at upload/validation | A / B | A | Catalog-vs-loader parity test for invalid identities and model_timeframes | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-12 | Major | model | `opening_range_extension` is published before the opening range completes | `crates/quantrule-model/src/sessions.rs:362-410`; `docs/registry/indicators.json:2998-3022` | Signal reading is available early and uses a partial opening range | A / B | A | Row test asserting extension is `None` while session age is below opening range bars | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-13 | Major | model | Measured-move target state is recomputed per bar and can re-emit the same target hit | `crates/quantrule-model/src/readings/extended/domain_extra.rs:324-338,575-598`; `crates/quantrule-model/src/events/extended/domain_events.rs:235-249` | Duplicate `signal.measured_move_target_hit` events and wrong pending/hit/invalidated state after a hit | A / B | A | Regression test with touch, pullback, retouch of the same target | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-14 | Major | services | Research create consumes an improvement sequence before manifest validation and rerun detection | `crates/quantrule-evidence-service/src/routes/research/create.rs:53-89`; `crates/quantrule-evidence-service/src/routes/research/mod.rs:262-284`; `crates/quantrule-evidence-service/src/research/ledger/postgres.rs:170-205` | Repeated valid submissions or malformed requests can exhaust a day/tier and block new research records | A / B | A | Submit duplicate/malformed creates 99 times then assert sequence still allows a new id | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-15 | Major | services | Object-deletion sweep races a concurrent upload of the same content-addressed blob | `crates/quantrule-evidence-service/src/object_deletions.rs:100-127,180-281`; `crates/quantrule-evidence-service/src/evidence/artifacts.rs:68-76`; `crates/quantrule-evidence-service/src/postgres_runs/finalize.rs:205-227` | Sweep can delete a blob owned by a run/stage that has uploaded but not yet committed its artifact row | A / B | A | Concurrency test with deletion grace elapsed and a concurrent new run sharing the blob hash | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-16 | Major | API/contract | `model_confirmation` is missing from the client contract and browser partition choices | `crates/quantrule-api/src/improvement.rs:71-116`; `contracts/client-surface.json:3037-3052,3278-3291,11594-11601`; `apps/web/src/lib/research.ts:14-21` | The 2023 model-confirmation partition is unreachable from the browser Research form and contract views | A / B | A | Contract check comparing Rust partition values with every contract enum and browser form selection | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-17 | Major | API/contract | `PartitionCoverage.instruments` is omitted from contract, browser, and shell coverage display | `crates/quantrule-api/src/catalog.rs:350-373`; `crates/quantrule-data-service/src/routes/inspect.rs:229-252`; `contracts/client-surface.json` `views.PartitionCoverage`; `apps/web/src/lib/types.ts:468-476` | Multi-instrument partition coverage appears covered even when the instrument is outside the approved universe | A / B | A | Contract/view/UI test asserting the instrument list is rendered and checked | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-18 | Major | API/contract | `BaselineRecord.model_version` is returned and printed by API/CLI but missing from the browser contract/view | `crates/quantrule-api/src/improvement.rs:660-685`; `contracts/client-surface.json` `views.BaselineRecord`; `apps/web/src/lib/research.ts:70-80` | Model baselines lose their model identity in the browser | A / B | A | Golden view-field test comparing Rust struct fields to contract views | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-19 | Major | client | A later 401 in token mode leaves the browser `connected` and retains the rejected token | `apps/web/src/lib/api.ts:120-135`; `apps/web/src/App.svelte:253-256`; `apps/web/src/lib/connection.svelte.ts:102-158`; `apps/web/src/lib/token.ts` | Header stays connected and stored token stays active after gateway token rotation/rejection | A / B | A | Browser test: connected token, rotate provider, trigger 401, assert unauthorized state and token cleared | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-20 | Major | governance | V2 model-characterization cells with `direction: negative` can never pass | `crates/quantrule-governance/src/improvement/model_characterization/v2/protocol.rs:719`; `evaluate.rs:420-438,625-660` | Valid negative-direction cells always grade fail/inconclusive despite meeting criteria | A / B | A | Negative-direction golden cell test through preflight and evaluate_cell | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-21 | Major | governance | Model-claim entries (and interaction outcomes) leak outcomes across split/partition boundaries | `crates/quantrule-governance/src/improvement/model_claim.rs:628-690,705-771`; `model_claim/outcomes.rs:21-60`; `model_claim/interaction.rs:573-710` | Outcomes use bars after `split_end`; horizon is truncated near file end in interaction paths | A / B | A | Split-boundary and end-of-bundle fixtures asserting purge/exclusion and no post-split outcome use | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-22 | Major | governance | `path-validation` and `model-path` treat bar identifiers as vector positions | `crates/quantrule-governance/src/improvement/path_validation/model.rs:74-98,374-399,728-749`; `model_path.rs:228-240,425-442` | Non-zero-based or gapped bar numbering silently evaluates wrong rows or drops valid events | A / B | A | Fixture with bars starting at 100 and with gaps; assert bar-key mapping is used | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-23 | Major | governance | `model-claim` still reports fixed `bar.div_euclid(horizon)` cluster counts | `crates/quantrule-governance/src/improvement/model_claim/stats.rs:506-516`; `crates/quantrule-governance/src/improvement/model_claim.rs:564` | Overlapping windows are counted as independent clusters, overstating effective sample size and p-values | A / B | A | Golden test: entries at bars 19 and 20 with horizon 20 count as one overlap cluster | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-24 | Major | governance | Feasibility parser panics on non-ASCII date input and overflows large timeframe codes | `crates/quantrule-governance/src/improvement/feasibility.rs:225-247,787-801` | Malformed CLI/config input crashes the governance binary or wraps timeframe arithmetic | A / B | A | Tests for 10-byte UTF-8 split and `999999999999999999h` returning a validation error | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-25 | Major | governance | Improvement evaluators accept negative/non-finite statistical parameters | `crates/quantrule-governance/src/improvement/model_prediction.rs` arg parser; `model_claim.rs` arg/claim loaders; `model_path.rs` parse_menu | NaN/inf/negative cost or barrier input can fabricate favorable outcomes or poison JSON metrics | A / B | A | CLI tests rejecting negative/NaN/infinite cost, target, stop, and horizon params | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-26 | Major | governance | Malformed `model-condition` bounds are silently treated as "match every bar" | `crates/quantrule-governance/src/improvement/model_condition.rs:564-631` | Typo/wrong JSON type broadens research condition with no validation error | A / B | A | Negative fixture per condition field type asserting explicit validation error | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-27 | Major | governance | `model-condition --out` equal to `--bundle` overwrites the source bundle before failing | `crates/quantrule-governance/src/improvement/model_condition.rs:125-145` | Invalid invocation mutates input readings.csv and leaves a partial output | A / B | A | Test rejecting same source/output canonical path and preserving source bytes | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-28 | Major | governance | Manifest validator accepts an empty or incomplete frozen tier set | `crates/quantrule-governance/src/improvement/manifest.rs:98-146`; `docs/workflows/run-contract.md` manifest v3 table | Pre-registration can omit the frozen tiers, weakening reproduction contract | A / B | A | Negative manifest fixtures with empty/partial/extra frozen lists | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-29 | Major | app | Merging model bundles keeps conflicting event records instead of failing closed | `crates/quantrule-app/src/stages/strategy/bundle_merge.rs:177-199` | Duplicate event identities with contradictory values reach strategy snapshot and can double count | A / B | A | Merge test with same event identity and changed value asserting conflict error | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-30 | Minor | backtest | Risk budget quantity floors exact decimal step boundaries downward | `crates/quantrule-backtest/src/execution/risk.rs:56-74`; `crates/quantrule-backtest/src/quantity.rs:45-62`; `crates/quantrule-app/src/stages/execution/policy.rs:188-194` | Exact-boundary entries are under-sized or rejected | A / B | A | Direct RiskBudget exact-step test (`0.3/0.1 -> 3` steps) and shared helper use | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-31 | Minor | backtest | Portfolio ledger funding refresh leaves `last_price` stale | `crates/quantrule-backtest/src/portfolio/ledger.rs:207-237,290-313,540-553` | Equity can change at funding without updating open P&L; `final_equity = initial_cash + net_pnl` fails if read before next mark | A / B | A | Unit test asserting invariant immediately after funding at a new mark | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-32 | Minor | backtest | Signal reference excursions are bar-local and valid-until checked on fill bar | `crates/quantrule-app/src/signal/reference.rs:315-337,398-403,549-576`; `docs/config/2026-11-10/strategy-position-excursions.md:30-33` | `StrategyPosition.mfe_atr/mae_atr` do not accumulate since entry and valid_until differs from execution | A / B | A | Parity test comparing reference and execution position fields over multiple bars | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-33 | Minor | model | TSI/Force Index zero-cross emits `-1` when the new value is exactly zero | `crates/quantrule-model/src/events/extended/domain_events.rs:87-116`; `docs/registry/indicators.json:6634-6655,6771-6790` | Asymmetric false directional event at an exact-zero boundary | A / B | A | Edge test positive→zero and negative→zero for both indicators | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-34 | Minor | model | `equal_highs_lows` uses an unregistered tolerance field instead of `model.band.atr` | `crates/quantrule-model/src/readings/extended/domain_extra.rs:300-301`; `crates/quantrule-model/src/events/extended/domain_events.rs:213`; `docs/registry/indicators.json:2602-2620` | An unregistered number changes model output and can diverge from registered `band_atr` | A / B | A | Set band_atr and tolerance separately; assert output follows registered parameter | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-35 | Minor | model | `signal.profile_va_breakout` substitutes missing RVOL with `0.0` | `crates/quantrule-model/src/events/extended/profile.rs:135-136`; `docs/registry/indicators.json:3980-3999` | Missing measurement is fabricated as zero, violating null-vs-zero rule | A / B | A | Edge test with `rvol20=None` asserting no event and no fabricated value | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-36 | Minor | simulation | Check configuration accepts side filters that can never match | `crates/quantrule-simulation/src/check.rs:130-223,557-565` | Malformed config silently yields zero rows and underpowered verdict instead of error | A / B | A | Validation tests for `wick_min` without `wick_column` and `close_back` with zero confirmation bars | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-37 | Minor | document | Trailing page break creates an extra header-only page | `crates/quantrule-document/src/layout.rs:72-88,190-200` | PDF page count and blank/header-only pages are wrong | A / B | A | Golden layout test for trailing and leading page breaks | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-38 | Minor | gateway | Research/document email idempotency key omits profile id | `crates/quantrule-gateway/src/document_email.rs:94-111,468-487`; `crates/quantrule-evidence-service/src/routes/research/create.rs:78` | Same user's second profile with same improvement id can be suppressed as `already_sent` | A / B | A | Test two owned profiles with colliding improvement ids each sending once | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-39 | Minor | services | Backtest worker temp workspaces use predictable names and are never swept after a crash | `crates/quantrule-backtest-service/src/backtest/workspace.rs:199-228`; `crates/quantrule-backtest-service/src/main.rs:51-64` | Candle/config data can persist in `/tmp` after crash; predictable names allow local pre-creation DoS | A / B | A | Kill/restart test and startup sweep test for `quantrule-worker-*` older than a deadline | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-40 | Major | services | Signal artifact registration/read paths have no effective size cap | `crates/quantrule-runtime/src/client/http.rs:564-578`; `crates/quantrule-data-service/src/artifacts/routes.rs:122-157,166-239,360-382`; `crates/quantrule-strategy-service/src/resolve.rs:65-112` | Authenticated user can force unbounded object reads/allocations across services | A / B | A | Oversized-object test asserting bounded rejection/streaming | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-41 | Minor | API/contract | `SkippedRow.reason` contract enum is stale and omits actual tolerant-ingest codes | `contracts/client-surface.json:9306-9312`; `crates/quantrule-api/src/catalog.rs:134-143`; `crates/quantrule-data-service/src/tolerant.rs:73-115,228-236` | Contract enum disagrees with server reason vocabulary | A / B | A | Checker comparing contract enum to tolerant reason literals | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |
| AUD-2026-12-25-42 | Minor | docs/client | Current UI/help/docs still say 2023 is excluded from every partition | `contracts/client-surface.json:19817`; `apps/web/src/lib/ProgrammePartitions.svelte:159`; `apps/web/src/lib/DatasetsPanel.svelte:406,503`; `docs/config/2026-11-25/research-readiness.json:25`; `crates/quantrule-data-service/src/routes/inspect.rs:200-217` | Users receive contradictory partition policy despite server covering `model_confirmation` | A / B | A | Grep/checker asserting all current partition docs agree with server coverage | In progress | [Plan](../../execution-plans/2026-12-25/whole-project-audit-remediation.md) |

## Findings detail

### AUD-2026-12-25-01 — Derived analysis ignores the declared timestamp convention

- Expected invariant: `quantrule_research::analysis::Candle.time` is the bar
  open time (`crates/quantrule-research/src/analysis/mod.rs:73-78`), and every
  derived benchmark/regime alignment compares that open time to equity dates.
  A close-convention source timestamp is the bar end, not the bar start
  (`crates/quantrule-data/src/metadata.rs:42-63`;
  `docs/config/2026-12-17/canonical-ohlcv.md:84-90`).
- Observed: `parse_candles` copies the raw `timestamp` column from
  `model/readings.csv` into `analysis::Candle.time` without reading
  `model/provenance.json` or converting the timestamp
  (`crates/quantrule-evidence-service/src/routes/runs/artifact_read.rs:34-77`).
  The model bundle writes `candle.timestamp()` directly into that column
  (`crates/quantrule-app/src/artifact/model_bundle/artifacts.rs:92-99`), and
  under the close convention that is `bar_end`
  (`crates/quantrule-data/src/metadata.rs:49-55`). The research benchmark
  alignment then floors each raw timestamp to a UTC day and matches the latest
  close at or before each equity date
  (`crates/quantrule-research/src/analysis/benchmark.rs:52-70`). The same
  pattern is used by the chart regime read model
  (`crates/quantrule-evidence-service/src/routes/runs/chart_series.rs:76-107`).
- Reproduction (external program under `/tmp/opencode/repro`, using the
  workspace `quantrule-research` crate):
  `evaluate` on five daily equity points (`initial_cash = 10,000`, closes
  `100,110,120,130,140`) with candle timestamps at each day start (open
  convention) returns `benchmark_return = 0.3999999999999999` and
  `correlation = 1.0`; with each candle timestamp at the bar end (+86,400 s,
  close convention) it returns `benchmark_return = 0.30000000000000004` and
  `correlation = 0.999990482912863`. The close-convention result silently
  drops the final day's benchmark close and shifts every return by one bar.
- Root cause: the evidence-service read model has no timestamp-convention
  input. `model/provenance.json` records `timestamp_convention`
  (`crates/quantrule-app/src/artifact/model_bundle/bundle.rs:372-396`), and
  domain-model bundles include an `available_at` column
  (`crates/quantrule-app/src/artifact/model_bundle/artifacts.rs:294-300`), but
  the frozen `price-core` bundle uses `readings_csv` with `domain_columns =
  false`, so its `readings.csv` has the raw canonical timestamp and no
  `available_at` column (`artifacts.rs:31-33,57-75`); the convention must be
  read from model provenance to normalize it.
- Impact: `benchmark_return`, `excess_return`, `alpha_annualized`, `beta`,
  `correlation`, `information_ratio`, `upside_capture`,
  `downside_capture`, and all regime rows (`regime_*`) are wrong for any
  dataset configured with `timestamp_convention: "close"`. The chart
  `regime_performance` is likewise shifted. Derived evaluation is advertised
  as current and evidence-grade descriptive output, so silent wrong numbers
  affect research review.
- Affected contracts/docs: `docs/manual/21-metric-dictionary.md:161-168,208-211`;
  `docs/config/2026-12-17/canonical-ohlcv.md`; run analysis route contract.
- Dependencies: `model/provenance.json` (or the `available_at` column) must be
  available in the run artifact set and parsed by the evidence read model.
- Effort: small-to-medium (add timestamp-convention parsing, normalize candles
  to bar start, add close-convention benchmark/regime tests).

#### Options

A. Read the model provenance `timestamp_convention` (with the readings
`available_at` column or the execution timeframe) in the evidence analysis and
chart data loaders and convert each parsed timestamp to `bar_start` before it
enters `analysis::Candle`; add a close-convention regression test.
B. Change the model artifact writer to emit `bar_start` in the `timestamp`
column for close-convention runs; this changes the frozen artifact bytes and
breaks the current `timestamp_convention` compatibility rule.
C. Require open-timestamp data for derived analysis and mark close-convention
runs unavailable in the analysis route; this avoids wrong numbers but reduces
a supported configuration to an unsupported one.

#### Recommendation

A. Keep the artifact contract stable and convert at the evidence boundary,
using the recorded convention as the single source of truth.

#### Verification

A close-convention analysis fixture with known daily closes must return the
same benchmark return and correlation as its open-convention equivalent; the
five-day reproduction above must produce `0.4` instead of `0.3`; regime
attribution must use the close ending on the equity date, not the prior day.

#### Links

—

### AUD-2026-12-25-02 — Equity and benchmark charts compare unlike series

- Expected invariant: when a chart overlays strategy equity with a buy-and-hold
  benchmark, both series cover the same time grid and use the same baseline.
  The published equity series has one point per UTC day (the ledger replaces
  an existing point with the same date:
  `crates/quantrule-backtest/src/portfolio/ledger.rs:521-538`).
- Observed: `parse_candles` filters `model/readings.csv` to the execution
  timeframe and returns every execution bar
  (`crates/quantrule-evidence-service/src/routes/runs/artifact_read.rs:34-77`),
  while `charts.rs` builds the strategy series from the daily `data.equity`
  points and the benchmark series from every `data.candles` entry
  (`crates/quantrule-evidence-service/src/routes/runs/charts.rs:312-343,515-550`).
  `chart::multi_line` then maps each series to its own point count, ignoring
  the first tuple value (`crates/quantrule-research/src/chart.rs:166-183`).
  For a 1h execution timeframe, a 40-day run has 40 equity points and roughly
  960 candles; the benchmark line spans 960 indices while the strategy spans
  40, and the benchmark is normalized using the first hourly close divided
  into the first end-of-day equity (`charts.rs:321-330,519-535`).
- Root cause: the chart renderer assumes equity points and execution candles
  share one index grid, which is true only for daily execution.
- Impact: on every run with an execution timeframe below 1D, the `equity`
  chart's benchmark overlay and the `benchmark` chart show a different time
  span, x-axis, and starting baseline from the strategy line. The presentation
  is materially misleading in the browser and in the exported SVG/ZIP.
- Affected contracts/docs: `docs/manual/10-gui-reference.md` chart table;
  `docs/architecture/command-surface.md` chart export; `docs/design.md` chart
  honesty rules.
- Dependencies: a daily benchmark-close alignment helper shared with
  `AUD-2026-12-25-01` (after timestamp normalization).
- Effort: medium (extract one daily aligned benchmark series for charts and
  reuse it in the analysis route).

#### Options

A. Derive a daily benchmark series aligned to equity dates from the execution
timeframe closes (last close of each UTC day) and plot both series on the
equity date grid, using initial cash as the common baseline.
B. Downsample/render only the final execution candle per equity date and keep
the current normalization; equivalent to A for display but still requires a
shared helper.
C. Plot strategy equity on the execution-bar grid by forward-filling within
each day; this invents marks and violates the no-synthetic-mark principle.

#### Recommendation

A. One daily aligned benchmark series should feed both the analysis metrics
and the chart renderers.

#### Verification

Add a chart test with H1 candles and daily equity: assert the benchmark series
has one point per equity date, both series share the same x positions, and the
first/last benchmark values equal the daily closes divided by the initial
cash. Request the `equity` and `benchmark` SVGs and count expected points.

#### Links

—

### AUD-2026-12-25-03 — Monthly and yearly chart labels are shifted

- Expected invariant: each monthly/yearly bar's label names the period whose
  return value is printed beside it.
- Observed: `chart_series::monthly_returns` starts `previous = None`, so the
  first returned month always has `return_fraction = None`
  (`crates/quantrule-evidence-service/src/routes/runs/chart_series.rs:27-36`);
  `yearly_returns` does the same (`chart_series.rs:46-55`). The chart renderer
  builds `labels` from every entry but `values` from `filter_map(Some(...))`
  (`crates/quantrule-evidence-service/src/routes/runs/charts.rs:358-399`), and
  `chart::bars` zips `labels.iter()` with `values` (`.zip`), truncating to the
  shorter list (`crates/quantrule-research/src/chart.rs:201-245`). For a
  three-month run with returns Jan `None`, Feb `0.10`, Mar `0.20`, the chart
  renders `2025-01` beside `0.10` and `2025-02` beside `0.20`.
- Reproduction (external chart call under `/tmp/opencode/repro`):
  `chart::bars` with labels `2025-01, 2025-02, 2025-03` and values
  `0.10, 0.20` renders the first value under the `2025-01` label; the
  workspace code produces exactly those unequal lengths.
- Root cause: values are filtered without filtering the parallel labels; the
  first-period null and any missing-period null shift every subsequent label.
- Impact: monthly and yearly return charts in the browser and exported SVGs
  report every visible bar under the wrong period. Because the first period
  is always null, every run's monthly/yearly chart is affected.
- Affected contracts/docs: `docs/manual/10-gui-reference.md` chart table;
  `docs/architecture/command-surface.md`.
- Dependencies: none beyond the chart helper.
- Effort: small (filter pairs or calculate the first return from
  `initial_cash` and use paired rows).

#### Options

A. Build the chart values and labels from the same filtered pairs (only
periods with a defined return), retaining the documented first-period-absent
behavior.
B. Compute the first period return against `initial_cash` in the chart helper,
matching the research analysis monthly/yearly tables, so the first label and
value also align.
C. Keep labels/values separate and pad null values with a placeholder bar;
this still needs an explicit display rule and differs from the documented
chart behavior.

#### Recommendation

A or B; B is preferable if chart and analysis monthly/yearly tables are meant
to agree, while A preserves the helper's documented first-period behavior.

#### Verification

Add a chart test with one starting month (null) and two following months:
assert the SVG text pairs each label with the value for that month and the
number of label/value pairs equals the filtered return count.

#### Links

—

### AUD-2026-12-25-04 — Chart manifest availability disagrees with the renderer

- Expected invariant: `GET /runs/{id}/charts` marks a chart `available: true`
  only when `GET /runs/{id}/charts/{id}.svg` succeeds for the same run state.
- Observed: the manifest predicates in
  `crates/quantrule-evidence-service/src/routes/runs/charts.rs:262-273` are
  weaker than the renderer guards:
  - `monthly_returns` and `yearly_returns` are marked available whenever
    `data.equity` is non-empty, but the renderer returns `None` when every
    return is `None` (a run inside one month or one calendar year; the first
    return is always `None`, and `values` is empty in a single-period run;
    `chart_series.rs:18-56`; `charts.rs:358-399`).
  - `regime_performance` is marked available when
    `data.candles.len() >= 21 && !data.equity.is_empty()`, but
    `regime_returns` returns empty unless at least 21 aligned benchmark
    returns and at least one loop iteration exist (`chart_series.rs:76-107`),
    so a run with 21 or fewer equity points is advertised then fails.
  - `trade_return` and `monte_carlo` similarly do not account for missing
    optional trade return fractions.
  `get_run_chart` turns a `None` render into `ErrorCode::RunInvalid`
  (`charts.rs:92-107`), so the advertised URL returns an error instead of an
  SVG.
- Root cause: availability is duplicated in the manifest builder rather than
  derived from the same predicate/data preparation as the renderer.
- Impact: normal short and single-period runs expose broken chart links in the
  browser and in the manifest; automated clients that trust `available: true`
  receive `run.invalid`.
- Affected contracts/docs: `docs/architecture/command-surface.md` chart
  export contract; browser `RunChartsPanel` availability handling.
- Dependencies: the chart/data preparation refactor should be shared with
  `AUD-2026-12-25-02` and `AUD-2026-12-25-03`.
- Effort: small-to-medium.

#### Options

A. Prepare each chart once (`Option<PreparedChart>`) and use its presence for
both the manifest and the render route, so availability cannot drift.
B. Tighten each manifest predicate to mirror the renderer (include equity
count, aligned return count, defined trade-return count), with tests for each
boundary.
C. Remove `available` from the manifest and let every chart request return a
structured unavailable error; this changes the client contract.

#### Recommendation

A. One preparation function per chart removes duplicate predicates and keeps
the manifest and renderer consistent.

#### Verification

For a single-year run, a single-month run, a 5-day intraday run, a 21-equity-
point run, and a run with missing trade return fractions, assert every chart
with `available: true` returns 200 SVG and every unavailable chart has a
stable reason and returns the documented unavailable response.

#### Links

—

### AUD-2026-12-25-05 — Stale analytics/qualification artifact contracts and live dead stage code

- Expected invariant: a current contract describes only behavior the current
  code produces; retired commands and their stages are removed or marked
  historical, not left as reachable/current-looking code
  (`AGENTS.md` section 5, section 3 "Content over identity"; deprecation
  retirement contract).
- Observed:
  - `docs/config/2026-11-06/engine-artifacts.md:435-453` is marked
    `Status: Current` and says the run's analytics stage writes
    `<out>/analytics/` into the same run set and that there is no standalone
    analytics command. `docs/config/2026-11-09/analytics-benchmarks.md:1-8`
    names `analytics/benchmarks.csv` and `analytics/metrics.json` as current
    artifacts, and `docs/workflows/strategy-research.md:171-177` and
    `docs/workflows/portfolio-research.md:149-156` list an Analytics bundle
    and Qualification bundle.
  - The current coupled run path writes only `model`, `strategy`, `execution`,
    `portfolio`, `manifest.json`, and `provenance.json`
    (`crates/quantrule-app/src/stages/backtest.rs:409-430`); the worker
    publishes the run directory, and no `/analytics` or `/qualification`
    stage is in the run manifest. The shell's `analytics evaluate` and
    `qualify` commands are explicitly retired
    (`crates/quantrule-shell/src/command/help.rs:484-489`;
    `docs/architecture/command-surface-reference.md:160-165`).
  - `quantrule-app::stages::analytics` and `stages::qualification` still exist
    and expose `AppService::evaluate_analytics` and `AppService::qualify`
    (`crates/quantrule-app/src/service.rs:416-439`;
    `crates/quantrule-app/src/stages/analytics/run.rs:1-114`), but no product
    caller invokes them; the only references are their own tests and the
    service methods. The current derived analysis is instead computed on
    demand from published artifacts by `/runs/{id}/analysis`
    (`crates/quantrule-evidence-service/src/routes/runs/analysis.rs:1-200`).
- Root cause: the workflow/artifact documentation was not updated when the
  run moved to the gateway and the local stage commands were retired; the
  retired stage modules were never deleted.
- Impact: researchers following the current workflow look for
  `<out>/analytics/` and `<out>/qualification/` artifacts that runs do not
  produce; maintainers see two live-looking evaluation implementations
  (`stages::analytics` and `quantrule-research`/evidence analysis) that can
  drift, and the repository contradicts its own retirement rule. The existing
  `analytics` stage has a different metric/tables contract from the current
  `/runs/{id}/analysis` response.
- Affected contracts/docs: `docs/config/2026-11-06/engine-artifacts.md`,
  `docs/config/2026-11-09/analytics-benchmarks.md`,
  `docs/workflows/strategy-research.md`,
  `docs/workflows/portfolio-research.md`, `docs/config/README.md`,
  `docs/architecture/command-surface-reference.md`.
- Dependencies: decide whether analytics/qualification are permanently retired
  or needed as explicit diagnostic stages; the latter would require adding
  them to the run manifest and digest contract (a human decision).
- Effort: medium (docs + remove or clearly quarantine dead modules).

#### Options

A. Mark the analytics/qualification artifact sections historical (or delete
them from living docs), update the strategy/portfolio workflow artifact
tables to the current run bundle plus `/runs/{id}/analysis` and
`/runs/{id}/report`, and delete the unused `stages::analytics` and
`stages::qualification` modules plus their service methods (or move them to an
explicitly historical/diagnostic crate path only if needed).
B. Wire an actual analytics/qualification stage into the run pipeline and
include its artifacts in the manifest/digest; this changes the run contract,
canonical digest, and worker behavior and duplicates the on-demand analysis
unless the two are unified.
C. Keep the dead modules but add a feature flag/diagnostic command and update
docs; this retains two implementations and violates the retired-code rule.

#### Recommendation

A. Treat the standalone analytics/qualification stages as retired, align living
docs with the current derived-analysis route, and remove the dead code only
after confirming no external caller exists.

#### Verification

Grep for the retired command names and module callers; run `run submit` on a
fixture and list the manifest artifact names to confirm the documented set;
run `governance check --checker links` and the full workspace gate after doc
and code cleanup.

#### Links

—

### AUD-2026-12-25-06 — Configured risk and exposure metrics read the wrong provenance

- Expected invariant: `configured_risk_per_trade` and
  `configured_max_exposure` report the configured values published by the
  execution/portfolio stage (`docs/manual/21-metric-dictionary.md:148-151`;
  `crates/quantrule-research/src/analysis/metrics_risk.rs:202-230`).
- Observed: `get_run_analysis` parses only `portfolio/provenance.json`
  (`crates/quantrule-evidence-service/src/routes/runs/analysis.rs:44-60,138-152`).
  In `costs`, it looks for
  `provenance["execution"]["per_trade_risk"]` and
  `provenance["execution"]["max_exposure"]`
  (`analysis.rs:438-450`). The portfolio provenance emitted by the portfolio
  stage contains only a `portfolio` object
  (`crates/quantrule-app/src/stages/portfolio/run.rs:516-556`); the
  `execution` object with `max_exposure` and `per_trade_risk` is written to a
  different artifact, `execution/provenance.json`
  (`crates/quantrule-app/src/stages/execution/run.rs:767-780`). Therefore both
  values are always `None` in `AnalysisInput` and the builder emits
  `status: unavailable`, `reason: not_published` for every run
  (`metrics_risk.rs:202-230`).
- Root cause: the analysis read model reads execution configuration from the
  portfolio provenance instead of the execution provenance (or the portfolio
  provenance's missing execution fields).
- Impact: the run analysis always hides the configured risk-per-trade and
  max-exposure limits even though the configuration and `execution/provenance.json`
  publish them; risk review sees two false `not_published` rows.
- Affected contracts/docs: `docs/manual/21-metric-dictionary.md:148-151`; run
  analysis read model; execution/portfolio provenance contract.
- Dependencies: execution/provenance.json must be present in the run artifact
  set (it is published by the backtest worker alongside portfolio artifacts).
- Effort: small (read the execution provenance and merge its config fields
  when building `Costs`; add fixture test).

#### Options

A. Read `execution/provenance.json` in the analysis route (alongside
`portfolio/provenance.json`) and take `per_trade_risk` and `max_exposure` from
its `execution` object; add those fields to the test fixture and assert both
metrics are available.
B. Copy `per_trade_risk` and `max_exposure` into `portfolio/provenance.json`
under a new `execution` object; this duplicates stage configuration and changes
the provenance bytes.
C. Compute the values from the config catalog on demand; this adds a service
dependency to the read model and still needs config resolution.

#### Recommendation

A. Keep the stage provenance ownership intact and read the execution
provenance in the derived analysis loader.

#### Verification

Extend the run-analysis fixture with `execution/provenance.json` containing
`{"execution":{"max_exposure":0.25,"per_trade_risk":0.01}}`; assert
`configured_max_exposure = 0.25` and `configured_risk_per_trade = 0.01` with
`status = available`, and that a missing execution provenance keeps
`not_published`.

#### Links

—

### AUD-2026-12-25-07 — README migration inventory is stale

- Expected invariant: the top-level status line accurately names the
  forward-only migrations present in the unreleased tree.
- Observed: `README.md:36-40` says `v2.5.2` carries migrations `0043`–`0044`
  and the unreleased tree adds `0045`. The tree registers
  `0045_stage_lease_epochs.sql` and `0046_seed_revalidated_model_baseline.sql`
  (`crates/quantrule-evidence-service/src/migrations.rs:203-212`), and the
  release baseline revalidation report records migration `0046` as the seed
  for `MODEL-2026-12-24-01`.
- Root cause: the status line was updated before the model-baseline
  revalidation migration was added.
- Impact: a reader checking the release/migration status undercounts the
  unreleased migration set and cannot tell where the current baseline is
  seeded from the README alone.
- Affected contracts/docs: `README.md` status block.
- Dependencies: none.
- Effort: trivial.

#### Options

A. Update the README sentence to name migrations `0045`–`0046` (with their
purpose) and link the revalidation report.
B. Replace the manual migration list with a link to the registered migration
source so it cannot drift.

#### Recommendation

A or B; B prevents recurrence.

#### Verification

Compare the README text against
`crates/quantrule-evidence-service/src/migrations.rs` and the release note.

#### Links

—

### AUD-2026-12-25-08 — Annualization divides by inclusive days instead of elapsed intervals

- Expected invariant: daily equity points annualize at 365 periods per year.
- Observed: `period()` sets `days = (to - from) / 86_400 + 1` (`crates/quantrule-research/src/analysis/mod.rs:392-405`), while `periods_per_year` divides `(equity.len() - 1)` by that inclusive `days` (`mod.rs:407-413`). Three consecutive daily points (`days = 3`, two daily returns) produce `2 / 3 * 365 = 243.33`, not `365.0`.
- Impact: `volatility_annualized`, `downside_deviation_annualized`, `sharpe_ratio`, `sortino_ratio`, `alpha_annualized`, and `information_ratio` are systematically understated by the annualization factor.
- Options: A. use elapsed days `(last_date - first_date) / 86_400` with `len - 1` spans; B. use `(days - 1)` in the denominator when retaining inclusive days; C. leave and document, which would keep the wrong metric.
- Recommended: A.
- Verification: unit test for 2, 3, and 365 consecutive daily equity points asserts `periods_per_year = Some(365.0)` and the annualized scale.

### AUD-2026-12-25-09 — Monte Carlo max drawdown is not peak-equity relative

- Expected invariant: drawdown is a fraction of peak equity, `(peak_equity - equity) / peak_equity` (`docs/manual/21-metric-dictionary.md:200`).
- Observed: `monte_carlo` compounds return fractions but computes `worst = worst.max(peak - cumulative)` (`crates/quantrule-research/src/analysis/statistics.rs:57-69`). For returns `[1.0, -0.5]`, equity goes `1 -> 2 -> 1` (50% drawdown), while the code tracks cumulative returns `0 -> 1 -> 0` and reports `1.0` (100% drawdown).
- Impact: `monte_carlo_max_drawdown_p95` and the `monte_carlo` chart overstate risk and can publish impossible >100% drawdowns.
- Options: A. track wealth `e = (1 + e) * (1 + r)`, `peak = max(peak, e)`, and report `(peak - e) / peak`; B. track peak cumulative return and divide by `1 + peak`; C. keep raw return difference (incorrect).
- Recommended: A.
- Verification: test `[1.0, -0.5]` and all-loss paths with exact expected fractional drawdowns.

### AUD-2026-12-25-10 — Meta candidate cells with missing context cannot match the check window

- Expected invariant: a candidate selected from marked entries can be evaluated by the check, or is excluded from selection.
- Observed: `cell_table` groups `None` EMA/ATR context into `"unknown"`/`"—"` with `ema_stack_code = None` / `atr_bucket_code = None` (`crates/quantrule-simulation/src/meta.rs:402-451`), while `check_rows` only matches rows with `Some(ema_stack)` and `Some(atr_ratio)` (`meta.rs:455-502`). A selected missing-context cell therefore has `filtered.n = 0` and always grades `underpowered`.
- Impact: high-return missing-context marks can become the candidate and deterministically fail the check instead of being excluded or evaluated.
- Options: A. exclude cells with `None` codes from `best_cell`; B. explicitly support `None` context matches in `check_rows`; C. drop missing-context rows before `cell_table`.
- Recommended: A.
- Verification: meta build/check test with 80 `ema_stack=None`, `atr_ratio=None` bars and marks; assert no missing-context candidate or that it evaluates explicitly.

### AUD-2026-12-25-11 — V5 catalog validation misses checks enforced by the real loader

- Expected invariant: a config marked valid by the data-service catalog must be accepted by `RunConfig::load_with`.
- Observed: `crates/quantrule-data-service/src/configs/scan.rs:140-155` uses `RunConfig::load_v5_references` plus `validate_v5_data_model`. `load_v5_references` parses files without calling `validate_cross` (`crates/quantrule-app/src/config/run.rs:134-176`), and `validate_v5_data_model` only checks the ladder ceiling/overrides (`crates/quantrule-app/src/config/data.rs:315-365`). The real loader enforces `model_id`/`model_ids` and `model_timeframes` cross-rules in `validate_cross` (`config/run.rs:298,389-520`), so a v5 config with missing `model_id` or a `model_timeframes` entry outside the data ladder can be catalogued valid and fail at run submission.
- Impact: config catalog reports `valid: true` for unusable configs and submission/worker errors occur later; validation behavior diverges between catalog and loader.
- Options: A. factor the pack-independent cross/identity checks into a shared validator used by both `load_with` and `validate_v5_data_model`/`load_v5_references`; B. have the catalog refuse v5 structural validation when it cannot run the full cross checks; C. duplicate the checks in the catalog path.
- Recommended: A.
- Verification: catalog-vs-loader parity tests for missing `model_id`, invalid `model_timeframes`, and ladder conflicts.

### AUD-2026-12-25-12 — `opening_range_extension` is available before the opening range completes

- Expected invariant: registry availability is “after opening range bars and ATR” (`docs/registry/indicators.json:2998-3022`).
- Observed: `SessionReadings::compute` updates opening high/low while `state.bars < config.opening_range_bars` (`crates/quantrule-model/src/sessions.rs:362-365`), increments `state.bars` (`:368`), and then publishes `opening_range_extension[bar]` whenever `atr` and opening values exist, with no `state.bars >= opening_range_bars` guard (`:399-410`). At session age 0 the value uses a partial range.
- Impact: a published signal reading is available before its documented availability bar and is computed from an incomplete opening range.
- Options: A. gate the extension block on `state.bars >= config.opening_range_bars`; B. move extension calculation to the first bar after the range freezes; C. change the registry contract to document progressive partial-range extension (less safe).
- Recommended: A.
- Verification: row test asserting `opening_range_extension` is `None` for session ages below `opening_range_bars` and becomes available at the documented bar.

### AUD-2026-12-25-13 — Measured-move target state is not retained and can re-emit a hit

- Expected invariant: target state is `1` hit, `0` pending, `-1` invalidated, `2` ambiguous; one underlying target hit emits once, and `signal.measured_move_target_hit` represents a transition to hit.
- Observed: `measured_move_state` classifies only the current candle (`crates/quantrule-model/src/readings/extended/domain_extra.rs:575-598`) and `domain_extra.rs:324-338` recomputes it for the latest confirmed pivot pair every bar. After a hit, a non-touching bar resets the state to `0`, and a later touch of the same target sets `1` again; `domain_events.rs:235-249` emits another `signal.measured_move_target_hit` when `state == 1 && previous_measured_state != 1`.
- Impact: duplicate target-hit events and misleading pending/hit/invalidated state for the same target; violates one-occurrence event counting.
- Options: A. persist target state per target identity until a new target is confirmed; B. redefine and document the state as a per-bar touch classification and suppress repeat hits; C. emit only on target identity change.
- Recommended: A.
- Verification: regression test with target touch, pullback, and retouch of the same target asserting one hit event and sticky state.

### AUD-2026-12-25-14 — Research create consumes sequences on duplicate and invalid requests

- Expected invariant: a failed validation or a duplicate rerun returns the existing record or an error without consuming a new improvement ID.
- Observed: `create` validates config and partition, then in the loop calls `next_id` (`crates/quantrule-evidence-service/src/routes/research/create.rs:77-89`) before `manifest.validate()` and `find_rerun`. The store's `allocate_improvement_sequence` increments the per-profile/tier/date sequence (`crates/quantrule-evidence-service/src/research/ledger/postgres.rs:170-205`). Identical submissions and invalid manifests consume a sequence value; `next_id` errors at `sequence > 99` (`routes/research/mod.rs:262-284`).
- Impact: a user can exhaust a day's tier sequence with duplicate or rejected submissions, blocking legitimate research creation for that UTC day.
- Options: A. run manifest validation and `find_rerun` before `next_id`; B. make rerun validation and sequence allocation one atomic branch; C. widen/increase the sequence limit (does not fix consumption).
- Recommended: A.
- Verification: submit identical valid requests and malformed manifests 99 times, then assert a new distinct pre-registration still gets an id.

### AUD-2026-12-25-15 — Object-deletion sweep TOCTOU race against new blob owners

- Expected invariant: a content-addressed blob referenced by any live run/stage is never deleted.
- Observed: `object_deletions::sweep_once` checks `object_owned` (`crates/quantrule-evidence-service/src/object_deletions.rs:236-257`) with a standalone `SELECT EXISTS` (`:100-127`), then calls `objects.delete(key)` (`:259`) outside the history/stage gate and without a blob-hash lock. A new run/stage that uploads the same blob before committing its `runs.artifacts`/`stage.artifacts` rows is invisible to the check; the delete can remove its object before finalization verifies it (`evidence/artifacts.rs:68-76`).
- Impact: a live run or stage can fail artifact verification or later lose downloaded bytes; archived/erased content can be deleted under a concurrent new owner.
- Options: A. serialize owner recheck plus delete with a per-blob advisory lock/transaction and recheck under the lock; B. move keys to a trash prefix and recheck after a second grace period; C. hold `history_gate` and `stage_gate` around sweep checks/deletes (only covers same-service locks, still verify cross-process).
- Recommended: A.
- Verification: concurrency test with an old deletion event past grace and a new run committing the same blob hash between owner check and delete; assert blob survives.

### AUD-2026-12-25-16 — `model_confirmation` is missing from client contract and browser UI

- Expected invariant: every `ImprovementPartition` value exposed by the API has a contract option/view enum and browser selection path (CLI/GUI parity).
- Observed: `ImprovementPartition::ModelConfirmation`/`model_confirmation` exists in `crates/quantrule-api/src/improvement.rs:71-116`, but `contracts/client-surface.json` `research.create`/`research.validate` partition options omit it (`3037-3052,3278-3291`) and the coverage/manifest/validation views omit it; `apps/web/src/lib/research.ts:14-21` omits it from the browser union, and the Research form derives choices from `research.create`.
- Impact: the 2023 `model_confirmation` partition is unreachable from the browser Research form and represented as impossible in contract views, conflicting with current partition policy.
- Options: A. add `model_confirmation` to every partition contract enum/view, regenerate, and update browser types/parser copy; B. add a contract-to-Rust enum parity checker and fix consumers from it.
- Recommended: A.
- Verification: jq/contract test asserting every `ImprovementPartition` variant appears in all partition enums and the browser can select it.

### AUD-2026-12-25-17 — Partition instrument coverage is missing from contract, browser, and shell

- Expected invariant: `PartitionCoverage` reports both temporal overlap and the partition's approved instruments, and both clients display/check them.
- Observed: `PartitionCoverage.instruments` is populated by the data service (`crates/quantrule-api/src/catalog.rs:350-373`; `crates/quantrule-data-service/src/routes/inspect.rs:229-252`), but it is absent from the `PartitionCoverage` contract view, `apps/web/src/lib/types.ts:468-476`, and shell `inspect coverage` output (`crates/quantrule-shell/src/output/inspect.rs:34-69`).
- Impact: a multi-instrument dataset overlapping a partition's dates appears covered even when its instrument is outside the approved universe, misleading research preflight.
- Options: A. add `instruments` to the contract view, browser type/table, and shell output and evaluate instrument coverage in the UI; B. expose an explicit `instrument_covered` field alongside the temporal fields; C. keep temporal-only `covered` and rename it so it is not mistaken for full partition eligibility.
- Recommended: A.
- Verification: multi-instrument coverage test asserts instruments are present and an out-of-universe instrument is not shown as eligible.

### AUD-2026-12-25-18 — `BaselineRecord.model_version` is missing from the browser contract

- Expected invariant: API baseline fields appear in the generated view and browser baseline screens.
- Observed: `BaselineRecord.model_version` exists in the API (`crates/quantrule-api/src/improvement.rs:660-685`) and is printed by the shell (`crates/quantrule-shell/src/output/research.rs` baseline output; `docs/manual/09-command-reference.md:64-65`), but the contract `BaselineRecord` view and `apps/web/src/lib/research.ts:70-80` omit it; baseline tables/details do not render it.
- Impact: model baselines lose their model identity in the browser, contradicting CLI parity and the baseline's purpose.
- Options: A. add `model_version` to the contract view, browser type, and baseline tables/details; B. add a Rust-to-contract view-field parity test and regenerate all missing fields.
- Recommended: A plus B.
- Verification: jq/contract test asserts `model_version` appears in the `BaselineRecord` view and browser fixture test renders it.

### AUD-2026-12-25-19 — Browser token-mode 401 leaves `connected` state and stale token

- Expected invariant: a 401 `auth.unauthorized` transitions the browser to `unauthorized` and clears the rejected token, matching the documented `token required` state.
- Observed: `api.ts:120-135` calls `unauthorizedHandler` on any 401; `App.svelte:253-256` handles it only with `clearAuth()` and `clearProfileScope()`, not `forgetToken`/`setToken(null)` and not a connection-state transition. Request token mode with a rotated token: the screen receives 401 but the header remains `connected` and `localStorage` still holds the rejected token; only an explicit `refresh()` enters `unauthorized` (`connection.svelte.ts:102-158`).
- Impact: users continue issuing failing requests with a rejected credential and the status UI is misleading.
- Options: A. in the 401 handler clear the stored token and set connection state to `unauthorized` (or call a dedicated `invalidateToken` action); B. trigger `refresh()` from the handler and let it own the state transition without recursive loops; C. keep the token but mark connection unauthorized (still stale credential).
- Recommended: A.
- Verification: browser test with connected token, backend token rotation, next API 401; assert `connection().state === "unauthorized"`, header shows `token required`, and storage token is null.

### AUD-2026-12-25-20 — V2 characterization rejects all negative-direction cells

- Expected invariant: a protocol cell with `direction: "negative"` passes when its effect meets `-min_effect` and bounds clear in the negative direction.
- Observed: protocol accepts `"negative"` (`crates/quantrule-governance/src/improvement/model_characterization/v2/protocol.rs:719`), but `evaluate.rs:420-438` requires `series.effect > 0.0` and LCB > 0 for an offset result, `evaluate_cell` requires `series.effect >= cell.min_effect` and all HAC/bootstrap LCBs > 0 (`:637-654`), and the randomization tail tests the positive side. Only `monotonic()` handles `Direction::Negative` (`:158-175`). A negative-direction cell with the correct negative effect fails.
- Impact: a valid negative-direction research cell is deterministically reported fail/inconclusive.
- Options: A. make offset effect, min-effect, HAC/bootstrap bounds, and randomization tail direction-aware; B. reject `"negative"` in protocol parsing until supported; C. map negative cells to reversed outcomes (changes evidence).
- Recommended: A.
- Verification: negative-direction golden cell test through preflight and `evaluate_cell` asserting pass when negative bounds meet criteria.

### AUD-2026-12-25-21 — Model-claim outcome construction leaks across splits and truncates interaction horizons

- Expected invariant: an entry is used only when its entry timestamp is inside the split and its full outcome horizon ends at or before `split_end`; interaction outcomes obey the same gap/continuity and cost/horizon rules.
- Observed: `indicator_entries`, `all_bar_entries`, and `event_entries` call `outcome_for(rows, index, horizon, metric)` before checking `within_split` on the entry bar (`crates/quantrule-governance/src/improvement/model_claim.rs:628-771`); `outcome_for` uses `rows[index..=end]` with no `exit_timestamp <= split_end` check (`model_claim/outcomes.rs:21-60`). `interaction::directional_entries`/`directional_barrier` check only entry timestamp, truncate `end` to the last row (`interaction.rs:573-710`), and do not enforce contiguous windows or split exit bounds.
- Impact: validation/confirmation entries are scored using post-split bars, and entries near the file end or across gaps receive truncated/gap-spanning outcomes, contaminating out-of-sample statistics.
- Options: A. construct outcomes through one split-aware helper that rejects entries whose exit timestamp exceeds `split_end` or whose horizon/gap is incomplete, and count them as purged; B. filter after outcome only when `exit_timestamp <= split_end` and require full horizon in interactions; C. forbid split args on these commands (not acceptable for validation).
- Recommended: A.
- Verification: fixture with a last-bar-inside split entry extending past split end, a gap within horizon, and an end-of-file entry near horizon; assert all are excluded/purged.

### AUD-2026-12-25-22 — Path evaluators treat bar identifiers as vector positions

- Expected invariant: `bar`/`available_bar_index` identify rows by bar number; lookups map bar number to vector position and reject missing/gapped bars.
- Observed: `path_validation/model.rs:74-98,374-399` validates `event.available < rows.len()` and indexes `rows[event.available as usize]`; later `load_bundle` indexes hit vectors with `available` and `shuffle_draws` with `event.bar as usize` (`:728-749`). `model_path.rs:228-240,425-442` reads readings into a positional vector and indexes `rows[index]`/`rows[index + horizon]` from the prediction bar without consulting `readings_by_bar`.
- Impact: non-zero-based or gapped bar numbering silently evaluates wrong rows or drops events; no validation error is raised.
- Options: A. build an explicit `bar -> row index` map and translate all event/prediction bars before indexing; B. enforce bars are 0-based contiguous at bundle load and reject otherwise; C. treat bar as index and document/validate input requirement (less robust for archived bundles).
- Recommended: A plus B validation.
- Verification: fixtures with bars starting at 100 and with gaps; assert correct bar mapping and explicit errors for unmapped bars.

### AUD-2026-12-25-23 — Model-claim cluster count still uses retired fixed bucketing

- Expected invariant: cluster count reflects overlap-aware clusters as required by the current evaluator contract, not fixed `bar.div_euclid(horizon)` buckets.
- Observed: `cluster_count` groups entries by `bar.div_euclid(horizon)` (`crates/quantrule-governance/src/improvement/model_claim/stats.rs:506-516`) and publishes that count as `"clusters"` (`model_claim.rs:564`). Entries at bars 19 and 20 with horizon 20 are counted as two clusters even though their outcome windows overlap.
- Impact: published cluster counts and dependent inference treat overlapping windows as independent, overstating sample size and weakening statistical control.
- Options: A. replace cluster_count with the same overlap-aware gap rule used by `research::eval::cluster_stats` (`gap >= horizon` starts a new cluster); B. remove/rename the field until an overlap-aware count is computed; C. keep fixed buckets and update the contract to admit non-independent clusters (weakens validity).
- Recommended: A.
- Verification: golden test expecting one cluster for bars 19 and 20 with horizon 20, and two clusters when gap >= horizon.

### AUD-2026-12-25-24 — Feasibility parser panics on non-ASCII dates and overflows timeframe multiplication

- Expected invariant: malformed date/timeframe input returns a validation error; library code never panics on invalid input.
- Observed: `parse_date_text` checks byte length then slices `text[0..4]`, `[5..7]`, `[8..10]` (`crates/quantrule-governance/src/improvement/feasibility.rs:787-801`); a 10-byte UTF-8 string with a multibyte character crossing a slice boundary panics. `parse_timeframe` computes `value * unit` without checked arithmetic (`:225-247`); `999999999999999999h` overflows.
- Impact: malformed strategy/data/manifest input crashes the governance CLI and violates the no-panic input boundary.
- Options: A. validate ASCII bytes before slicing or parse bytes directly; use `checked_mul` and return `ConfigError`-style error; B. reject unsupported chars and bound timeframe range with explicit limits; C. catch panics at CLI boundary (does not fix library contract).
- Recommended: A.
- Verification: unit tests for byte-length-10 Unicode input and huge timeframe/suffix values returning errors without panic.

### AUD-2026-12-25-25 — Improvement evaluators accept negative or non-finite parameters

- Expected invariant: cost is finite and non-negative; target/stop/horizon are finite and positive; invalid CLI/claim inputs are rejected before computation.
- Observed: `model-prediction` argument parser validates partition/horizon/primary cells/alpha but not `cost_bps` finite/non-negative or `target_atr`/`stop_atr` finite/positive; `parse::<f64>` accepts `NaN`/`inf`/`-inf` (`crates/quantrule-governance/src/improvement/model_prediction.rs` parse_args); `model-claim` claim/arg loaders similarly accept non-finite/negative threshold/cost (`model_claim.rs`, `model_claim/claim_loader.rs`); `model_path` accepts non-finite costs and horizon overflow paths.
- Impact: negative costs or NaN barriers can fabricate favorable outcomes, poison JSON metrics, or panic on overflow.
- Options: A. centralize a finite/range validator used by every improvement evaluator argument and claim loader; B. duplicate local checks in each parser; C. reject only non-finite values and allow negative cost (incorrect).
- Recommended: A.
- Verification: CLI/library tests rejecting negative/NaN/infinite cost, target, stop, horizon, and draw inputs consistently across evaluators.

### AUD-2026-12-25-26 — Malformed model-condition bounds silently become match-all

- Expected invariant: every condition field has the declared JSON type and invalid values are rejected.
- Observed: `load_condition` only checks allowed keys (`crates/quantrule-governance/src/improvement/model_condition.rs:185-228`), while `column_condition` reads `min`/`max` with `.and_then(Value::as_f64)` and `level_age_max`/`level_touches_min` with `as_i64` (`:564-631`). A wrong type becomes `None`, disabling that constraint; e.g. `{"kind":"column","column":"rsi","min":"oops"}` passes validation and marks every row. Sequence fields `same_level`/`level_tolerance_atr` similarly default via `unwrap_or`.
- Impact: a typo or malformed condition silently broadens/narrows a research condition and corrupts downstream claim bundles.
- Options: A. validate exact field types and reject wrong/null combinations; B. parse into a typed condition struct with serde/validation; C. keep permissive parsing but warn (still risks corruption).
- Recommended: A or B.
- Verification: negative fixtures for each condition field returning a validation error, plus a valid golden condition output.

### AUD-2026-12-25-27 — `model-condition` can overwrite its source bundle

- Expected invariant: a tool never mutates its input bundle; same-path output is refused or written atomically to a distinct target.
- Observed: `model-condition` writes `out/readings.csv` (`crates/quantrule-governance/src/improvement/model_condition.rs:137`) before copying `prediction.csv`, `events.csv`, `levels.csv`, and `panel.csv` from the source bundle (`:138-143`). If `out` equals `bundle`, `readings.csv` is overwritten first and then `fs::copy` collides/fails, leaving the source partially modified.
- Impact: invalid invocation corrupts the input bundle and leaves partial output.
- Options: A. canonicalize `out` and `bundle` and reject equality; also stage writes in a temp dir and rename; B. write all artifacts before touching outputs and never copy onto self; C. refuse only when paths string-equal (still vulnerable to aliases/symlinks).
- Recommended: A.
- Verification: test `out == bundle` errors and leaves source bytes unchanged; test same via symlink/relative alias.

### AUD-2026-12-25-28 — Manifest validation accepts empty or incomplete frozen sets

- Expected invariant: v3 manifest `frozen` is exactly the tiers held fixed for the run, excluding `changed`/`tier` (`docs/workflows/run-contract.md` manifest v3 table and validator description).
- Observed: `manifest.rs:98-146` validates only that listed entries are valid unique tiers and do not include `changed`/`tier`; it never requires the two expected frozen tiers. `{"tier":"model","changed":"model","frozen":[]}` passes.
- Impact: pre-registration can omit the frozen boundary and still validate, weakening reproducibility/governance.
- Options: A. require `frozen` to equal the exact complement of `changed` among the three tiers (or declared protocol set); B. require at least one frozen tier and cross-check required counts; C. leave permissive (contract violation).
- Recommended: A.
- Verification: negative fixtures for empty, missing-one, extra, duplicate, and containing changed/tier frozen lists.

### AUD-2026-12-25-29 — Multi-model merge does not fail closed on conflicting events

- Expected invariant: merging model bundles unions identical events, rejects contradictory values for the same event identity, and never double-counts.
- Observed: `bundle_merge.rs:177-199` collects events by `!target.contains(event)` and only sorts them; two records with the same identity but different `direction`/`primary`/`reference`/`subtype` are both retained. State and reading-column merges have explicit conflict checks (`:110-123,142-175`), but events do not.
- Impact: strategy snapshots can contain duplicate event identities with contradictory values, enabling duplicate evidence and double-counted event conditions.
- Options: A. key events by stable identity and reject differing values with a conflict error; B. deduplicate by identity using a deterministic error on disagreement; C. keep exact-equality union and rely on callers (unsafe).
- Recommended: A.
- Verification: merge test with same event identity and changed primary/direction asserting conflict error; duplicate identical event appears once.

### AUD-2026-12-25-30 — Risk budget floors exact decimal step boundaries downward

- Expected invariant: exact decimal boundaries such as `0.3 / 0.1` floor to 3 steps using the shared tolerant `floored_steps` helper.
- Observed: `RiskBudget::quantity` uses raw `(capped / step).floor()` (`crates/quantrule-backtest/src/execution/risk.rs:56-74`), and `cap_entry_quantity` uses the same raw floor (`crates/quantrule-app/src/stages/execution/policy.rs:188-194`). For `max_loss=6`, `fill=100`, `stop=80`, `step=0.1`, the budget admits `0.3`, but `0.3/0.1` binary-rounds to `2.999...` and produces `0.2`.
- Impact: exact-boundary entries are under-sized or rejected; fill quantities and returns diverge from the shared quantity arithmetic.
- Options: A. use `floored_steps(capped, step)` and `normalize_quantity` in both paths; B. round to a relative tolerance locally; C. accept under-sizing (changes results).
- Recommended: A.
- Verification: direct `RiskBudget` exact-boundary test and parity test with `cap_entry_quantity`.

### AUD-2026-12-25-31 — Portfolio ledger funding refresh leaves `last_price` stale

- Expected invariant: `final_equity - initial_cash = net_pnl` and `open_pnl` reflects the same mark used for equity/drawdown.
- Observed: `apply_funding` computes equity from the boundary `price` and refreshes equity state (`crates/quantrule-backtest/src/portfolio/ledger.rs:207-237`) but never sets `self.last_price`. `metrics()` and `open_pnl()` (`:290-313,540-553`) then use the older `last_price`, so calling `metrics()` between `apply_funding` and the next `mark()` violates the invariant.
- Impact: public ledger state is internally inconsistent; current stage runners happen to call `mark()` next, masking the bug, but callers/tests reading after funding get wrong P&L.
- Options: A. set `self.last_price = Some(price)` when funding refreshes equity; B. make `open_pnl` use a stored current mark updated by all refresh paths; C. document metrics as undefined between funding and mark (unsafe API).
- Recommended: A.
- Verification: unit test opening a position, marking at one price, applying funding at another, and asserting `metrics()` invariant immediately.

### AUD-2026-12-25-32 — Signal reference excursions are bar-local and valid-until is checked late

- Expected invariant: `StrategyPosition.mfe_atr`/`mae_atr` are maximum favorable/adverse excursions since entry, and a signal intent's `valid_until` is checked at the decision bar as the execution engine does.
- Observed: `reference.rs:315-337,549-576` computes `mfe_atr`/`mae_atr` only from the current candle's high/low (`excursions`), not accumulated since entry. `market_fill_allowed` checks `position <= valid_until` (`reference.rs:398-403`) against the fill bar, while execution checks `valid_until` when the pending action is created (`crates/quantrule-backtest/src/execution/engine/entry.rs:20-23`); an intent allowed on its last decision bar can be rejected by the reference when it tries to fill the next bar.
- Impact: signal-mode strategy decisions reading excursion fields see wrong values; parity between reference position and execution fold drifts.
- Options: A. accumulate `mfe_atr`/`mae_atr` in `ReferencePosition` across bars like the execution engine and check `valid_until` at decision bar; B. remove these fields from the reference until accumulated; C. keep bar-local and change contract (would break giveback semantics).
- Recommended: A.
- Verification: multi-bar position parity test comparing reference `StrategyPosition` and execution engine fields, including expiry boundary.

### AUD-2026-12-25-33 — TSI and Force Index zero-cross emit `-1` at exact zero

- Expected invariant: a zero-cross event's direction is `sign(new value)`; a new value exactly `0` has sign 0 and must not emit a directional `-1`.
- Observed: `domain_events.rs:87-116` tests `(prev > 0) != (value > 0)` and maps any non-positive new value to direction `-1`; positive→zero emits `-1` while negative→zero does not emit. Same pattern for Force Index.
- Impact: false directional event at an exact-zero boundary with asymmetric behavior.
- Options: A. require strict sign crossing (`prev > 0 && new < 0` or `prev < 0 && new > 0`) and direction `sign(new)`; B. emit a zero-direction/flat event on zero touch (changes event schema); C. leave but document (still violates sign).
- Recommended: A.
- Verification: edge tests positive→zero and negative→zero for both indicators assert no event.

### AUD-2026-12-25-34 — Equal-highs/lows uses unregistered tolerance parameter

- Expected invariant: `equal_highs_lows` and `level.equal_highs_lows_test` read registered `model.band.atr` (`docs/registry/indicators.json:2602-2620,6859-6870`); no unregistered number may affect the model.
- Observed: implementation uses `config.equal_highs_tolerance_atr` (`domain_extra.rs:300-301`; `domain_events.rs:213`), a separate `ExtendedConfig`/event config field (`readings/extended/config.rs:99,162`; `events/extended.rs:45,68`) not present in the registry. Setting `band_atr` and `equal_highs_tolerance_atr` differently changes `equal_highs_lows` independently of the registered parameter.
- Impact: unregistered configuration affects published model readings/events; registered parameter cannot control all band-related tests.
- Options: A. replace all uses with `band_atr` and remove the duplicate field; B. register the field as a new parameter and document its separate meaning; C. keep duplicate with same default (still violation).
- Recommended: A.
- Verification: config test varying `band_atr` asserts equal-highs/lows follows it; registry checker confirms no unregistered config fields.

### AUD-2026-12-25-35 — Profile VA breakout replaces missing RVOL with zero

- Expected invariant: a missing measurement is `None` and suppresses an event; it is never replaced by `0.0` (`price-core` numeric contract).
- Observed: `profile.rs:135-136` does `let rvol = readings.rvol20.get(bar).unwrap_or(0.0);` and evaluates `rvol >= 1.5`. Today missing RVOL suppresses by threshold, but the code fabricates a zero and would misbehave if threshold/predicate changes; directly violates the null-vs-zero contract.
- Impact: latent false-event path and literal invalid substitution of missing data.
- Options: A. use `let Some(rvol) = readings.rvol20.get(bar) else { return; }` (or guard without `unwrap_or`) so missing RVOL cannot satisfy; B. explicit `match` with `None => false`; C. keep 0.0 (contract violation).
- Recommended: A.
- Verification: edge test with `rvol20=None` and close outside value area asserts no breakout event and no synthesized reading.

### AUD-2026-12-25-36 — Simulation check accepts impossible side-filter combinations

- Expected invariant: invalid filter combinations fail validation with an explicit spec error.
- Observed: `CheckConfig::validate`/`validate_side_filter` (`crates/quantrule-simulation/src/check.rs:130-223`) do not require `wick_column` when `wick_min` is set (then `passes_filter` uses `""`, `:557-565`) and do not require `confirmation_bars > 0` when `close_back` is set (then `row.confirmation_bar` is `None`, filter fails). Such configs pass validation and always filter out all rows, producing `underpowered` instead of an error.
- Impact: malformed research check config silently returns a misleading no-pattern/underpowered verdict.
- Options: A. reject `wick_min` without a valid wick column and `close_back` with zero confirmation bars; B. coerce/default missing fields and document; C. reject all incompatible combinations at parse time.
- Recommended: A.
- Verification: validation tests for both invalid combinations and a positive valid-filter test.

### AUD-2026-12-25-37 — Trailing page break yields a header-only page

- Expected invariant: a page break at the end (or beginning) of a document does not create an empty page.
- Observed: `layout()` pushes `current` whenever `!current.ops.is_empty()` after initializing/header (`crates/quantrule-document/src/layout.rs:72-88`). `new_page()` adds repeated header ops (`:190-200`), so a trailing `PageBreak` leaves a non-empty page containing only header/footer and pushes it.
- Impact: PDF page counts and printed documents contain spurious blank/header-only pages.
- Options: A. defer page breaks until a content block follows; B. push a page only when it contains content ops beyond repeated header/footer; C. ignore trailing page break during layout.
- Recommended: A.
- Verification: golden layout/page-count tests for leading, trailing, and consecutive page breaks.

### AUD-2026-12-25-38 — Research/document email idempotency lookup ignores profile

- Expected invariant: the email idempotency key is scoped to the profile that owns the source record (records and improvement IDs are profile-scoped).
- Observed: `document_email_key` returns `(kind, source_id[, baseline])` without profile (`crates/quantrule-gateway/src/document_email.rs:94-111`), and `claim_email_limited` is keyed by gateway `user_id` + kind + subject (`:468-487`). Research IDs are allocated per profile (`research/ledger/postgres.rs:170-205`), so a user who owns two profiles with the same improvement id (for example both `MODEL-2026-12-25-01`) can email the first comparison and get `already_sent` for the second profile's distinct record.
- Impact: silent suppression of a requested email for a second profile and incorrect idempotency across profile scopes.
- Options: A. include `profile_id` in the email subject key for profile-scoped documents; B. make improvement IDs globally unique per user (changes allocation contract); C. reject duplicate subject keys across profiles (still loses email).
- Recommended: A.
- Verification: gateway test with two owned profiles producing colliding research IDs and baseline; both email sends succeed once, repeats return already_sent.

### AUD-2026-12-25-39 — Backtest worker temp workspaces are predictable and unswept

- Expected invariant: crash-safe private workspaces use non-predictable names and stale directories are swept.
- Observed: `workspace.rs:199-228` creates `quantrule-worker-{pid}-{counter}` (predictable, no collision retry) and `Drop` removes only on normal return; startup sweeps only `quantrule-stage-model-` dirs (`crates/quantrule-backtest-service/src/main.rs:51-64`). A SIGKILL leaves candle/config files in `/tmp` indefinitely; local pre-creation can then make `create_dir` fail.
- Impact: retained sensitive data and disk growth after crashes; local temporary directory squatting/DoS.
- Options: A. use `quantrule_runtime::temp::private_directory` with randomized suffix/retry and add startup sweep for `quantrule-worker-*`; B. only add sweep (predictable name remains); C. leave (retention/predictability).
- Recommended: A.
- Verification: startup sweep test with old worker dir and kill/restart integration asserting cleanup.

### AUD-2026-12-25-40 — Signal artifact read/registration path has no effective size bound

- Expected invariant: artifact inputs are bounded or streamed; a single profile request cannot force unbounded service memory.
- Observed: `HttpServiceClient::get_signal_bytes` reads with `usize::MAX` (`crates/quantrule-runtime/src/client/http.rs:564-578`), `register_artifact_metadata` reads the whole stored object without checking `MAX_ARTIFACT_BYTES` (`crates/quantrule-data-service/src/artifacts/routes.rs:166-239`), `stored_bytes` similarly reads and hashes the entire object (`:360-382`), and `quantrule-strategy-service/src/resolve.rs:65-112` writes signal bytes without a size cap. The direct PUT route caps at 64 MiB (`routes.rs:122-157`), but metadata-only registration bypasses that path.
- Impact: an authenticated profile can force multi-hundred-MiB/GiB allocations across data/strategy/runtime processes, potentially OOMing shared services.
- Options: A. enforce a single configured artifact size cap on registration/read/strategy write and stream/hash before allocating; B. add a higher explicit signal cap and reject over-size objects; C. leave unbounded for signal artifacts (DoS risk).
- Recommended: A plus B.
- Verification: oversized-object test at metadata registration and `GET /signals/{id}/bytes` asserting bounded rejection and no full allocation.

### AUD-2026-12-25-41 — `SkippedRow.reason` contract enum omits actual tolerant-ingest codes

- Expected invariant: contract enum matches the stable reason vocabulary emitted by tolerant ingest.
- Observed: `contracts/client-surface.json:9306-9312` lists only `field_count`, `invalid`, `misaligned`, `duplicate`, `out_of_order`; `crates/quantrule-api/src/catalog.rs:134-143` documents `line_too_long`, `row_limit`, `timestamp`, `number`, `price`, `volume`, `ohlc` (and `unexpected_header`), and `quantrule-data-service/src/tolerant.rs:73-115,228-236` emits those plus `unexpected_header`.
- Impact: clients/validators relying on the contract enum reject or mis-handle real tolerant-ingest responses; `invalid` is advertised although not emitted.
- Options: A. update the contract enum to the full set (derived from the API/server vocabulary); B. make the field a documented string without a stale enum; C. leave contract stale (wrong).
- Recommended: A.
- Verification: checker comparing contract enum to tolerant-ingest reason literals.

### AUD-2026-12-25-42 — Current UI/help/docs still say 2023 is excluded from every partition

- Expected invariant: current documentation, help, and UI reflect the current allocation: 2023 belongs only to `model_confirmation`.
- Observed: `contracts/client-surface.json:19817` glossary says 2023 belongs to none; `apps/web/src/lib/ProgrammePartitions.svelte:159`, `DatasetsPanel.svelte:406,503`, `InspectPanel.svelte:347` retain the excluded-2023 warning text; `docs/config/2026-11-25/research-readiness.json:25` still states “2023 is excluded from every partition”; the server now always returns `excluded_2023 = false` and reports `model_confirmation` coverage (`crates/quantrule-data-service/src/routes/inspect.rs:200-217`). The dead branches remain.
- Impact: users and agents reading help/UI/readiness records receive contradictory partition policy and may avoid valid confirmation data.
- Options: A. update contract glossary, generated help, UI copy, and readiness record to say 2023 is covered only by `model_confirmation` and remove dead warning branches; B. keep `excluded_2023` for historical clients but mark it deprecated and update displayed copy; C. leave (current docs contradict code).
- Recommended: A.

## Limitations and unexamined areas

- The full `tools/gate.sh` workspace suite and composed/live Docker tiers were
  not run in this audit; the repository's own governance checks, formatting
  check, and browser type check were run and passed.
- Multi-host/HA deployment scripts, the document PDF raster golden suite,
  and live gateway/SMTP paths were inspected only by code and existing
  contract checks, not exercised against a running stack.
- Historical audit/refactor/assessment records and prior execution plans were
  intentionally excluded as requested; this document records only fresh
  findings from the current tree.
