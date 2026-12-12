# Whole-Project Refactor Assessment

- Date: 2026-12-12 (UTC)
- Status: Assessment complete and approved 2026-12-12; REF-2026-12-12-01 through -04 are `Verified` (2026-12-12; merged in PRs #1654-#1657; verification in PR #1658); REF-2026-12-12-05 through -10 are `Triaged` in the follow-up queue; REF-2026-12-12-11 is an `Open` Info watch-list
- Scope: Rust modules, HTTP surfaces, tests, repository layout, documentation, tooling, and the browser client
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Baseline commit: `d3ba09818f5cdd54e79f07a734cd7d59d586e90f`
- Claim type: Behaviour Claim

## Method

One agent performed the Structure Auditor pass. The pass was sequential, not
independent. No code, test, issue, or pull request was changed while assessing;
the only writes are this assessment, its proposed plan, and the AI transparency
log. The full gate was run once at the baseline in the task worktree.

Reproduce the inventory with:

```sh
git rev-parse HEAD
find crates -name '*.rs' -not -path '*/target/*' -exec wc -l {} + | sort -rn | head -40
CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace -- --list | grep -c ': test$'
CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace -- --list --ignored | grep -c ': test$'
./target/gate/debug/qr-governance structure --report --root .
./target/gate/debug/quantrule help | sha256sum
tools/gate.sh
```

The assessment read the module docs, the route and worker seams named below,
the test-family boundaries, the architecture map, the largest browser
components, and the recent commit history. It did not read every module; the
unexamined areas are listed under Limitations.

## Baseline

| Item | Content |
|---|---|
| Commit | `d3ba09818f5cdd54e79f07a734cd7d59d586e90f` |
| Toolchain | `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`, Bun 1.4.2 |
| Test inventory | 4,240 tests listed; 4,187 passed; 53 `#[ignore]` (composed Postgres suites); 0 failed |
| Golden fixtures | Aggregate SHA-256 `bcd2f3a7be3137f41551f511233369890a34b9ec8e57412ad639bda977b98e01` over 293 files under `crates/**/tests/fixtures/*`, sorted by path |
| Representative output | `quantrule help`: 154 lines, SHA-256 `351b4b82c0cada85de53b7b1de32e10f8eca83bdd1be89a4cdfed030834198b3` |
| Gates | Full `tools/gate.sh` PASS, exit 0: fmt, clippy, 4,187 passed, 53 ignored, rustdoc, 39 checkers, and the browser check/test/build (330 Bun tests) |
| Structure check | `qr-governance check --checker structure` PASS; `check --all` PASS |
| Repository size | 1,042 tracked Rust files; 335,292 lines; 794 `src` files / 263,643 lines |
| Browser client | 235 TypeScript/Svelte files; 50,303 lines |
| Documentation | 1,275 tracked Markdown documents; 166,144 lines |
| Records | 642 AI transparency logs, 266 execution plans, 26 audits, 10 refactor assessments |

### Scorecard

| Metric | Before |
|---|---|
| Rust files over 600 / 800 / 900 / 950 / 990 / 1,000 lines, all tracked | 158 / 73 / 34 / 20 / 3 / 1 |
| `src` files over 600 / 800 / 1,000 lines | 126 / 59 / 1 (the generated table) |
| Test modules over 900 lines | 10 |
| Files within 50 lines of the 1,000-line cap | 20 |
| `pub` / `pub(crate)` items | 7,771 / 769 |
| `unwrap`/`expect` lines, structural report (includes inline tests) | 2,252 |
| `unwrap`/`expect` lines, production sources only | 62, mostly mutex/object-store guards or rustdoc examples |
| `#[allow]` attributes | 38, none new blanket suppression |
| Tracked config files | 48 (the historical config corpus was purged on 2026-12-12) |
| Browser files over 1,000 lines | 3: `SimulationChart.svelte` 1,186; `simulation-screens.e2e.ts` 1,106; `clientParity.test.ts` 1,045 |
| Commit touches since 2026-09-01: `default_routes.rs` / `SimulationChart.svelte` / `worker.rs` / `worker/support.rs` | 28 / 12 / 12 / 17 |
| Commit touches since 2026-11-29: `default_routes.rs` / `SimulationChart.svelte` / `worker.rs` / `worker/support.rs` | 27 / 8 / 5 / 8 |
| Commit touches since 2026-11-29: `charts.rs` / `analysis.rs` / ledger `postgres.rs` / `simulation.rs` | 4 / 3 / 5 / 7 |

## Findings

| ID | Impact | Area | Finding | Evidence | Principle | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| REF-2026-12-12-01 | Medium | backtest | The run worker is 991 lines with nine lines of headroom and mixes the run sequence, the claim lease, failure/retry, and artifact publication | `wc -l crates/quantrule-backtest-service/src/backtest/worker.rs` 991; `process` `:101`-`:612`; lease `:612`-`:666`; failure/retry `:667`-`:836`; publish/artifacts `:837`-`:952`; stage progress `:953`-`:991`; 5 commits since 2026-11-29 | cohesion, atomicity | A / B / C | A | No worker module over 600; `process` unchanged; worker, retry, and no-partial-publish tests unchanged; full gate. Verified 2026-12-12: root 575; lease 84; failure 97; artifacts 236; types 65; `process` byte-identical; gate PASS | Verified | [#1649](https://github.com/quant-rule/quant-rule/issues/1649); [#1654](https://github.com/quant-rule/quant-rule/pull/1654); prior REF-2026-12-06-05 |
| REF-2026-12-12-02 | Medium | contracts | The stage contract is 992 lines with eight lines of headroom; 421 lines are an inline test module | `wc -l crates/quantrule-service-api/src/stage.rs` 992; `#[cfg(test)] mod tests` `:571`; 17 `#[test]`; production 570; 3 commits since 2026-11-29 | atomicity, readability | A / B / C | A | Root under 600; same 17 test names; stage service tests; full gate. Verified 2026-12-12: root 572; tests 424; production bytes identical; 17 names identical; gate PASS | Verified | [#1650](https://github.com/quant-rule/quant-rule/issues/1650); [#1655](https://github.com/quant-rule/quant-rule/pull/1655); plan |
| REF-2026-12-12-03 | Medium | evidence | The run chart and analysis routes duplicate artifact parsing helpers; `charts.rs` also mixes chart rendering, ZIP packaging, and time/CSV parsing | `charts.rs` 912; `analysis.rs` 544; byte-identical `days_from_civil` `charts.rs:773` / `analysis.rs:327`, `timeframe_seconds` `:783` / `:343`, `parse_candles` `:800` / `:472`; separate `parse_time`; monthly/yearly/daily returns also exist in `quantrule-research/src/analysis/metrics_helpers.rs:27,69,106`; 4/3 commits since 2026-11-29 | duplication, cohesion | A / B / C | A | Chart and analysis route tests unchanged; byte-identical analysis and chart response bytes; `charts.rs` under 700; no duplicate helper; full gate. Verified 2026-12-12: charts 633; analysis 475; artifact_read 78; chart_series 155; chart_zip 72; one helper copy each; `analysis_routes` 4 passed; gate PASS | Verified | [#1652](https://github.com/quant-rule/quant-rule/issues/1652); [#1657](https://github.com/quant-rule/quant-rule/pull/1657); plan |
| REF-2026-12-12-04 | Medium | tests | The shell default route fixture is 975 lines and changed 27 times in thirteen days; auth, account, health, operations, artifact, stage, and research responses share one dispatcher | `wc -l crates/quantrule-shell/tests/support/default_routes.rs` 975; `handle` `:17`; auth/account `:25`-`:173`; health/version/programme/overview/operations `:174`-`:341`; artifact/stage/research delegation `:342`-`:348`; 27 commits since 2026-11-29 | atomicity, readability | A / B / C | A | No fixture module over 400; the same route behavior and response bytes; shell tests and full gate. Verified 2026-12-12: root 368; catalog 181; runs 247; simulation 241; auth/status and guard unchanged; responses unchanged; gate PASS | Verified | [#1651](https://github.com/quant-rule/quant-rule/issues/1651); [#1656](https://github.com/quant-rule/quant-rule/pull/1656); plan |
| REF-2026-12-12-05 | Medium | web | `SimulationChart.svelte` is 1,186 lines, over the 1,000-line rule, and mixes pointer/keyboard/mark interaction with markup and 255 lines of style | `wc -l apps/web/src/lib/SimulationChart.svelte` 1,186; script `:1`-`:522`; interaction handlers `:204`-`:521`; markup `:523`-`:930`; style `:931`-`:1186`; 8 commits since 2026-11-29 | cohesion, atomicity | A / B / C | A | Bun check/test/build; Playwright simulation and visual suites; no observable interaction, SVG, or style change; component under 800 | Triaged | Follow-up after the campaign |
| REF-2026-12-12-06 | Medium | evidence | The Postgres research ledger is 990 lines with ten lines of headroom; the decision, archive, and erase paths share the trait implementation | `wc -l crates/quantrule-evidence-service/src/research/ledger/postgres.rs` 990; `decide_with_registry` `:287`-`:489`; `archive` `:627`-`:703`; `erase` `:704`-`:805`; 5 commits since 2026-11-29 | cohesion, atomicity | A / B / C | B | File-size gate; ledger tests; transaction order and error strings unchanged; full gate | Triaged | Follow-up queue |
| REF-2026-12-12-07 | Medium | tests | The worker support module is 989 lines with eleven lines of headroom and holds every fake, fixture, and failure object used by the worker tests | `wc -l crates/quantrule-backtest-service/tests/worker/support.rs` 989; `MemoryQueue` `:35`; `NoGetObjects` `:81`; `Fixture` `:193`; `PutFails` `:449`; `ManifestFails` `:476`; `StopAfter` `:580`; failing/fixed clients `:646`-`:972`; 8 commits since 2026-11-29 | atomicity, testability | A / B / C | A | No support module over 600; the same worker tests and fakes; full gate | Triaged | Follow-up queue |
| REF-2026-12-12-08 | Medium | tests | The simulation service integration test is 986 lines with fourteen lines of headroom and mixes endpoints, marks, decisions, checks, counts, and the isolation guard | `wc -l crates/quantrule-simulation-service/tests/simulation.rs` 986; 17 `#[tokio::test]` plus `the_service_isolation_guard_holds`; endpoint walkthrough `:43`; marks `:280`-`:706`; decisions `:477`-`:568`; checks `:409`-`:434`; isolation `:800`; 7 commits since 2026-11-29 | atomicity, readability | A / B / C | A | No module over 450; the same 18 tests; simulation service and full gate | Triaged | Follow-up queue |
| REF-2026-12-12-09 | Medium | deploy | The v3 descriptor validator is 961 production lines and its test module is 985 lines; both are within 40 lines of the cap and hold twelve rule families | `wc -l crates/quantrule-deploy/src/validate/v3.rs` 963 (production 961); `v3/tests.rs` 985; version/name/image `:276`-`:367`; hosts/swarm/auth/databases/services `:368`-`:644`; stateful/nodes/minio/observability `:645`-`:930`; 10 commits since 2026-09-01 | cohesion, atomicity | A / B / C | A | No v3 module over 600; same rule order and error strings; deploy tests and full gate | Triaged | Follow-up queue |
| REF-2026-12-12-10 | Low | runtime | The runtime configuration module is 976 production lines with 24 lines of headroom and mixes secret-file handling, bind validation, and environment parsing | `wc -l crates/quantrule-runtime/src/config.rs` 978 (production 976); secrets `:139`-`:305`; `Config` and parsing `:307`-`:897`; bind/drain/migrate `:897`-`:978`; `config/tests.rs` 679; 16 commits since 2026-09-01 | cohesion | A / B / C | A | File-size gate; the same config tests and error strings; full gate | Triaged | Follow-up queue |
| REF-2026-12-12-11 | Info | Rust | Large-file distribution is a review trigger: 34 files exceed 900 lines, 20 exceed 950, and three exceed 990; most are one cohesive store, contract, validator, or test aggregate | `structure --report`; largest hand-maintained are `stage.rs` 992, `worker.rs` 991, ledger `postgres.rs` 990, `v3/tests.rs` 985, `progression/tests.rs` 980, `config.rs` 978; the actionable mixed files are REF-01 through REF-10 | size, cohesion | A / B | A | Review trigger; no hand-maintained Rust file over 1,000 | Open | Watch list; no action approved |

## Findings in detail

### REF-2026-12-12-01 — The backtest worker mixes the run sequence with lease and artifact mechanics

- Expected invariant: `worker.rs` reads as the run sequence. The claim lease,
  the failure transition, and artifact publication are separate seams a reader
  can open on their own, and a new lease or artifact rule does not require
  editing the run sequence.
- Observed: the file is 991 lines, nine below the hard cap. `process` is
  `:101`-`:612` (511 lines). `LeaseHeartbeat` and `stopped` are `:612`-`:666`;
  `client_failure`, `verify_artifact_identity`, `retry_or_exhaust`, `exhaust`,
  and `fail` are `:667`-`:836`; `remove_run_manifest`, `publish`,
  `merge_model_artifacts`, `publish_artifacts`, and `walk_paths` are
  `:837`-`:952`; `computed_stages` and `failed_stages` are `:953`-`:991`. The
  file changed 12 times since 2026-09-01 and 5 times since 2026-11-29.
- Structural cause: the worker was written as one module and the lease, retry,
  and artifact helpers were appended as the control-plane rules grew. The
  helper groups share only `WorkerServices` and the run id.
- Impact: Medium. The next lease, retry, or artifact rule fails the size gate,
  and three unrelated concerns are reviewed together whenever only one changes.
  This is the same finding recorded as REF-2026-12-06-05 and left `Triaged` as
  the first follow-up of the previous campaign.
- Affected contracts/docs: the control-plane lease contract, the
  no-partial-publish rule, the worker retry test, and
  `docs/architecture/module-map.md:63`.
- Behavior risk: Low if move-only. The lease must still start before the run
  work and abort on drop; the retry, exhaust, and fail transitions must keep
  their order and status codes; the artifact identity guard and publish order
  must not change.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 991 lines; `process` 511 lines.
- Metric target: no worker module over 600 lines; `process` unchanged; the
  worker, retry, and no-partial-publish tests unchanged.

#### Options

A. Split into `backtest/worker/lease.rs` (`LeaseHeartbeat`, `stopped`),
`backtest/worker/failure.rs` (`client_failure`, `retry_or_exhaust`, `exhaust`,
`fail`), and `backtest/worker/artifacts.rs`
(`verify_artifact_identity`, `remove_run_manifest`, `publish`,
`merge_model_artifacts`, `publish_artifacts`, `walk_paths`, `computed_stages`,
`failed_stages`). Keep `process`, the types, and `terminal` in `worker.rs`.
B. Move only the lease and the artifact helpers, leaving failure and retry in
the worker. Smaller diff; the worker stays near 700 lines.
C. Leave the file and re-scan at the next worker change. The nine-line headroom
means the next helper already needs a split.

#### Recommendation

A. The three groups have explicit boundaries and no shared mutable state beyond
the run id and services. B is a valid fallback if the human prefers the smaller
diff.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, `cargo test -p
quantrule-backtest-service`, the retry and no-partial-publish tests, the test
inventory (4,240), the file-size checker, and the full gate. Review the diff
with move detection and stop on any lease or transition change.

#### Links

Prior finding: REF-2026-12-06-05. Issue: [#1649](https://github.com/quant-rule/quant-rule/issues/1649). Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md).

### REF-2026-12-12-02 — The stage contract keeps 421 lines of tests inline

- Expected invariant: a contract module defines the types and their public
  methods; its tests live in a sibling `tests` module, so a new case does not
  consume the production headroom of a file that every service compiles.
- Observed: `crates/quantrule-service-api/src/stage.rs` is 992 lines.
  `#[cfg(test)] mod tests {` starts at `:571`; the test module is 421 lines and
  holds 17 `#[test]` functions covering identity derivation, record
  projections, manifest round trips, and worker payloads. Production code is
  570 lines. The file changed six times since 2026-09-01 and three times since
  2026-11-29; it is eight lines below the hard cap.
- Structural cause: the stage types and their unit tests were written in one
  file and the tests were appended as the manifest rules grew.
- Impact: Medium. The next stage contract test fails the size gate even though
  the production module has ample semantic room.
- Affected contracts/docs: the `quantrule.internal/v1` stage manifest, the
  stage lifecycle, and the stage conformance suite.
- Behavior risk: Low. Test-only move; the 17 test names, assertions, and test
  inventory must stay identical.
- Dependencies: none.
- Effort: Small, one cycle and one PR.
- Metric before: 992 lines; production 570; tests 421.
- Metric target: `stage.rs` under 600; `stage/tests.rs` holds the same 17 tests;
  no test renamed.

#### Options

A. Move the inline `mod tests` body to `crates/quantrule-service-api/src/stage/tests.rs`
and replace it with `#[cfg(test)] mod tests;`. This is move-only.
B. Keep the tests and split the manifest portion into `stage/manifest.rs`,
leaving the contract types and tests in the root.
C. Leave the file and accept that the next test must start with a split.

#### Recommendation

A. It is the smallest move, preserves the unit-test target, and removes the cap
pressure without touching the contract. B is a valid fallback if the human
prefers to separate the manifest type instead.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, `cargo test -p
quantrule-service-api`, the same 17 test names, the test inventory (4,240), the
file-size checker, and the full gate.

#### Links

Issue: [#1650](https://github.com/quant-rule/quant-rule/issues/1650). Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md).

### REF-2026-12-12-03 — The chart and analysis routes copy the same artifact parsers

- Expected invariant: the run read models share one artifact parsing and time
  helper set. A change to the readings CSV columns or the timeframe ladder
  edits one module, and the chart route owns rendering, not CSV and calendar
  parsing.
- Observed: `crates/quantrule-evidence-service/src/routes/runs/charts.rs` is
  912 lines; `analysis.rs` is 544. The following functions are byte-identical
  in both files after whitespace normalization: `days_from_civil`
  (`charts.rs:773`, `analysis.rs:327`), `timeframe_seconds` (`:783`, `:343`),
  and `parse_candles` (`:800`, `:472`). `parse_time` also has two
  implementations: `charts.rs:759` is a lenient fixed-width parser, while
  `analysis.rs:293` calls `parse_utc` and falls back to zero. The chart route
  additionally reimplements `monthly_returns`, `yearly_returns`, and
  `daily_returns` (`charts.rs:636`, `:655`, `:674`) beside the research
  metrics helpers (`quantrule-research/src/analysis/metrics_helpers.rs:27`,
  `:69`, `:106`); the first-period handling already differs. `charts.rs` also
  holds the ZIP writer and CRC-32 (`:846`, `:902`).
- Structural cause: the chart export and the derived analysis read model were
  added as sibling route modules. Each kept its own parsing helpers so it could
  be read in isolation, and the chart route grew a return table and a ZIP
  writer as the export surface expanded.
- Impact: Medium. A timeframe or readings-column change must edit two modules,
  the two `parse_time` behaviors already differ, and the chart route's 912
  lines mix rendering with packaging and CSV parsing.
- Affected contracts/docs: the run artifact contract, the readings CSV columns,
  the timeframe ladder, and the chart manifest.
- Behavior risk: Low if only the byte-identical helpers move. The chart's
  lenient `parse_time`, the monthly/yearly first-period behavior, the ZIP entry
  order, and every chart byte must be preserved.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: charts 912; analysis 544; three duplicated helpers.
- Metric target: charts under 700; analysis under 500; one shared helper module
  under 200; no duplicated `days_from_civil`, `timeframe_seconds`, or
  `parse_candles`; every chart and analysis byte unchanged.

#### Options

A. Extract the identical parsers and the calendar/time helpers into
`routes/runs/artifact_read.rs`, and move the ZIP writer and CRC-32 into
`routes/runs/chart_zip.rs`. Keep the return tables where they are unless a
fixture proves the first-period behavior identical.
B. Move only `parse_candles` and `timeframe_seconds`; leave the rest. Smaller
diff; `charts.rs` stays near 850 lines.
C. Leave the duplication and record the two `parse_time` behaviors in the
module docs. This does not remove the drift risk.

#### Recommendation

A. It removes the duplicated parsers, gives the ZIP packaging its own seam, and
keeps the chart and analysis response bytes stable. The return tables are not
merged in this cycle because their first-period behavior differs.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, `cargo test -p
quantrule-evidence-service --test analysis_routes`, the chart and analysis
route tests, byte-identical responses for one fixture run, the file-size
checker, and the full gate. Review with move detection and stop on any
calculation change.

#### Links

Issue: [#1652](https://github.com/quant-rule/quant-rule/issues/1652). Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md).

### REF-2026-12-12-04 — The shell default route fixture is the hottest file

- Expected invariant: the shell test fixtures answer one command family per
  module. A new auth, account, operation, artifact, stage, or research route
  edits its family, and a review reads only that family.
- Observed: `crates/quantrule-shell/tests/support/default_routes.rs` is 975
  lines. `handle` starts at `:17`. Auth and account responses are `:25`-`:173`;
  health, version, programme, overview, and operations are `:174`-`:341`;
  artifact, stage, and research delegation and the remaining fallbacks are
  `:342`-`:348` and below. The file changed 28 times since 2026-09-01 and 27
  times since 2026-11-29, more than any other hand-written file in the
  repository. It is 25 lines below the hard cap.
- Structural cause: the default fixture grew as the command surface grew. The
  parity, research, stage, simulation, artifact, and wire families were
  extracted, but auth, account, operations, and the remaining lifecycle routes
  stayed in the fallback module.
- Impact: Medium. The next route addition fails the size gate, and the busiest
  test fixture is also the widest review scope.
- Affected contracts/docs: the shell test support layout and the client parity
  fixture; no product contract.
- Behavior risk: Low. Test-only. The same route paths, methods, status codes,
  and bodies must remain.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 975 lines; 27 commits since 2026-11-29.
- Metric target: no fixture module over 400; the same responses; the same test
  inventory.

#### Options

A. Keep `default_routes.rs` as the dispatcher and add
`support/routes/{auth,account,operations,lifecycle}.rs`; move each branch with
its JSON body.
B. Move only the auth and account branches (roughly 150 lines), leaving the
operations and fallback routes in the root. Smaller diff; the root stays near
800 lines.
C. Leave the file and accept that the next route must start with a split.

#### Recommendation

A. It matches the family boundaries that already exist and removes the cap
pressure for the whole fallback. B is a valid fallback if the human prefers the
smaller diff.

#### Verification

`cargo test -p quantrule-shell`, the client parity and command tests, the same
route responses, the test inventory (4,240), the file-size checker, and the full
gate.

#### Links

Issue: [#1651](https://github.com/quant-rule/quant-rule/issues/1651). Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md).

### REF-2026-12-12-05 — The simulation chart screen is over the size rule

- Expected invariant: a screen component stays under 1,000 lines and delegates
  interaction state, chart framing, and style to named modules. A pointer,
  mark, or rendering change edits one seam.
- Observed: `apps/web/src/lib/SimulationChart.svelte` is 1,186 lines. The script
  is `:1`-`:522`, including pointer, keyboard, selection, mark capture, undo,
  download, and window handlers at `:204`-`:521`; the markup is `:523`-`:930`;
  the style block is `:931`-`:1186` (255 lines). The component imports the chart
  scene, marks, scale, paths, and export helpers, so the remaining size is the
  interaction controller, the markup, and the style. It changed 12 times since
  2026-09-01 and 8 times since 2026-11-29.
- Structural cause: the chart helpers were extracted into `lib/chart/`, but the
  interaction state and the markup stayed in the screen component as the
  mark, window, export, and keyboard features arrived.
- Impact: Medium. The component is over the 1,000-line rule, it is the largest
  hand-written browser file, and an interaction change and a style change share
  one diff.
- Affected contracts/docs: the browser client layout and the design contract;
  no Rust or model contract.
- Behavior risk: Low if move-only. Pointer and keyboard behavior, mark
  submission, SVG export bytes, CSS selectors, and the Playwright snapshots must
  not change. A Svelte style move must keep the scoped selector semantics.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 1,186 lines.
- Metric target: component under 800; an interaction controller module under
  250; the same markup and CSS behavior; every browser test and snapshot
  unchanged.

#### Options

A. Extract the interaction state and handlers to
`apps/web/src/lib/chart/interaction.ts` and the chart frame markup to
`SimulationChartFrame.svelte`; keep the component's style block until a second
screen shares it.
B. Extract only the interaction controller. Smaller diff; the component stays
near 900 lines and the next feature repeats the pressure.
C. Leave the component and note that the Rust file-size gate does not cover
Svelte. The rule still applies to the hand-written client.

#### Recommendation

A. It separates interaction from rendering, keeps the Svelte style scoping in
the component, and removes the file from the over-1,000 list. B is a valid
fallback if the human prefers the smaller diff.

#### Verification

`bun run check`, `bun test`, `bun run build`, the Playwright simulation chart
and simulation screens suites, the visual snapshots, and the full gate. No
Rust, model, or strategy behavior changes; no Quant Validator record is
required.

#### Links

Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md);
this finding is the first follow-up after the Rust campaign.

### REF-2026-12-12-06 — The research ledger is ten lines from the cap

- Expected invariant: the Postgres improvement store stays under the size gate;
  the decision, archive, and erase transactions are separate helpers a reviewer
  can open on their own.
- Observed: `crates/quantrule-evidence-service/src/research/ledger/postgres.rs`
  is 990 lines. `decide_with_registry` is `:287`-`:489` (202 lines), `archive`
  is `:627`-`:703`, and `erase` is `:704`-`:805`. The file holds one
  `ImprovementStore` trait implementation and its private helpers. It changed
  10 times since 2026-09-01 and 5 times since 2026-11-29.
- Structural cause: each lifecycle method was appended to the single trait
  implementation as the research ledger grew.
- Impact: Medium. The next method or validation line fails the size gate, and
  the decision, archive, and erase transactions are reviewed together.
- Affected contracts/docs: the improvement-run record contract and the research
  ledger schema.
- Behavior risk: Low if move-only. The SQL text, transaction boundaries,
  row-lock order, and error mapping must not change.
- Dependencies: none.
- Effort: Medium.
- Metric before: 990 lines.
- Metric target: no ledger module over 700; the trait implementation remains
  one `impl`; the helper transactions move unchanged.

#### Options

A. Extract the decision, archive, and erase bodies into
`research/ledger/postgres/{decide,archive,erase}.rs` as helper functions that
the trait methods call. This keeps one trait implementation and moves the
transaction bodies.
B. Extract only the archive and erase helpers. Smaller diff; the decision path
stays in the root and the file drops to roughly 800 lines.
C. Defer and accept that the next ledger method must start with a split. The
production module is cohesive; the cost is the cap.

#### Recommendation

B. The archive and erase transactions are the most self-contained and remove
about 180 lines; the decision path is the most coupled to the registry and is
better left in the root for this cycle. A is the fuller split if the human
prefers it.

#### Verification

`cargo test -p quantrule-evidence-service`, the research ledger and decision
tests, the same transaction order and error strings, the file-size checker, and
the full gate. Review with move detection and stop on any SQL or lock-order
change.

#### Links

Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md);
follow-up.

### REF-2026-12-12-07 — The worker test support holds every fake in one module

- Expected invariant: the worker tests share fakes and fixtures by role, so a
  new failing store edits one support module and every worker test imports a
  stable root.
- Observed: `crates/quantrule-backtest-service/tests/worker/support.rs` is 989
  lines. It holds `MemoryQueue` `:35`, `NoGetObjects` `:81`, `Fixture` `:193`,
  `TempDir` `:215`, `PutFails` `:449`, `ManifestFails` `:476`, `StopAfter`
  `:580`, `FailingData` `:646`, `FailingModel`/`FixedModel` `:759`/`:765`,
  `EvidenceDown` `:795`, `BoundaryEvidence` `:885`, and `services_with` `:973`.
  It changed 17 times since 2026-09-01 and 8 times since 2026-11-29; it is 11
  lines below the cap.
- Structural cause: each new worker-test failure mode added a fake to the one
  shared support module.
- Impact: Medium. The next fake fails the size gate, and the support module is
  imported by every worker test.
- Affected contracts/docs: the worker test support layout; no product contract.
- Behavior risk: Low. Test-only. The same fixtures, fakes, and test names must
  remain.
- Dependencies: none.
- Effort: Medium.
- Metric before: 989 lines; 17 commits since 2026-09-01.
- Metric target: no support module over 600; the same worker tests and fakes.

#### Options

A. Keep `worker/support.rs` as the re-export root and add
`worker/support/{queue,objects,fixtures,clients}.rs`.
B. Move only the object-store fakes and the failing clients. Smaller diff; the
root stays near 700 lines.
C. Defer and accept that the next fake must start with a split.

#### Recommendation

A. The fakes already cluster by role, and the root can re-export them so the
worker test modules keep one import.

#### Verification

`cargo test -p quantrule-backtest-service`, the worker, retry, and
no-partial-publish tests, the test inventory (4,240), the file-size checker, and
the full gate.

#### Links

Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md);
follow-up.

### REF-2026-12-12-08 — The simulation integration test mixes six families

- Expected invariant: the simulation contract tests are grouped by endpoint
  family, mark lifecycle, decision, check, counts, and isolation, so a failing
  endpoint test points at one module.
- Observed: `crates/quantrule-simulation-service/tests/simulation.rs` is 986
  lines. It holds 17 `#[tokio::test]` functions and the synchronous
  `the_service_isolation_guard_holds` `:800`. The endpoint walkthrough is `:43`;
  marks and decisions are `:280`-`:706`; the check cases are `:409`-`:434`;
  counts and premises are `:770`; archive and erase are `:901`. It changed 11
  times since 2026-09-01 and 7 times since 2026-11-29; it is 14 lines below the
  cap.
- Structural cause: one integration target covers the whole simulation
  contract, so every new case shares the file even when it has no setup in
  common with the others.
- Impact: Medium. The next simulation case fails the size gate, and the six
  families are distinguishable only by line ranges.
- Affected contracts/docs: the simulation service contract and the research
  plane guard.
- Behavior risk: Low. Test-only. The same 18 tests and assertions must remain.
- Dependencies: none.
- Effort: Medium.
- Metric before: 986 lines; 18 tests.
- Metric target: no module over 450; the same 18 tests.

#### Options

A. Keep `tests/simulation.rs` as the target root and add
`tests/simulation/{endpoints,marks,decisions,check,counts,isolation}.rs`; move
each test with its family.
B. Move only the marks and decisions families. Smaller diff; the root stays near
600 lines.
C. Defer and accept that the next simulation test must start with a split.

#### Recommendation

A. It gives the six families their own modules and removes the cap pressure for
the whole simulation contract.

#### Verification

`cargo test -p quantrule-simulation-service --test simulation`, the same 18 test
names, the test inventory (4,240), the file-size checker, and the full gate.

#### Links

Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md);
follow-up.

### REF-2026-12-12-09 — The v3 validator and its tests are both at the cap

- Expected invariant: the v3 validator rules are grouped by descriptor section,
  and the test module mirrors those sections, so a rule change edits one pair
  of files.
- Observed: `crates/quantrule-deploy/src/validate/v3.rs` is 963 lines, 961 of
  them production. `v3/tests.rs` is 985 lines. The production module holds
  version, name, and image rules `:276`-`:367`; host, swarm, auth, database, and
  service rules `:368`-`:644`; and stateful, node, MinIO, and observability
  rules `:645`-`:930`. Twelve rule families share one module; the test file is
  15 lines below the cap and the production file is 39 lines below it. The
  module changed 10 times since 2026-09-01 and not since 2026-11-29.
- Structural cause: one validator accumulated every cross-field rule as the v3
  descriptor grew, and its tests grew beside it.
- Impact: Medium. The next rule or test fails the size gate, and a host-rule
  change and a stateful-rule change share one review scope.
- Affected contracts/docs: the `quantrule.deploy/v3` descriptor contract and the
  deployment validator.
- Behavior risk: Low if move-only. Rule order, the first-error behavior, and
  every error string must not change.
- Dependencies: none.
- Effort: Medium.
- Metric before: v3.rs 961 production; v3/tests.rs 985.
- Metric target: no v3 module over 600; the same rule order and error strings;
  the same tests.

#### Options

A. Split `validate/v3/{images,hosts,swarm,stateful,services}.rs` and the
matching test modules, keeping `v3.rs` as the rule-order root.
B. Split only the test module by rule family. Smaller diff; the production file
stays at 961 and repeats the pressure on the next rule.
C. Defer and accept that the next rule must start with a split.

#### Recommendation

A. The rule groups already exist in the function order, and the test module can
mirror the same sections. B is a valid fallback if the human prefers the
smaller diff.

#### Verification

`cargo test -p quantrule-deploy`, the v3 validator tests, the same rule order
and error strings, the test inventory (4,240), the file-size checker, and the
full gate.

#### Links

Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md);
follow-up.

### REF-2026-12-12-10 — The runtime config mixes secrets, binds, and parsing

- Expected invariant: secret-file handling, bind and private-address
  validation, and the configuration parser are separate modules, so a new
  environment variable does not sit beside the secret reader.
- Observed: `crates/quantrule-runtime/src/config.rs` is 978 lines, 976 of them
  production. Secret errors, readers, and token validation are
  `:139`-`:305`; the `Config` type and the environment parsers are
  `:307`-`:897`; bind, drain-timeout, and migrate-only helpers are
  `:897`-`:978`. The tests are in `config/tests.rs` (679 lines), and the module
  already has `config/tls.rs` and `config/variables.rs` children. It changed 16
  times since 2026-09-01 and 2 times since 2026-11-29; it is 24 lines below the
  cap.
- Structural cause: the environment configuration grew from one struct into
  secret handling, bind validation, and service limits without a module split.
- Impact: Low. The file is cohesive as "service configuration" but it is at the
  cap, and a secret change and a bind change share one module.
- Affected contracts/docs: the service configuration contract and the
  environment variable table.
- Behavior risk: Low if move-only. Environment key names, defaults, validation
  order, and error strings must not change.
- Dependencies: none.
- Effort: Medium.
- Metric before: 976 production lines.
- Metric target: `config.rs` under 700; `config/secrets.rs` and
  `config/binds.rs` under 250 each; no behavior change.

#### Options

A. Extract `config/secrets.rs` (secret errors, readers, token validation) and
`config/binds.rs` (bind, private-address, drain, migrate-only helpers).
B. Extract only the secret handling. Smaller diff; the file drops to roughly
800 lines and the next bind change still shares the root.
C. Defer and accept the cap pressure. The module is cohesive and the churn is
low.

#### Recommendation

A. The secret handling and the bind validation are independent of the parser,
and the module already uses the child-module style. C is a valid human choice
if the file is left for a later cycle.

#### Verification

`cargo test -p quantrule-runtime`, the configuration tests, the same environment
keys and error strings, the file-size checker, and the full gate.

#### Links

Plan: [approved four-cycle plan](../../execution-plans/2026-12-12/refactor-2026-12-12.md);
follow-up.

### REF-2026-12-12-11 — Large-file distribution is a review trigger

- Expected invariant: the 1,000-line cap is a prompt to look, not a packing
  target. Cohesive modules are not split for the count.
- Observed: 34 tracked Rust files exceed 900 lines, 20 exceed 950, and three
  exceed 990: `stage.rs` 992, `worker.rs` 991, and ledger `postgres.rs` 990.
  The generated `crates/quantrule-shell/src/command/generated.rs` is 7,115
  lines and is exempt and contract-checked. The largest production files after
  the findings above are `runtime/config.rs` 978, `deploy/check/remote.rs` 968,
  `validate/v3.rs` 963, `simulation-service/src/research.rs` 963,
  `api/improvement.rs` 962, and `model/progression/leg.rs` 958 (102 production
  lines plus 855 test lines). The test tier is denser: ten test modules exceed
  900 lines. The browser client has three files over 1,000:
  `SimulationChart.svelte` 1,186, `simulation-screens.e2e.ts` 1,106, and
  `clientParity.test.ts` 1,045.
- Structural cause: the repository grew from 975 to 1,042 Rust files and from
  3,986 to 4,240 tests since the 2026-12-06 assessment. The browser client grew
  with the simulation, configs, and packs screens.
- Impact: Info. REF-01 through REF-10 are the actionable mixed, duplicated, or
  imminent-cap modules. The rest are cohesive stores, contracts, validators, or
  test aggregates and are watch-list items.
- Recommendation: no action beyond REF-01 through REF-10. Treat 600 as a review
  trigger and 950 as a scheduling trigger; do not split a cohesive file for the
  count. Re-scan after the campaign and reconsider the 980-985 line test modules
  (`progression/tests.rs` 980, `v3/tests.rs` 985, `worker/support.rs` 989,
  `simulation.rs` 986) if they gain another case.

## Examined and not findings

| Area | Observation |
|---|---|
| Crate dependency graph | 19 workspace crates, one-way and acyclic. `check --checker structure` passes the purity, naming, layout, and data-allowlist rules; the gateway's `service_boundary.rs` remains the guard. |
| Engine purity | The purity scan passes. No engine module reads the clock, the filesystem, the network, or an unseeded random source. |
| Test discipline | 4,240 tests listed; 4,187 passed; 53 composed Postgres tests are explicitly ignored; 0 failed. No test was removed or weakened by this assessment. The golden fixture aggregate is `bcd2f3a7...` over 293 files. |
| Panic hygiene | The structural report's 2,252 `unwrap`/`expect` lines include inline test modules. The production count is 62, almost all mutex/object-store lock guards with a message or rustdoc examples; no new production panic path was found in the reviewed modules. `#![forbid(unsafe_code)]` holds. |
| `#[allow]` attributes | 38, mostly `clippy::too_many_arguments` on the extended-event shared helpers and `unused_imports` in test support re-exports; no new blanket allow was added. |
| Banned module names | None under `crates/`; the `tests/common` directories are shared fixtures, not catch-all product modules. |
| Dependencies | No new dependency is proposed; `Cargo.toml` and `Cargo.lock` are unchanged. |
| Shell structure | `command/generated.rs` is 7,115 lines of generated, contract-checked data. The hand-written shell files are `command/types.rs` 803, `command/parse/mod.rs` 680, and smaller modules; no mixed-responsibility module at the shell scale. |
| Gateway structure | The 2026-11-29 split held: `server/mod.rs` 239, `server/http.rs` 294, `server/routes.rs` 156, `server/probe.rs` 163, and one proxy module per upstream. The largest gateway file is `adapters/postgres/auth.rs` 804 and `notify.rs` 796, both cohesive adapters below the cap. |
| Browser client | 235 files, 50,303 lines. `SimulationChart.svelte` is REF-05; the other large files are `ConfigsPanel.svelte` 906, `PacksPanel.svelte` 854, `RunsPanel.svelte` 750, `simulation.ts` 741, and `RunDetail.svelte` 721. The 1,045-line `clientParity.test.ts` and 1,106-line `simulation-screens.e2e.ts` are test tables, recorded in REF-11. |
| Documentation checkers | `doc-length`, `links`, `terms`, `workflows`, `command-surface`, and `registry` all pass in the gate. The module map and data-active-active references match the current files except where a planned split will require an update. |
| Historical records | 642 AI logs, 266 plans, 26 audits, and 10 refactor assessments remain governed evidence; no new finding. |
| Prior deferred decisions | The 2026-12-06 `Deferred` catalog decision stands (REF-2026-12-06-06, `catalog.rs` 928, production 575). The 2026-12-06 watch list stands; this assessment does not reopen either. |

## Prior findings

The 2026-12-06 campaign is closed and verified. REF-2026-12-06-01 through -04
are `Verified`; their splits are in place. REF-2026-12-06-05 (backtest worker)
was left `Triaged` as the first follow-up and is carried forward here as
REF-2026-12-12-01; the worker grew from 967 to 991 lines and from 33 to 9 lines
of headroom. REF-2026-12-06-06 (catalog) remains `Deferred` and unchanged.
REF-2026-12-06-07 (large-file watch) is folded into REF-2026-12-12-11.

## Limitations

- One agent performed the Structure Auditor pass and, if the human asks, will
  perform the Planner pass. The passes are sequential, not independent.
- Commit counts are a churn proxy, not developer-time measurements.
- The full gate was observed once on this workstation at the baseline; Cargo
  cache state was not controlled, and no duration is claimed.
- No benchmark was run; this assessment makes no performance claim.
- The assessment examined module size, route and worker ownership, test-family
  boundaries, dependency declarations, test inventory, the documented
  structure, and the largest browser components. It did not read every module;
  SQL migrations, the deploy runtime internals, the simulation internals, and
  every Svelte component were not assessed beyond their file and test
  inventory.
- The 1,000-line rule is a gate for Rust and a review rule for the browser; the
  file-size checker is Rust-only, so REF-05 is a rule violation without a gate
  failure.
- The composed Postgres tier was not run. The 53 `#[ignore]` tests remain the
  release-tier check; the fast gate counts them as ignored.

## Campaign recommendation

A four-cycle campaign, one seam per cycle and one PR per seam:

| Cycle | Finding | Seam | Named metric |
|---|---|---|---|
| 1 | REF-2026-12-12-01 | Backtest worker: lease, failure, and artifact modules | 991 lines to no worker module over 600; `process` unchanged |
| 2 | REF-2026-12-12-02 | Stage contract tests: inline tests to `stage/tests.rs` | 992 lines to a root under 600; 17 tests unchanged |
| 3 | REF-2026-12-12-04 | Shell default route fixture: auth, account, operations, lifecycle modules | 975 lines to no fixture module over 400; responses unchanged |
| 4 | REF-2026-12-12-03 | Evidence chart/analysis support: shared parsers and chart ZIP | charts 912 to under 700; analysis 544 to under 500; no duplicate helper |

Campaign cap: 4. REF-2026-12-12-05 (simulation chart) is the first follow-up
because it uses the Bun and Playwright gate, a different verification stack from
the Rust cycles. REF-2026-12-12-06 through -10 are the next follow-up queue.
REF-2026-12-12-11 is a watch-list item.

The equivalence contract for every cycle: no test removed, skipped, weakened,
or renamed without a recorded mapping; the test inventory stays 4,240; the
golden fixture aggregate stays `bcd2f3a7...`; the `help` hash stays
`351b4b82...`; no route, command, status code, header, body, error string,
schema, or fixture changes; no dependency or `Cargo.toml`/`Cargo.lock` change;
the full gate passes before and after.

## Implementation (2026-12-12)

Four cycle PRs are open; none is merged. The Implementer pass recorded the named
metrics and the full gate after each cycle. The findings stay `Planned` until the
Refactor Verifier checks the merged tree.

| Cycle | Finding | PR | Before | After | Gate |
|---|---|---|---|---|---|
| 1 | REF-2026-12-12-01 | [#1654](https://github.com/quant-rule/quant-rule/pull/1654) | worker 991; `process` 511 | root 575; lease 84; failure 97; artifacts 236; types 65; `process` byte-identical | PASS |
| 2 | REF-2026-12-12-02 | [#1655](https://github.com/quant-rule/quant-rule/pull/1655) | `stage.rs` 992; production 570 | root 572; `stage/tests.rs` 424; 17 tests; production bytes identical | PASS |
| 3 | REF-2026-12-12-04 | [#1656](https://github.com/quant-rule/quant-rule/pull/1656) | `default_routes.rs` 975 | root 368; catalog 181; runs 247; simulation 241 | PASS |
| 4 | REF-2026-12-12-03 | [#1657](https://github.com/quant-rule/quant-rule/pull/1657) | charts 912; analysis 544 | charts 633; analysis 475; artifact_read 78; chart_series 155; chart_zip 72 | PASS |

Deviations inside the approved seams:

- Cycle 1 moved the public worker types to `worker/types.rs` so the root met the
  600-line target; the root re-exports them, so the public path is unchanged, and
  `process` is byte-identical.
- Cycle 3 kept the auth and status branches in the root and moved only the
  catalog, run, and simulation match families; the root is 368 lines.
- Cycle 4 also moved the chart's return-series helpers to `chart_series.rs`; the
  chart's first-period behavior and response bytes are unchanged.

Each cycle passed the full gate at its branch head: 4,187 passed, 53 ignored, 39
checkers, and 330 Bun tests. The test inventory stayed 4,240, `help` stayed
`351b4b82...`, and the fixture aggregate stayed `bcd2f3a7...`. The independent
Refactor Verifier pass is pending merge.

## Approval (2026-12-12)

The human approved the plan and the four decisions on 2026-12-12:

1. D1: the four-cycle campaign above.
2. D2: the plan filename
   `docs/execution-plans/2026-12-12/refactor-2026-12-12.md` and the worktree
   slug `refactor-2026-12-12`.
3. D3: one `Behaviour Claim` issue per cycle: #1649, #1650, #1651, and #1652.
4. D4: REF-2026-12-12-05 is the first follow-up; REF-2026-12-12-06 through -10
   are the follow-up queue; REF-2026-12-12-11 is a watch-list item.

The plan is `Approved`; implementation proceeds in cycle order.

## Verification (2026-12-12)

- Verifier: Refactor Verifier pass, OpenCode, DeepSeek V4.1 Flash 1017 via
  `opencode-go`. Disclosure: this is the same model family that performed the
  Structure Auditor, Planner, and Implementer passes. The pass ran in a
  separate worktree, `/home/zantgo/Proyectos/quant-rule--verify-2026-12-12`, on
  branch `docs/2026-12-12-refactor-verification` from merged `main`. It is not
  a human review and not a different-model review. It did not modify
  implementation code, tests, fixtures, `Cargo.toml`, `Cargo.lock`, or
  `CHANGELOG.md`; the only writes are the three campaign records.
- Baseline: `d3ba09818f5cdd54e79f07a734cd7d59d586e90f`. Merged main:
  `ab9b8380d67b2acfe40a588dc73aa982e0874981` (records #1653). Cycle merges:
  `edefc9f3` (#1654), `761c09b6` (#1655), `8ba5bd61` (#1656), `09f9a284`
  (#1657).

### Commands and observed results

| Command | Observed |
|---|---|
| `git rev-parse HEAD` | `ab9b8380d67b2acfe40a588dc73aa982e0874981` |
| `tools/gate.sh` with this worktree's `target/gate` | PASS, exit 0: fmt, clippy `-D warnings`, 4,187 passed, 53 ignored, 0 failed, rustdoc, 39 checkers, 330 Bun tests across 52 files |
| `cargo test --workspace -- --list \| grep -c ': test$'` | 4,240 |
| `cargo test --workspace -- --list --ignored \| grep -c ': test$'` | 53 |
| `target/gate/debug/quantrule help \| wc -l` | 154 |
| `target/gate/debug/quantrule help \| sha256sum` | `351b4b82c0cada85de53b7b1de32e10f8eca83bdd1be89a4cdfed030834198b3` |
| `find crates -path '*/tests/fixtures/*' -type f \| wc -l` | 293 |
| fixture aggregate (`sha256sum` over the sorted files) | `bcd2f3a7be3137f41551f511233369890a34b9ec8e57412ad639bda977b98e01` |
| `git diff d3ba0981..ab9b8380 -- Cargo.toml Cargo.lock` | empty |
| `target/gate/debug/qr-governance check --all` | `governance check ok`; 39 registered checkers |
| `git diff --stat d3ba0981..ab9b8380` | 22 files: 18 Rust files (12 added, 6 modified), 3 campaign records, 1 `CHANGELOG.md` line |

### Named metrics

| Finding | Metric | Before | After (merged main) |
|---|---|---|---|
| REF-2026-12-12-01 | Worker root / largest child | 991 / 991 | 575 / 236 (lease 84, failure 97, artifacts 236, types 65) |
| REF-2026-12-12-02 | Stage root / test module | 992 / inline 421 | 572 / `stage/tests.rs` 424 |
| REF-2026-12-12-03 | Charts / analysis / parser copies | 912 / 544 / 3 duplicated | 633 / 475 / one copy each; `artifact_read.rs` 78, `chart_series.rs` 155, `chart_zip.rs` 72 |
| REF-2026-12-12-04 | Default route fixture | 975 | root 368 (catalog 181, runs 247, simulation 241) |

### Test inventory and name mapping

The workspace lists 4,240 tests before and after; the full gate observed 4,187
passed, 53 ignored, 0 failed. Cycle 2 moved the inline `mod tests` body to
`stage/tests.rs`: the sorted list of the 17 `#[test]` function names is
identical, the seven test helpers moved with it, and the fully qualified path
`stage::tests::<name>` is unchanged, so the name mapping is the identity. The
Rust diff adds and removes 17 `#[test]` attributes, all in that move; no other
test was removed or renamed.

### Equivalence evidence

- Cycle 1: `git show d3ba0981:.../backtest/worker.rs | sed -n '101,605p'` and
  the merged root's `process` body (lines 53-557, ending before
  `pub(super) fn terminal`) compare empty; the function is 505 lines. The lease,
  failure, and artifact bodies differ only by `pub(super)`, rustfmt signature
  wrapping, module headers and imports, and the moved `remove_run_manifest` doc
  comment. `terminal` remains in the root after `process`; `publish_artifacts`
  stays `pub` and `walk_paths` stays private.
- Cycle 2: `git show d3ba0981:.../stage.rs | head -570` and the merged root's
  first 570 lines compare empty; the root ends with `#[cfg(test)] mod tests;`.
  The moved test bodies are equivalent modulo dedent and one rustfmt line join.
- Cycle 3: the merged root keeps the auth/status, account, health, version,
  programme, overview, and operations branches and the profile guard in the same
  order; the baseline and merged blocks compare empty apart from a leading blank
  line. The catalog, run, and simulation match arms are token-identical to the
  baseline after normalizing `Some(...)` and whitespace, except the
  `GET /runs/:id/charts.zip` arm: the baseline block returning
  `Response::bytes(200, "application/zip", super::chart_archive::charts_zip())`
  became an expression returning the same status, content type, and bytes via
  `crate::support::chart_archive::charts_zip()`. The shell and client-parity
  tests passed inside the gate.
- Cycle 4: `days_from_civil`, `timeframe_seconds`, and `parse_candles` have one
  copy each in `artifact_read.rs` within the evidence routes. The chart's
  `parse_time` is byte-identical; `monthly_returns`, `yearly_returns`,
  `daily_returns`, `periods_per_year`, and `regime_returns` moved verbatim
  modulo `pub(super)`; `chart_zip::zip` and `crc32` moved verbatim. The analysis
  route keeps its own stricter `parse_time`, as the assessment required.
  `analysis_routes` ran 4 passed inside the gate.
- Full diff: no fixture, schema, migration, secret, generated-file, dependency,
  `Cargo.toml`, or `Cargo.lock` change; no `#[allow]` added; no `unsafe`; no new
  production `unwrap`/`expect`. The repository-wide `unwrap`/`expect` count
  under `crates/*/src` is 3,570 before and after; the 29 added and 29 removed
  lines are the moved stage tests and one moved shell fixture line.

### Limitations

- The 53 `#[ignore]` composed Postgres tests were not run, and no live HTTP
  stack was exercised. Route and worker behavior is covered by the in-process
  suites in the fast gate, not by a composed deployment.
- The verifier is the same model family as the assessor, planner, and
  implementer. The passes were sequential and in separate worktrees; no
  independent human or different-model judgment is claimed.
- The full gate was observed once on this workstation in this worktree. No
  duration or performance claim is made; Bun printed a chunk-size advisory, not
  a failure.
- This verification covers REF-2026-12-12-01 through -04 only. The follow-up
  findings 05-10 and the watch-list item 11 were not re-assessed.

### Conclusion

All four campaign findings are `Verified`: the named size and duplication
metrics are met, `process` and the stage production bytes are unchanged, the
moved shell responses are preserved, the shared parsers have one copy each, and
the test inventory, fixture aggregate, `help` output, and dependency state match
the baseline. The fast-tier gate is green. Residual risk is limited to the
unrun composed Postgres tier, the absence of a live HTTP stack, and the
same-model-family review; REF-2026-12-12-05 through -10 remain `Triaged` for the
follow-up queue.

## Closure (2026-12-12)

The four cycle PRs merged as `edefc9f3` (#1654), `761c09b6` (#1655),
`8ba5bd61` (#1656), and `09f9a284` (#1657); the records PR merged as
`ab9b8380` (#1653). The independent verification is PR #1658. The cycle and
campaign worktrees and branches were removed after `qr-governance worktree
check` reported clean; generated `target/`, `apps/web/node_modules`,
`apps/web/dist`, and nested cargo target directories were cleared first. Issues
#1649-#1652 are moved to `Done` with `Closed date` 2026-12-12 after this record
merges. This verification worktree and branch are removed after #1658 merges.
