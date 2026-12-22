# Whole-Project Refactor Assessment

- Date: 2026-12-22 (UTC)
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Role: Structure Auditor (single sequential pass; not independent verification)
- Scope: whole repository at commit `3fcb215c198b69c70a86ae31135062e3bdb5a8e6`
- Status: baseline assessment (read-only); finding statuses are recorded in the findings table
- Method: fresh scan of the fixed baseline; old refactor assessments were not consulted

## Baseline

| Item | Observed |
|---|---|
| Commit | `3fcb215c198b69c70a86ae31135062e3bdb5a8e6` (`main`) |
| Branch / worktree | `refactor/whole-project-refactor-assessment` in `quant-rule--whole-project-refactor-assessment` |
| Toolchain | `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`, `bun 1.4.2` |
| Test inventory | 4,938 tests from `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list` (count of `: test` lines); full gate: 4,879 passed, 59 ignored, 0 failed across 229 test-result groups; browser: 351 passed, 0 failed across 57 files |
| Golden fixtures | 314 fixture/golden files; aggregate manifest SHA-256 `99b9c2cc2359d448a8f49ca1b90bcd0da17c9cb74d06baa7d92e9bd408bca144` (sorted `sha256sum` of the fixture file list, sorted by path); per-area digests below |
| Representative output | `target/gate/debug/quantrule help`: exit 0; stdout 157 lines / 15,739 bytes, SHA-256 `7c5d19e8f71bebf79d8735d67546df6848ef8ed7df56574a5580420a99fb797c`; stderr empty, SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| Gates | `tools/gate.sh` full gate: exit 0 (`gate passed: full`): `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `qr-governance check --all` (43 registered checkers), and browser `bun install --frozen-lockfile`, `bun run check`, `bun test`, `bun run build` |
| Scorecard | `target/gate/debug/qr-governance structure --report` output SHA-256 `e8c1a905c0826b680004993eb094dab5eb2c47cdef7d8b11455b0b335afe9962`; metrics below |

### Fixture manifest by area

Fixture file list command: sorted files matching `*/fixtures/*`, `*.golden.json`, or `golden-*` under the repository (excluding `target/` and `.git/`). Each row is the sorted `sha256sum` manifest digest of that area.

| Area | Files | Manifest SHA-256 |
|---|---:|---|
| `crates/quantrule-app/tests/fixtures` | 6 | `652b27b50a7d2617123dce65eb09bc71b71dcfbdeede70a1b02b67a0e8fade18` |
| `crates/quantrule-backtest-service/tests/fixtures` | 12 | `ed5f72b6da95b8bb87bceb1ccbda80272dc810e8a31ab034286faf0dae2d012c` |
| `crates/quantrule-backtest/tests/fixtures` | 11 | `49bf3db47268b85f927f37b17d66f816827dafeb880f18fb67d708e760e879cb` |
| `crates/quantrule-data-service/tests/fixtures` | 15 | `27c54cafbdbf3035c697a431f26a16a0d4dc64be22ab07623862d18ff5e7b681` |
| `crates/quantrule-deploy/tests/fixtures` | 147 | `25b03663b1e0ea55f834e5bd4f87fc88dc0c22a3956676c83d74756b00556f96` |
| `crates/quantrule-evidence-service/tests/fixtures` | 1 | `a4eddd6b9da8ec5f67a423e46cfc491fdd822ad552ab64e62042533f104125e9` |
| `crates/quantrule-gateway/tests/fixtures` | 2 | `6f4d7fe888c1bfbcd938a356ace524ffc6012b1630ee74aa687ed95d37a81cbc` |
| `crates/quantrule-model-service/tests/fixtures` | 6 | `4592b8f69b210e543929d47ac175283226654be8e72bcfa93870cb9a74d30f81` |
| `crates/quantrule-model/tests/fixtures` | 18 | `571bbcbcb1aa16bfeef630bd92dae4d9c325a6a71a3f7e9eef897ab3b5a4a1de` |
| `crates/quantrule-shell/tests/fixtures` | 78 | `c084c4b9201674261aff0ddedf74b01e2a138fca7065be9f349f8ddbf3eed945` |
| `crates/quantrule-simulation/tests/fixtures` | 1 | `be50a9167441575db04d2325f5c63b30372cee6d0e36974f10038279887e9775` |
| `docs/port-parity/PORT-001.golden.json` | 1 | `c6624a8a23ae9209bc4492cf78cf28b2ffd2b3ebe1817d40e3ca6e2e3ae8c3d2` |
| `tests/fixtures` | 16 | `9618ed15844c37ba0a6cf1842b9742f338cd21c63584420bf7d3512ab65d4c36` |

### Before-change scorecard

| Metric | Observed |
|---|---|
| Rust source files / lines (structural report) | 945 / 318,336 |
| Workspace crates / engine crates | 19 / 3 |
| Rust files over 600 / 800 / 1,000 lines | 167 / 73 / 1 (`command/generated.rs`, generated, exempt) |
| Hand-maintained browser files over 600 lines | 12, including 8 Svelte components; generated `contract.ts` (6,822) exempt |
| `pub` / `pub(crate)` declarations | 9,102 / 908 |
| `unwrap`/`expect` lines reported as non-test source | 2,561 (inflated by inline `#[cfg(test)]` modules; see REF-2026-12-22-09) |
| Workflow documents / refactor documents | 24 / 12 before this document |
| Golden fixtures | 314 files; aggregate manifest SHA-256 `99b9c2cc…` |
| Full gate | pass (exit 0); browser build emits one Vite chunk-size warning (1,074.99 kB JS, 271.41 kB gzip) |

## Findings

| ID | Impact | Area | Finding | Evidence | Principle | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| REF-2026-12-22-01 | Medium | shell | Model, Strategy, and Portfolio stage panels duplicate one screen implementation | `wc -l apps/web/src/lib/{Model,Strategy,Portfolio}StagePanel.svelte` = 544/501/600; labels/formatters at lines 68-117 in all three; 282 distinct nonblank lines appear in at least two files | duplication / cohesion | A / B / C | A | `cd apps/web && bun run check && bun test && bun run build && bun run e2e`; full gate | Refactored | [plan 4](../../execution-plans/2026-12-22/whole-project-refactor-campaign-4.md) · [PR #1818](https://github.com/quant-rule/quant-rule/pull/1818) |
| REF-2026-12-22-02 | Medium | shell | Five composite browser panels mix independent list, upload, detail, polling, and action flows | `ConfigsPanel.svelte` 906, `PacksPanel.svelte` 854, `SimulationChart.svelte` 846, `RunDetail.svelte` 834, `RunsPanel.svelte` 751; handlers span lines 126-515 | cohesion / atomicity | A / B / C | A | `bun run check`, `bun test`, `bun run build`, relevant `bun run e2e`; full gate | Refactored | [plan 5](../../execution-plans/2026-12-22/whole-project-refactor-campaign-5.md) · [PR #1819](https://github.com/quant-rule/quant-rule/pull/1819) |
| REF-2026-12-22-03 | Medium | layout | Cross-replica advisory-lock gate is copied three times across two services, with differing acquisition policies | `evidence-service/src/history_gate.rs` 155, `stage/gate.rs` 161, `data-service/src/artifacts/gate.rs` 144; same guard/error/retry/unlock structure; artifact gate blocks in `pg_advisory_lock`, the other two try-and-retry | duplication / boundary | A / B / C | A | `cargo test -p quantrule-evidence-service -p quantrule-data-service`; full gate; lock-key constants unchanged | Refactored | [plan](../../execution-plans/2026-12-22/whole-project-refactor.md) · [PR #1815](https://github.com/quant-rule/quant-rule/pull/1815) |
| REF-2026-12-22-04 | Medium | layout | Postgres run finalization is split across two same-named modules and duplicates failed-state outbox/stage writes | `evidence-service/src/lib.rs:37` `mod postgres_finalize`; `postgres_runs/mod.rs:14` `mod finalize`; `postgres_finalize.rs:100-176` vs `postgres_runs/finalize.rs:159-241` | cohesion / atomicity | A / B / C | A | `cargo test -p quantrule-evidence-service`; full gate; SQL and transaction fences unchanged | Refactored | [plan](../../execution-plans/2026-12-22/whole-project-refactor.md) · [PR #1815](https://github.com/quant-rule/quant-rule/pull/1815) |
| REF-2026-12-22-05 | Medium | backtest | Backtest stage runner mixes feed adapters, orchestration, and manifest/provenance serialization | `app/src/stages/backtest.rs` 978; `run` 208-287, `RunFeed`/`BundleFeed` 288-774, `stage_info`/`manifest_bytes`/`backtest_provenance_bytes` 786-921 | cohesion / atomicity | A / B / C | A | full gate; `cargo test -p quantrule-app`; golden bundle output hashes unchanged | Refactored | [plan 2](../../execution-plans/2026-12-22/whole-project-refactor-campaign-2.md) · [PR #1816](https://github.com/quant-rule/quant-rule/pull/1816) |
| REF-2026-12-22-06 | Medium | layout | Config root modules mix schema parsing with fingerprinting and condition grammar helpers and sit near the 1,000-line limit | `app/src/config/run.rs` 964 (load 105-716; fingerprint 779-957); `app/src/config/strategy.rs` 943 (parse 553-694; conditions 776-942) | cohesion | A / B / C | A | `cargo test -p quantrule-app`; full gate; config error strings and hashes unchanged | Refactored | [plan 2](../../execution-plans/2026-12-22/whole-project-refactor-campaign-2.md) · [PR #1816](https://github.com/quant-rule/quant-rule/pull/1816) |
| REF-2026-12-22-07 | Medium | tests | A catch-all worker test support module is 10 lines from the hard gate and inline test tails dominate several production files | `backtest-service/tests/worker/support.rs` 990; `simulation-service/tests/common/mod.rs` 714; inline tails: `progression/leg.rs` 856/958, `model-service/bundle.rs` 769/802, `deploy/check/ingress.rs` 745/770 | testability / readability | A / B / C | A | test count 4,938 unchanged; `cargo test --workspace`; `qr-governance check --checker file-size`; fixture manifest unchanged | Refactored | [plan 4](../../execution-plans/2026-12-22/whole-project-refactor-campaign-4.md) · [PR #1818](https://github.com/quant-rule/quant-rule/pull/1818) |
| REF-2026-12-22-08 | Medium | layout | Five gateway proxy families duplicate the profile, allowlist, URI, header, and error-forwarding prologue | `server/proxy/{data,model,evidence,simulation,events}.rs` 89/88/114/89/74 lines; duplicated blocks at lines 31-76, 30-75, 32-81, 31-76, 33-73; `signal_proxy.rs` repeats a variant | duplication / boundary | A / B / C | A | `cargo test -p quantrule-gateway`; full gate; exact 503 messages and path filtering unchanged | Refactored | [plan 2](../../execution-plans/2026-12-22/whole-project-refactor-campaign-2.md) · [PR #1816](https://github.com/quant-rule/quant-rule/pull/1816) |
| REF-2026-12-22-09 | Medium | tools | The structure scorecard counts inline `#[cfg(test)]` modules as production `unwrap`/`expect` violations | `qr-governance structure --report` reports 2,561; `checks/structure.rs:123-130` + path-only `is_test_file` at 588-596; production scan finds only the literal pattern at `structure.rs:129` | testability / readability | A / B / C | A | `qr-governance structure --report`; `qr-governance check --all`; governance unit test with inline test fixture | Refactored | [plan](../../execution-plans/2026-12-22/whole-project-refactor.md) · [PR #1815](https://github.com/quant-rule/quant-rule/pull/1815) |
| REF-2026-12-22-10 | Low | layout | Eleven `#[allow]` attributes have no adjacent rationale, including 10 `clippy::too_many_arguments` allowances hiding wide parameter lists | 30 non-test `#[allow]` attributes; 27 `too_many_arguments`; uncommented list: `bundle.rs:148,637`, `elpm_bundle.rs:33`, `research_commands.rs:130`, `verdict.rs:121`, `signal.rs:504`, `contract/validate/mod.rs:630`, `extended/families.rs:326`, `research_contracts/ledger.rs:357`, `research_contracts.rs:352`, `participation.rs:8` | readability | A / B / C | A | `cargo clippy --workspace --all-targets -- -D warnings`; source scan shows zero uncommented attributes | Refactored | [plan 3](../../execution-plans/2026-12-22/whole-project-refactor-campaign-3.md) · [PR #1817](https://github.com/quant-rule/quant-rule/pull/1817) |
| REF-2026-12-22-11 | Low | layout | Five service binaries duplicate `ClientError` to config-error mapping and repeat the metrics/drain/health startup scaffold | `model-service/src/main.rs:98-108`, `evidence-service/src/main.rs:617-626`, `strategy-service/src/main.rs:122-142`, `gateway/src/bin/qr_gateway.rs:212-222`, `backtest-service/src/main.rs:501-511` | duplication | A / B / C | A | `cargo test -p quantrule-runtime`; full gate; error messages and exit codes unchanged | Refactored | [plan 3](../../execution-plans/2026-12-22/whole-project-refactor-campaign-3.md) · [PR #1817](https://github.com/quant-rule/quant-rule/pull/1817) |
| REF-2026-12-22-12 | Low | shell | Browser stores repeat the same generation/reset/stale-response guard in every async action | `configs.svelte.ts` 88, `datasets.svelte.ts` 80, `packs.svelte.ts` 151, `runs.svelte.ts` 163, `signals.svelte.ts` 150; `let generation`, `reset()`, and `if (at !== generation)` repeated across all five | duplication | A / B / C | A | `bun run check`, `bun test`, `bun run build`; `profile-scope.e2e.ts`; full gate | Refactored | [plan 3](../../execution-plans/2026-12-22/whole-project-refactor-campaign-3.md) · [PR #1817](https://github.com/quant-rule/quant-rule/pull/1817) |

No High-impact finding was confirmed. Architecture boundaries enforced by the boundary guard, module docs, engine purity, and the full gate pass on the baseline.

### REF-2026-12-22-01 — Stage panels duplicate one screen implementation

- Expected invariant: Model, Strategy, and Portfolio stage screens share one implementation for stage labels, table formatters, detail rendering, selection reset, action confirmation, downloads, and bundle saving; each panel owns only its stage-specific submit form and evidence extras.
- Observed: `ModelStagePanel.svelte` (544 lines), `StrategyStagePanel.svelte` (501), and `PortfolioStagePanel.svelte` (600) repeat `tableLabels`, `tableFormatters`, and `detailLabels` at lines 68-117 in each file; `filterKind` at 119/119/141, `onMount` at 136/136/158, and `downloadAll` at 249/217/217. 282 distinct nonblank lines occur in at least two of the three files.
- Structural cause: the three panels were copy-adapted; shared behavior lives only partly in `stages.svelte.ts`, while markup, labels, and lifecycle remain per file.
- Impact: Medium — any label, action, confirmation, or download change needs three coordinated edits; drift is likely as stage actions grow.
- Affected contracts/docs: `docs/design.md` parity checklist; browser stage screens and `apps/web/e2e/{model,strategy,portfolio}-stage.e2e.ts`; no API contract change.
- Behavior risk: Low if labels, `data-testid` attributes, action order, and error text are preserved; verify with browser e2e.
- Dependencies: existing `RecordTable`, `RecordDetail`, `OptionForm`, `StageFilters`, `ConfirmDialog`, and `stages.svelte.ts`.
- Effort: M.
- Metric before: 3 panels, 1,645 lines; 282 shared nonblank lines; labels and formatters duplicated 3 times.
- Metric target: one shared stage-panel scaffold or composable; shared labels/formatters/action/download logic defined once; stage-specific files much smaller.
- Options:
  A. Extract a shared `StagePanel` component plus a shared labels/state helper; panels pass slots/props for their submit form and evidence views.
  B. Extract only the shared TypeScript labels, formatters, and action state, leaving markup duplicated.
  C. Keep the three copies and add a parity test.
- Recommendation: A; B is a bounded first step if markup extraction proves risky.
- Verification: `cd apps/web && bun run check && bun test && bun run build && bun run e2e`; full gate; existing model/strategy/portfolio stage e2e flows unchanged.
- Links: —

### REF-2026-12-22-02 — Composite browser panels mix independent flows

- Expected invariant: a panel composes focused child components/stores; list filtering/paging, upload, detail inspection, submission/coverage, polling/bulk actions, chart input/export, and marking do not all live in one component script.
- Observed: five hand-maintained panels exceed the 600-line scan trigger and mix flows: `ConfigsPanel.svelte` 906 (list filters lines 72-125, inspection 264, submit detail 287, coverage 310, upload 333, submit 416/420), `PacksPanel.svelte` 854 (packs/signals tab 89, pack lifecycle 309/327, signal submit/document 373/417), `SimulationChart.svelte` 846 (chart interaction 336-414, window/apply 235, download/export 213/251, mark/undo 414/497/515), `RunDetail.svelte` 834 (rerun 254, copy/verify 280/304, downloads 331/377), `RunsPanel.svelte` 751 (report cache 192, bulk archive/compare 319/374, polling 435/471, cancel 510).
- Structural cause: panels grew by accumulating per-action state and handlers in one `<script>` block; extraction was limited to a few leaf components.
- Impact: Medium — state and effects for unrelated flows interleave; a change in one flow requires understanding the whole 750–906-line component and its e2e surface.
- Affected contracts/docs: `docs/design.md` interaction and parity rules; `apps/web/e2e/{configs,packs,simulation-chart,run-detail,runs}.e2e.ts`; no API contract change.
- Behavior risk: Low when moved one flow at a time with state semantics, labels, and selectors preserved; browser e2e is the guard.
- Dependencies: existing `configs.svelte.ts`, `packs.svelte.ts`, `runs.svelte.ts`, `stages.svelte.ts`, `simulationRun.svelte.ts`, and shared table/form components.
- Effort: L, incremental per panel.
- Metric before: 5 panels totaling 4,191 lines; 8 Svelte components over 600 lines; 12 hand-maintained browser files over 600 lines.
- Metric target: split one panel per cycle into focused child components/controllers; no composite panel remains above 600 lines and each subflow has one owner.
- Options:
  A. Extract visible subflows into child components and keep state in the existing stores; one panel per cycle.
  B. Move each panel's script/effects into a `.svelte.ts` controller and leave the Svelte file presentational.
  C. Freeze current panels and require new flows to arrive as new components.
- Recommendation: A, one panel per cycle; use B for whichever panel's controller seam is simplest first.
- Verification: `cd apps/web && bun run check && bun test && bun run build && bun run e2e`; full gate; the relevant panel e2e flows.
- Links: —

### REF-2026-12-22-03 — Advisory-lock gate duplicated three times with differing policies

- Expected invariant: one shared cross-replica PostgreSQL advisory-lock gate primitive; services own only the lock key and any deliberate policy; acquisition, retry, connection release, and unlock-on-drop are defined once.
- Observed: `evidence-service/src/history_gate.rs` (155 lines), `evidence-service/src/stage/gate.rs` (161), and `data-service/src/artifacts/gate.rs` (144) each define an error, trait, `GuardInner { Memory, Postgres }`, guard, memory implementation, and PostgreSQL implementation. History and stage gates use `pg_try_advisory_lock` in a 25 ms loop and drop the pooled connection while waiting (`history_gate.rs:112-137`, `stage/gate.rs:136-159`); the artifact gate uses blocking `pg_advisory_lock` while holding a connection (`artifacts/gate.rs:128-143`). All three repeat unlock-on-drop logic.
- Structural cause: the gate was copied per service rather than extracted into `quantrule-runtime`, which already owns the PostgreSQL adapter boundary.
- Impact: Medium — concurrency-critical behavior already differs between copies; a fix to lock release or retry can miss the other services, and a blocker can exhaust a pool if the policies diverge further.
- Affected contracts/docs: `docs/architecture/data-active-active.md`, `docs/architecture/cross-database-consistency.md`, `docs/architecture/module-map.md`; no schema change.
- Behavior risk: Medium — lock keys and blocking versus try-and-retry behavior are observable under contention; a refactor must preserve chosen semantics, and any policy change belongs in the Audit Workflow.
- Dependencies: `quantrule-runtime` already carries sqlx and the adapter boundary; no new dependency.
- Effort: M.
- Metric before: 3 gate modules (460 lines); 3 copies of guard/error/acquire/unlock; 2 acquisition policies.
- Metric target: one generic gate in `quantrule-runtime`; three thin service wrappers/constants; tests cover key identity, retry, release, and drop.
- Options:
  A. Add a generic advisory gate in `quantrule-runtime` parameterized by lock key and acquisition policy; service modules become constants/wrappers.
  B. Keep service traits and wrappers but share one runtime implementation type behind them.
  C. Keep copies and add a conformance test across them.
- Recommendation: A; preserve each current policy explicitly in the first move, then decide separately whether to standardize.
- Verification: existing `history_gate` test plus new shared-gate tests; `cargo test -p quantrule-evidence-service -p quantrule-data-service -p quantrule-runtime`; full gate; lock key constants byte-identical.
- Links: —

### REF-2026-12-22-04 — Postgres run finalization split across two same-named modules

- Expected invariant: Postgres run-store terminal operations live under the `postgres_runs` module tree, one source per transition, with shared stage/outbox SQL helpers; the fenced leader path and worker path remain explicit.
- Observed: `evidence-service/src/lib.rs:37` declares root `mod postgres_finalize;` (238 lines) implementing `PgRunStore::finalize_succeeded` (line 16) and `finalize_failed` (line 100), plus `live_leader`, `update_stage`, `insert_artifact`. `postgres_runs/mod.rs:14` declares `mod finalize;` (`postgres_runs/finalize.rs`, 241 lines) implementing `pg_computed` (line 8), `pg_computed_with_selection` (19), `pg_complete` (126), `pg_fail_finalization` (143), and `pg_fail` (159). `pg_fail` (159-241) repeats the outbox delete/insert and stage update from `finalize_failed` (100-176).
- Structural cause: incremental extraction left fenced finalization at crate root while newer computed/fail paths were added under `postgres_runs`, producing two "finalize" modules and partial duplicated SQL.
- Impact: Medium — terminal writes are the highest-risk transaction paths; two files must be read together and duplicated fail/outbox writes can drift.
- Affected contracts/docs: `docs/architecture/control-plane.md`, `cross-database-consistency.md`, `module-map.md`; no schema change.
- Behavior risk: High if SQL order, transaction fences, leader checks, or rollback paths change; a move/extract must preserve exact statements and transaction boundaries.
- Dependencies: none new.
- Effort: M.
- Metric before: 2 modules, 479 lines; 2 same-named `finalize` modules; duplicate failed-state outbox/stage writes.
- Metric target: one `postgres_runs` finalization home (for example `complete` and `fail` submodules) with shared stage/outbox helpers; zero root `postgres_finalize`.
- Options:
  A. Move fenced writes under `postgres_runs/` and extract shared stage/outbox helpers, preserving fenced and unfenced paths.
  B. Keep the two modules, rename the root one, and extract only the shared helpers.
  C. Leave as is and document the split.
- Recommendation: A, first as a move-only commit, then the shared-helper seam.
- Verification: `cargo test -p quantrule-evidence-service` (runs, leader, outbox conformance, no-partial-publish); full gate; exact SQL text and transaction sequence preserved.
- Links: —

### REF-2026-12-22-05 — Backtest stage runner mixes three seams

- Expected invariant: `stages/backtest.rs` orchestrates the coupled run; feed adapters own reading upstream state; manifest/provenance helpers own output serialization.
- Observed: `app/src/stages/backtest.rs` is 978 lines. `run` is at 208-287, `RunFeed` and `BundleFeed` at 288-774 (486 lines), and `stage_info`, `manifest_bytes`, `backtest_provenance_bytes` at 786-921 (135 lines); tests start at 922. The file doc says the module adds no domain logic, but it contains two feed implementations plus artifact serialization.
- Structural cause: feed adapters and manifest serializers were defined inline around the runner instead of under a `stages/backtest/` module directory.
- Impact: Medium — 22 lines below the hard gate; a manifest/provenance change touches the same file as feed progress and engine stepping.
- Affected contracts/docs: stage bundle and manifest contracts in `docs/config/`; `docs/architecture/module-map.md`; output format unchanged.
- Behavior risk: Low for a code move; manifest and provenance bytes must remain byte-identical.
- Dependencies: existing `artifact::write`, `render_report`, and stage artifact modules.
- Effort: M.
- Metric before: 978 lines; 3 responsibilities in one file.
- Metric target: split into runner, feed adapter, and manifest/provenance modules (each substantially below 600 lines), with runner importing them; output bytes unchanged.
- Options:
  A. Split into `stages/backtest/{mod,feed,manifest}.rs` (or equivalent) in one planned seam set.
  B. Move feed adapters first in one cycle, then manifest/provenance in a second.
  C. Leave the file and freeze additions.
- Recommendation: A; if the campaign enforces one seam per PR, use B's two cycles.
- Verification: `cargo test -p quantrule-app`; full gate; compare backtest bundle manifest/provenance hashes and golden fixtures before and after.
- Links: —

### REF-2026-12-22-06 — Config root modules mix parsing with unrelated helpers

- Expected invariant: `config/run.rs` and `config/strategy.rs` own schema parsing and validation; fingerprinting and condition grammar/helper code have dedicated modules, consistent with the existing `run_v5`, `strategy/typed`, and `strategy/selection` submodules.
- Observed: `app/src/config/run.rs` is 964 lines: `RunConfig` load/validation spans 105-716, while `fingerprint_bundle`, legacy/v5 fingerprinting, file bytes, model input hash, and referenced-path resolution span 779-957 (about 179 lines). `app/src/config/strategy.rs` is 943 lines: engine selection/validation 80-225, parsing 553-694, and condition parsing plus numeric helpers 776-942 (about 167 lines).
- Structural cause: helpers accumulated in the composition-root modules as schemas evolved; existing submodules show the intended split pattern was applied only to newer schemas.
- Impact: Medium — both files are within 60 lines of the hard gate; parsing and fingerprint/condition concerns collide, so schema changes and provenance changes are not local.
- Affected contracts/docs: run and strategy config contracts under `docs/config/`; error text and hashes are part of contract behavior.
- Behavior risk: Low — a module move must keep parse error text, paths, ordering, and hash inputs byte-identical.
- Dependencies: none new.
- Effort: M.
- Metric before: `run.rs` 964 lines (`run_v5` submodule already separate), `strategy.rs` 943 lines (`typed`/`selection` already separate).
- Metric target: move fingerprinting to `config/fingerprint.rs` and condition parsing/helpers to a `strategy` submodule; root files below 800 lines; hashes and errors unchanged.
- Options:
  A. Split both modules in separate cycles (one seam per PR).
  B. Split `run.rs` fingerprinting first, then leave `strategy.rs` for a later campaign.
  C. Leave both and add a size guard note.
- Recommendation: A; treat each module as its own seam/cycle.
- Verification: `cargo test -p quantrule-app`; full gate; golden config/run-v5 tests and config error string tests unchanged.
- Links: —

### REF-2026-12-22-07 — Catch-all test support and inline test tails crowd the file gate

- Expected invariant: shared test fixtures are grouped by concern in support modules; large test suites live in dedicated test modules; production module files remain readable.
- Observed: `crates/quantrule-backtest-service/tests/worker/support.rs` is 990 lines, 10 lines below the 1,000-line hard gate, and mixes queue/object fakes, fixtures, model-bundle building, failure data/model/evidence clients, and worker-service builders (items at lines 34-974). `crates/quantrule-simulation-service/tests/common/mod.rs` is 714 lines and contains a full in-memory store plus request fixtures. Inline test tails dominate several source files: `model/src/progression/leg.rs` 856 test lines of 958 (102 production), `model-service/src/bundle.rs` 769 of 802 (33 production), `deploy/src/check/ingress.rs` 745 of 770 (25 production), `app/src/stages/strategy/bundle.rs` 668 of 930, `deploy/src/validate/secrets.rs` 654 of 840, `runtime/src/client/http.rs` 630 of 785, `backtest/src/benchmark/mod.rs` 580 of 592 (12 production), `model/src/events/panel.rs` 522 of 896, and `model/src/events/level.rs` 520 of 906.
- Structural cause: tests were appended inline and shared fixtures accumulated in catch-all support files instead of being split by fake, fixture, and service concern.
- Impact: Medium — any new helper in the worker support file risks failing the hard gate; production files near 900 lines are mostly test tail, obscuring their real seam.
- Affected contracts/docs: test conventions in `AGENTS.md` sections 3 and 4; no product contract change.
- Behavior risk: Low for moves; test names, count, assertions, and fixtures must remain unchanged.
- Dependencies: none new.
- Effort: M.
- Metric before: 4,938 tests; 0 hand-maintained files over 1,000; 73 Rust files over 800; worker support 990 lines; 9 files with >500-line inline test tails.
- Metric target: split worker support into fakes/fixtures/services under a support directory; move large inline test blocks into sibling test modules by behavior; test inventory remains 4,938 and fixture manifest unchanged.
- Options:
  A. Split the worker support module and relocate the largest inline test tails (one test module per cycle).
  B. Split only the 990-line worker support module now and track inline tails separately.
  C. Leave and rely on the 1,000-line gate.
- Recommendation: A, starting with worker support because it is closest to blocking change.
- Verification: `CARGO_TARGET_DIR=target/gate cargo test --workspace -- --list` count remains 4,938; `cargo test --workspace`; `qr-governance check --checker file-size`; fixture manifest SHA-256 unchanged.
- Links: —

### REF-2026-12-22-08 — Gateway proxy families duplicate the request prologue

- Expected invariant: `server/proxy/mod.rs` owns the shared profile resolution, upstream check, path allowlist application, `OriginalUri` handling, header replacement, deadline-aware forwarding, error mapping, and response conversion; each family module owns only its allowlist predicate and handler.
- Observed: `server/proxy/data.rs` (89 lines), `model.rs` (88), `evidence.rs` (114), `simulation.rs` (89), and `events.rs` (74) repeat the same sequence (`forward_*` at lines 31-76, 30-75, 32-81, 31-76, and 33-73). `signal_proxy.rs` (72 lines) repeats a rewritten variant. The module doc already says the family module owns only its path allowlist and forwarder, but the forwarding body is duplicated too.
- Structural cause: extraction stopped at `forward_upstream`; each family copied request preparation and error mapping around it.
- Impact: Medium — header filtering, `OriginalUri` restore, and `503` wording sit on the security boundary and must stay identical across five copies; adding a proxy family multiplies the risk.
- Affected contracts/docs: `docs/architecture/http-api.md`, `services.md`, `module-map.md`; no endpoint contract change.
- Behavior risk: Medium — request headers, path normalization, allowlist semantics, and error strings must be byte-identical; gateway tests are the guard.
- Dependencies: none new.
- Effort: S/M.
- Metric before: 5 forwarder copies, 454 lines across the five proxy families; repeated prologue in each.
- Metric target: one shared family-forwarding helper in `proxy/mod.rs` taking service, upstream, allowlist, and service label; family modules retain only handler plus allowlist; duplicated prologue removed.
- Options:
  A. Add a shared `forward_family` helper and reduce each proxy module to handler plus allowlist predicate.
  B. Share only the request-preparation helper and keep the call/error mapping in each family.
  C. Keep copies for explicit security review clarity and add cross-family contract tests.
- Recommendation: A, verified against existing gateway surface/security tests.
- Verification: `cargo test -p quantrule-gateway`; full gate; assert exact error messages, path filtering, and header allowlists unchanged.
- Links: —

### REF-2026-12-22-09 — Structure scorecard counts inline tests as production panics

- Expected invariant: the structural report's panic-hygiene metric counts production code only, or names production and inline-test counts separately, and a regression test proves the boundary.
- Observed: `target/gate/debug/qr-governance structure --report` reports `unwrap/expect lines in non-test source | 2561`. `checks/structure.rs:123-130` counts `.unwrap()` or `.expect(` in every source file for which path-based `is_test_file` (`588-596`) is false; that predicate only filters paths with a `tests` component or `tests.rs`/`*_tests.rs` filenames and does not exclude inline `#[cfg(test)]` modules. Scanning non-test paths before the first `#[cfg(test)]` line finds one match, the literal pattern string at `checks/structure.rs:129`; production library code contains no call.
- Structural cause: test-file detection is path-based only, while the codebase mostly places unit tests inline in `src` files.
- Impact: Medium — the refactor baseline overstates production panic sites by about 2,560 and would hide a real future regression; it also makes the scorecard's evidence claim unreliable.
- Affected contracts/docs: `docs/workflows/refactor-workflow.md` lens (error and panic hygiene), `docs/refactors/README.md` baseline.
- Behavior risk: Low — tooling output changes to the intended measure; no product behavior.
- Dependencies: none.
- Effort: S.
- Metric before: reported 2,561; actual production call sites 0 (one string-literal match); inline-test occurrences explain the difference.
- Metric target: report production count 0/1 and a separate inline-test count if useful; regression test with an inline `#[cfg(test)] mod tests` fixture.
- Options:
  A. Exclude inline `#[cfg(test)]` item bodies from production counting and report a second inline-test metric.
  B. Keep the raw count but rename the label to include inline tests, and add a production-only metric beside it.
  C. Leave the report unchanged.
- Recommendation: A.
- Verification: `qr-governance structure --report`; `qr-governance check --all`; governance tests include an inline test fixture.
- Links: —

### REF-2026-12-22-10 — Lint allowances lack rationale where parameter lists are wide

- Expected invariant: every `#[allow]` is at the narrowest scope and carries a comment explaining why the lint is inapplicable; wide parameter lists are either documented as flat record constructors or grouped into a type that encodes an invariant.
- Observed: 30 non-test `#[allow]` attributes in `crates/*/src`; 27 are `clippy::too_many_arguments`. Ten of those and the single `clippy::type_complexity` attribute have no adjacent rationale: `app/src/artifact/model_bundle/bundle.rs:148,637`, `elpm_bundle.rs:33`, `shell/src/command/research_commands.rs:130`, `governance/src/improvement/model_claim/verdict.rs:121`, `model/src/events/signal.rs:504`, `governance/src/contract/validate/mod.rs:630`, `model/src/events/extended/families.rs:326`, `governance/src/checks/research_contracts/ledger.rs:357`, `research_contracts.rs:352`, and `model/src/readings/extended/participation.rs:8`. Seventeen other `too_many_arguments` sites already carry rationale comments.
- Structural cause: repeated wide helper/constructor signatures and occasional allow attributes added without the required explanation.
- Impact: Low — readability and lint hygiene; wide signatures can grow further unnoticed.
- Affected contracts/docs: `AGENTS.md` section 3 lint rule; refactor lens size/complexity.
- Behavior risk: Low; adding rationale comments is inert; grouping parameters into domain structs changes internal call sites only.
- Dependencies: none.
- Effort: S/M.
- Metric before: 30 non-test allows; 11 without adjacent rationale (10 `too_many_arguments`, 1 `type_complexity`).
- Metric target: zero uncommented allow attributes; every remaining allow states why grouping would not enforce an invariant; grouped structs only where they encode one.
- Options:
  A. Add the missing rationale comments first and keep the lint allow; then group only lists where a domain struct is clearer.
  B. Group wide parameter lists into request/config structs and remove the corresponding allows.
  C. Leave as is.
- Recommendation: A first; B only where a named domain invariant exists.
- Verification: `cargo clippy --workspace --all-targets -- -D warnings`; full gate; source scan shows zero uncommented attributes.
- Links: —

### REF-2026-12-22-11 — Service binaries duplicate config-error mapping and startup boilerplate

- Expected invariant: `quantrule-runtime` owns the `ClientError` to `RuntimeError::Config` mapping and the shared startup pieces (`Metrics`, `Drain`, `HealthRegistry`, object-store probe); service binaries keep only service-specific wiring.
- Observed: five implementations of the same mapping: `model-service/src/main.rs:98-108`, `evidence-service/src/main.rs:617-626`, `strategy-service/src/main.rs:122-142`, `gateway/src/bin/qr_gateway.rs:212-222`, and `backtest-service/src/main.rs:501-511`. Signatures differ (`data_config_error(error)` versus `service_config_error(service, error)`), and the strategy version matches every `ClientError` variant while model/evidence assume `Service::Data`. The same startup sequence (`Config::from_env`, `logging::init`, `Shutdown::channel`, `Metrics::new`, `Drain::new`, `metrics::start`, `HealthRegistry::named`, upstream probe registration) is repeated across the model, strategy, evidence, simulation, and backtest mains and the gateway binary.
- Structural cause: `quantrule_runtime` exposes `serve_config` and health helpers but not the client-error mapping or a small startup composition helper, so each binary hand-rolls the same steps.
- Impact: Low — startup/error text can drift between services; no domain logic is affected.
- Affected contracts/docs: service catalog and configuration error behavior; no HTTP API shape change.
- Behavior risk: Low — preserve exact config error fields and message text; startup ordering must remain equivalent.
- Dependencies: none new.
- Effort: S/M.
- Metric before: 5 copies of client-config error mapping; 6 binaries repeating metrics/drain/health/object-store bootstrap.
- Metric target: one runtime helper for `ClientError` mapping used by every binary; optionally a shared startup scaffold for the repeated metrics/drain/health/object-store sequence.
- Options:
  A. Extract the client-config error mapping into `quantrule-runtime` and replace all five copies.
  B. Also extract the shared startup scaffold for metrics, drain, health, and object-store probe.
  C. Leave copies and rely on full-gate tests.
- Recommendation: A first; B as a separate cycle if startup drift recurs.
- Verification: `cargo test -p quantrule-runtime`; binary tests in the affected services; full gate; error messages and exit codes unchanged.
- Links: —

### REF-2026-12-22-12 — Browser stores repeat the scoped-generation loader guard

- Expected invariant: scoped browser stores share one stale-response guard and reset primitive so no action can forget to reject an in-flight response after a profile switch.
- Observed: `configs.svelte.ts` (88 lines), `datasets.svelte.ts` (80), `packs.svelte.ts` (151), `runs.svelte.ts` (163), and `signals.svelte.ts` (150) each declare `let generation = 0`, a `reset()` that increments it, and repeat `const at = generation` plus `if (at !== generation) return;` in every async operation. The same pattern appears across all five files and in multiple actions per file.
- Structural cause: each store was hand-rolled with the same protocol rather than using one small scoped-store helper.
- Impact: Low — duplication and a missed-guard risk when a new action is added; existing profile-scope behavior is covered by tests.
- Affected contracts/docs: `docs/design.md` client state rules; `docs/architecture/client.md`; no API contract change.
- Behavior risk: Low if reset and stale-response semantics are preserved exactly; verify with `profile-scope.e2e.ts`.
- Dependencies: none; plain TypeScript module.
- Effort: S.
- Metric before: 5 stores, each repeating generation/reset/guard code across async actions.
- Metric target: one helper (for example `createScopedStore` or `scopedRequest`) owns generation, reset, and current-generation checks; stores keep only state and endpoint payloads.
- Options:
  A. Extract a small scoped-store/request helper and migrate the five stores one at a time.
  B. Extract only an `isCurrent(at)`/reset helper to remove repeated guard boilerplate.
  C. Leave as is.
- Recommendation: A, one store per cycle.
- Verification: `cd apps/web && bun run check && bun test && bun run build`; `profile-scope.e2e.ts`; full gate.
- Links: —

## Observations and limitations

- **Public surface observation (Info):** the scorecard reports 9,102 `pub` declarations against 908 `pub(crate)`; many crates expose all top-level modules. No unauthorized dependency edge was found: `quantrule-gateway` links no app/engine/service crate, service boundaries and schema ownership pass the boundary test, and engine purity passes. A visibility-narrowing campaign would be a separate decision, not a confirmed structural defect.
- **Runtime client fake placement (Info):** `runtime/src/client.rs` is 950 lines and still holds `MemoryDataClient` (lines 578-851), while `runtime/src/client/memory.rs` (98 lines) already exists and other client fakes live in their own submodules. No defect was verified; a future low-priority seam is to move `MemoryDataClient` beside the other fakes.
- **Non-standard module loading (Info):** `quantrule-api/src/stage.rs:614` uses `#[path = "stage_tests.rs"]` for its test module, and `quantrule-model/src/portfolio.rs:19` and `quantrule-backtest/src/strategy/registry.rs:129` use `include!` for build-script-generated registry tables. The generated tables are governance-checked; the `#[path]` is a minor test-layout exception and was not counted as a finding.
- **Frozen protocol duplication (Info):** governance model-characterization v1 and v2 share roughly 250 lines of protocol/extraction concepts, but both are frozen historical evidence contracts; unifying them would need an explicit human decision about historical reproducibility.
- **Generated artifacts (Info):** `apps/web/src/lib/generated/contract.ts` (6,822 lines) and `crates/quantrule-shell/src/command/generated.rs` (4,156 lines) are generated, contract-checked, and exempt from the file-size rule; they are not hand-maintained modules.
- **Gate warning:** the full gate's Vite build warns that the browser JS chunk is 1,074.99 kB (271.41 kB gzip), above the 500 kB advisory. No performance claim is made and no benchmark was run; this is a watch item, not a refactor finding.
- **Unexamined tiers:** this assessment ran the full fast gate (including Rust unit/integration/doc/checker suite and browser check/unit/build). It did not run browser e2e, composed, multi-host, HA, or cross-machine determinism tiers; those remain verification gates for changed paths. No performance benchmark was run.
- **Read-only boundary:** the assessment changed no code, tests, fixtures, issues, or pull requests. Findings were `Open` for the Refactor Planner to verify, deduplicate, and turn into an approved execution plan; no implementation had started at assessment time.

## Dated status note — 2026-12-22 campaign

`REF-2026-12-22-09`, `REF-2026-12-22-03`, and `REF-2026-12-22-04` moved to `In progress` under the approved [whole-project refactor campaign plan](../../execution-plans/2026-12-22/whole-project-refactor.md). The baseline evidence above is unchanged; implementation and verification evidence live in the plan and AI transparency log. The remaining findings stay `Open` for a later campaign.

## Dated status note — campaign 2

PR #1815 merged campaign 1; `REF-2026-12-22-09`, `REF-2026-12-22-03`, and `REF-2026-12-22-04` are `Refactored` pending independent verification. `REF-2026-12-22-05`, `REF-2026-12-22-06`, and `REF-2026-12-22-08` moved to `In progress` under the [campaign 2 plan](../../execution-plans/2026-12-22/whole-project-refactor-campaign-2.md). The remaining findings stay `Open`.

## Dated status note — campaign 3

PR #1816 merged campaign 2; `REF-2026-12-22-05`, `REF-2026-12-22-06`, and `REF-2026-12-22-08` are `Refactored` pending independent verification. `REF-2026-12-22-10`, `REF-2026-12-22-11`, and `REF-2026-12-22-12` moved to `In progress` under the [campaign 3 plan](../../execution-plans/2026-12-22/whole-project-refactor-campaign-3.md). The remaining findings stay `Open`.

## Dated status note — campaign 4

PR #1817 merged campaign 3; `REF-2026-12-22-10`, `REF-2026-12-22-11`, and `REF-2026-12-22-12` are `Refactored` pending independent verification. `REF-2026-12-22-01` and `REF-2026-12-22-07` moved to `In progress` under the [campaign 4 plan](../../execution-plans/2026-12-22/whole-project-refactor-campaign-4.md). `REF-2026-12-22-02` remains `Open`.

## Dated status note — campaign 5

PR #1818 merged campaign 4; `REF-2026-12-22-01` and `REF-2026-12-22-07` are `Refactored` pending independent verification. `REF-2026-12-22-02` is `Refactored` under the [campaign 5 plan](../../execution-plans/2026-12-22/whole-project-refactor-campaign-5.md) and [PR #1819](https://github.com/quant-rule/quant-rule/pull/1819), pending independent verification. All twelve findings are `Refactored`; none remain `Open`.
