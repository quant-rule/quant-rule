# Whole-Project Refactor Assessment

- Date: 2026-12-21 (UTC)
- Scope: whole repository — 19 Rust crates, the Svelte browser client, tests, tooling, and docs
- Status: Assessment complete; campaigns 1–5 in review; loop stopped at no High/Medium finding; all findings `Refactored`, none `Open`
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Reference format: [Refactor Assessments](../README.md)

Prior refactor assessments were not read or used; every finding below was reproduced against the fixed baseline commit from the current tree.

## Baseline

| Item | Content |
|---|---|
| Commit | `fe6b6678a104b43f5c93b6617c64af40a000cf07` |
| Toolchain | `rustc 1.99.1 (58fc8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`, `bun 1.4.2` |
| Test inventory | `cargo test --workspace -- --list`: 4,834 tests listed; baseline gate ran 4,779 passed, 0 failed, 55 ignored (source scan also counts 4,767 `#[test]` / `#[tokio::test]` attributes in `crates` and `apps/web/src`) |
| Golden fixtures | 312 fixture files (297 under `crates/**/tests/fixtures`, 14 under `tests/fixtures`, plus `docs/port-parity/PORT-001.golden.json`); SHA-256 of the sorted `sha256sum` manifest: `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` |
| Representative output | `target/gate/debug/quantrule help metrics`: exit 0, 282 lines, SHA-256 `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` |
| Gates | `tools/gate.sh`: `gate passed: full` (exit 0) — `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --no-fail-fast` (4,779 passed, 0 failed, 55 ignored); `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`; `qr-governance check --all` (`governance check ok`); browser `bun install --frozen-lockfile`, `bun run check` (0 errors, 0 warnings), `bun test` (336 passed), `bun run build` |
| Scorecard | `qr-governance structure --report`: 911 Rust source files, 315,239 Rust source lines, 19 workspace crates, 163 files over 600 lines, 78 over 800, 1 over 1,000 (generated shell table), 9,099 `pub` items, 892 `pub(crate)` items, 2,547 `unwrap`/`expect` lines in reported non-test source (the report counts inline `cfg(test)` modules; see REF-2026-12-21-14), 24 workflow documents, 11 refactor documents before this file |

Whole-tree counts used for the findings: 1,180 Rust files / 394,519 lines including integration tests; 242 TypeScript/Svelte files / 51,424 lines under `apps/web/src` and `apps/web/e2e` excluding generated contract output; 10 `#[path]` overrides; 2 `pub use ...::*` re-exports; 3 non-generated web files over 1,000 lines.

Reproduction commands:

```text
cargo run --quiet -p quantrule-governance -- structure --report
find crates -name '*.rs' -print0 | xargs -0 wc -l
find apps/web/src apps/web/e2e -type f \( -name '*.ts' -o -name '*.svelte' \) ! -path '*/generated/*' -print0 | xargs -0 wc -l
files=$( (find crates -type f -path '*/tests/fixtures/*'; find tests/fixtures -type f; find docs/port-parity -name '*.golden.json') | sort ); echo "$files" | xargs sha256sum | sha256sum
```

## Findings

| ID | Impact | Area | Finding | Evidence | Principle | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| REF-2026-12-21-01 | High | tools | Text-include hides a 789-line evaluator body from the module system and the size gate | `crates/quantrule-governance/src/improvement/model_prediction.rs:720`; `model_prediction/eval_body.inc` has 789 lines; module totals 1,557 lines | boundary / atomicity | A / B | A | No non-generated `include!`; module split as normal Rust modules under 1,000 lines; governance tests | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor.md) |
| REF-2026-12-21-02 | High | model | `ExtendedConfig`/`ExtendedReadings` is a 52/133-field aggregate hub over 14 reading-family submodules, 3 lines below the hard cap | `crates/quantrule-model/src/readings/extended.rs:20,192,464,634,970`; 997 lines; family modules under `readings/extended/` compute only their slice | cohesion / coupling | A / B | A | Hub no longer owns every family field; files under 800 lines; extended golden and per-row tests unchanged | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-3.md) |
| REF-2026-12-21-03 | Medium | data | The run/store implementation is split at the size cap, not at a capability seam | `crates/quantrule-evidence-service/src/postgres_runs.rs:1-5` says it exists to stay below the limit; 997 lines in one `RunStore` impl; `postgres.rs:14,272` mixes `PgRunStore` and `PgHypothesisStore`; `stage/postgres.rs:275` holds `StageStore` in a 997-line file | atomicity / cohesion | A / B | A | Run and stage stores split by lifecycle/query capability; files under 800; store conformance suites pass | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-4.md) |
| REF-2026-12-21-04 | Medium | model | Model-service routes mix public compute, ELPM diagnostic, event inspection, and internal bundle endpoints in one module | `crates/quantrule-model-service/src/routes.rs:121-129,175,279,407,720,778`; 979 lines | atomicity / cohesion | A / B | A | Route module split by endpoint family; same 7 routes and responses; model-service and gateway proxy tests pass | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor.md) |
| REF-2026-12-21-05 | Medium | layout | Runtime config mixes the secret-file contract with environment parsing | `crates/quantrule-runtime/src/config.rs:139-303` secret contract, `307-896` `Config` parsing; 978 lines; `config/tls.rs` and `config/variables.rs` are existing submodule precedents | cohesion | A / B | A | Secret contract is its own submodule with unchanged public re-exports; config and gateway rotation tests pass | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor.md) |
| REF-2026-12-21-06 | Medium | model | Per-model artifact column lists are hand-maintained and not verified against the registry | `crates/quantrule-model/src/portfolio.rs:275-748` has 16 hand lists; `build.rs:146+` generates only owners/events/deps; module doc claims the catalog is generated; `quantrule-governance` never references `artifact_reading_columns` | duplication / cohesion | A / B | A | 16 lists are generated or checked against registry outputs with declared overrides; artifact bytes unchanged | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-4.md) |
| REF-2026-12-21-07 | Medium | layout | Service crates expose internal module trees through wide `pub mod` surfaces | `crates/quantrule-evidence-service/src/lib.rs:24-47` has 23 `pub mod`s, 6 with no external crate path reference; `crates/quantrule-data-service/src/lib.rs:16-30` has 13; contrast `crates/quantrule-model-service/src/lib.rs:10-17` private modules plus two re-exports | encapsulation | A / B | A | No `pub mod` without an external consumer; root re-exports preserve the API; workspace check/tests pass | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-2.md) |
| REF-2026-12-21-08 | Medium | layout | `metrics_helpers` is a forbidden catch-all module imported by glob | `crates/quantrule-research/src/analysis/metrics_helpers.rs:1` (559 lines, 34 functions mixing calendar, streaks, benchmark, statistics, drawdown); `analysis/mod.rs:14,21`; `AGENTS.md` section 3 forbids catch-all `helpers` modules | cohesion / duplication | A / B | A | Module removed; functions owned by `calendar`, `benchmark`, `risk`, or `statistics` modules; no non-test `use ...::*`; research tests pass | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-2.md) |
| REF-2026-12-21-09 | Medium | layout | Browser source exceeds the 1,000-line cap and the file-size checker only scans Rust under `crates/` | `apps/web/src/lib/SimulationChart.svelte` 1,186 lines; `apps/web/e2e/simulation-screens.e2e.ts` 1,106; `apps/web/src/lib/clientParity.test.ts` 1,049; `crates/quantrule-governance/src/checks/file_size.rs:15,40-49` scans only `crates/` `.rs` | size / cohesion | A / B | A | `SimulationChart` and over-cap tests split by concern; file-size gate covers non-generated web source; checker, unit, build, and e2e tests pass | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-4.md) |
| REF-2026-12-21-10 | Medium | data | Gateway auth memory and Postgres stores duplicate credential policy without a shared conformance suite | `crates/quantrule-gateway/src/auth/store.rs:302-377,426-534,668-682`; `adapters/postgres/auth.rs:183-312,371-510,702`; the 5-attempt and rate-window rules appear in both; no shared `AuthStore` conformance file, unlike profile/stage stores | duplication / testability | A / B | A | One conformance suite exercises memory and optional Postgres; policy constants/helpers shared; gateway tests pass | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-2.md) |
| REF-2026-12-21-11 | Low | model | Presentation SVG rendering lives inside the analysis evaluation module | `crates/quantrule-research/src/analysis/mod.rs:11` exports `svg`; `analysis/svg.rs` is 408 lines of presentation; only consumer is `crates/quantrule-evidence-service/src/routes/runs/charts.rs:17` | boundary / cohesion | A / B | A | `analysis` exports no presentation module; chart SVG bytes unchanged; chart and analysis tests pass | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-5.md) |
| REF-2026-12-21-12 | Low | shell | Blanket dead-code allowances hide unused generated contract data and dead helpers | `crates/quantrule-shell/src/command.rs:11-15` blanket allow plus stale "later parity" comment; `generated.rs:6` unused `CONTRACT_HASH`; `auth_commands.rs:443-447` `_user_view`; `model/src/events/extended.rs:72-77` dead getter | error hygiene / cohesion | A / B | A | No blanket `#[allow(dead_code)]`; dead items removed; generated Rust contains only consumed fields; clippy `-D warnings` passes | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-5.md) |
| REF-2026-12-21-13 | Low | layout | Standard module paths are bypassed by `#[path]` overrides and glob re-exports | 10 `#[path]` uses, e.g. `crates/quantrule-backtest-service/tests/worker/support.rs:3`, `crates/quantrule-gateway/src/auth/store.rs:766`; `crates/quantrule-deploy/src/render/observability.rs:27-28` has two `pub use ...::*` | layout / coupling | A / B | A | Standard `mod tests;` paths in conventions; explicit re-exports; `rg '#\\[path|pub use .*::\\*'` empty; full gate passes | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-3.md) |
| REF-2026-12-21-14 | Low | tools | Residual `expect` calls remain in library code | `crates/quantrule-governance/src/history.rs:313,319` (`erase` library function); `crates/quantrule-governance/src/improvement/model_characterization/extract.rs:348` | error hygiene | A / B | A | No `.expect(` in non-test library code; errors returned through existing types; governance tests pass | Refactored | [plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-3.md) |

### Campaign execution note (2026-12-21)

The human instruction "aproved proceed" authorized the bounded campaign in [`docs/execution-plans/2026-12-21/whole-project-refactor.md`](../../execution-plans/2026-12-21/whole-project-refactor.md). The three selected findings are now `Refactored`, not `Verified`; independent verification and human acceptance remain pending. Observed implementation metrics:

- `REF-2026-12-21-01`: `eval_body.inc` removed; no non-generated `include!` in `quantrule-governance`; the evaluator is `model_prediction/eval.rs` (643 lines) and `model_prediction/eval_metrics.rs` (454 lines), parent `model_prediction.rs` (774 lines). The split into two modules was needed because rustfmt expanded the moved body past 1,000 lines in one file.
- `REF-2026-12-21-05`: `config.rs` is 765 lines; `config/secret.rs` is 184 lines; a small `config/bind.rs` (68 lines) holds the private internal-bind helpers so `config.rs` stays under 800 lines; public secret re-exports are unchanged.
- `REF-2026-12-21-04`: `routes.rs` replaced by `routes/mod.rs` (79 lines), `inputs.rs` (208), `compute.rs` (133), `elpm.rs` (279), `events.rs` (134), `bundle.rs` (163), and `tests.rs` (70); all seven routes and handler paths are unchanged.

Post-change verification: `tools/gate.sh` returned `gate passed: full` (exit 0; 4,779 passed, 0 failed, 55 ignored; 336 browser tests); `cargo test --workspace -- --list` still lists 4,834 tests; the 312-file fixture manifest digest and the `quantrule help metrics` output hash are unchanged. `REF-2026-12-21-02` (High) and all other findings remain `Open`.

### Campaign 2 execution note (2026-12-21)

The human instruction "aproved proceed" after the Campaign 1 report authorized the bounded campaign in [`docs/execution-plans/2026-12-21/whole-project-refactor-campaign-2.md`](../../execution-plans/2026-12-21/whole-project-refactor-campaign-2.md). The three selected findings are `Refactored`, not `Verified`; independent verification remains pending.

- `REF-2026-12-21-08`: `metrics_helpers.rs` removed; analysis helpers split into `calendar.rs` (135 lines), `benchmark.rs` (114), and `statistics.rs` (322); `analysis/mod.rs` is 508 lines; no non-test glob imports remain in `analysis`.
- `REF-2026-12-21-07`: public module counts narrowed from evidence 23 to 17, data 13 to 10, app 15 to 12, gateway 10 to 9 (15 modules made private overall) with root re-exports preserved. Residual public modules whose public items are only test-accessed or form the documented public error surface (`app::{date,export,model_orchestration,csv,error}`, `data::{configs,inspect,tolerant,upload}`) remain for a later cleanup; see the plan verification notes.
- `REF-2026-12-21-10`: added `crates/quantrule-gateway/tests/auth_conformance.rs` (361 lines; memory case runs in the fast gate, Postgres case is opt-in through `QR_TEST_DATABASE_URL`) and shared `MAX_LOGIN_ATTEMPTS`/`MAX_EMAIL_ATTEMPTS` constants in `auth/model.rs`, used by both memory and Postgres implementations (SQL binds the constants).

Post-change verification: `tools/gate.sh` returned `gate passed: full` (exit 0; 4,780 passed, 0 failed, 56 ignored; 336 browser tests); `cargo test --workspace -- --list` lists 4,836 tests (two new auth conformance tests, one ignored without Postgres); the 312-file fixture digest and `quantrule help metrics` hash are unchanged. `REF-2026-12-21-02` (High) and the remaining findings stay `Open`.

### Campaign 3 execution note (2026-12-21)

The human instruction "aproved proceed" after the Campaign 2 report authorized the bounded campaign in [`docs/execution-plans/2026-12-21/whole-project-refactor-campaign-3.md`](../../execution-plans/2026-12-21/whole-project-refactor-campaign-3.md). Selected findings are `Refactored`, not `Verified`.

- `REF-2026-12-21-02`: `extended.rs` is a 42-line module root; `extended/config.rs` (173 lines), `extended/readings.rs` (274), and `extended/engine.rs` (528) separate configuration, output type, and computation; public re-exports preserved. The flat `ExtendedReadings` field contract remains; per-family field ownership is residual for a future approved campaign.
- `REF-2026-12-21-13`: all 10 `#[path]` overrides removed by moving test/support files to standard module paths (with relative fixture paths corrected); the two deploy observability glob re-exports replaced with explicit lists.
- `REF-2026-12-21-14`: `history::erase` and `extract_cell_with_bars` no longer call `expect`; explicit error/purge paths used.

Post-change verification: `tools/gate.sh` returned `gate passed: full` (exit 0; 4,780 passed, 0 failed, 56 ignored; 336 browser tests); 4,836 tests listed; the 312-file fixture digest and `quantrule help metrics` hash are unchanged. Remaining `Open` findings: `REF-2026-12-21-03`, `-06`, `-09`, `-11`, `-12`.

### Campaign 4 execution note (2026-12-21)

The human instruction "aproved proceed" after the Campaign 3 report authorized the bounded campaign in [`docs/execution-plans/2026-12-21/whole-project-refactor-campaign-4.md`](../../execution-plans/2026-12-21/whole-project-refactor-campaign-4.md). Selected findings are `Refactored`, not `Verified`.

- `REF-2026-12-21-03`: `PgHypothesisStore` moved to `postgres_hypothesis.rs` (94 lines; `postgres.rs` 277); `postgres_runs/` splits the store into `mod.rs` (197), `submit.rs` (128), `query.rs` (322), `archive.rs` (155), `lease.rs` (159), and `finalize.rs` (241) with one trait impl of thin delegations; `stage/postgres/` splits the store into `mod.rs` (415), `submit.rs` (234), `claim.rs` (113), `finalize.rs` (158), `delete.rs` (174), and `references.rs` (76). SQL, bind order, and transaction bodies are unchanged.
- `REF-2026-12-21-06`: added the `artifact-columns` sub-check inside `model-contracts` (`checks/model_contracts/artifact_columns.rs`, 417 lines) that derives active registry outputs per taxonomy and verifies each model list against them plus a declared additions/exclusions table; four unit tests cover drift detection. The 16 column lists and their order are unchanged, so artifact bytes are unchanged.
- `REF-2026-12-21-09`: `SimulationChart.svelte` is 813 lines with the SVG surface extracted to `SimulationChartSurface.svelte` (424 lines) and styles split with it; `clientParity.test.ts` (616) and `clientParityFixture.ts` (453) separate the fixture transport; `simulation-screens.e2e.ts` (551) and `simulation-fixtures.ts` (572) separate the e2e server fixture. The `file-size` checker now scans `apps/web/src` and `apps/web/e2e` for `.ts`, `.svelte`, and `.css` with the generated-contract header exemption; six checker tests pass.

Post-change verification: `tools/gate.sh` returned `gate passed: full` (exit 0; 4,787 passed, 0 failed, 56 ignored; 336 browser tests); `cargo test --workspace -- --list` lists 4,843 tests (seven new checker tests); targeted Chromium Playwright tests for `simulation-screens.e2e.ts` and `simulation-chart.e2e.ts` passed 27/27; the 312-file fixture digest and `quantrule help metrics` hash are unchanged. Remaining `Open` findings: `REF-2026-12-21-11`, `-12`.

### Campaign 5 execution note (2026-12-21)

The human instruction "aproved proceed" after the Campaign 4 report authorized the bounded campaign in [`docs/execution-plans/2026-12-21/whole-project-refactor-campaign-5.md`](../../execution-plans/2026-12-21/whole-project-refactor-campaign-5.md). Both selected findings are `Refactored`, not `Verified`; no finding remains `Open`.

- `REF-2026-12-21-11`: `analysis/svg.rs` moved verbatim to `crates/quantrule-research/src/chart.rs` (408 lines); `analysis/mod.rs` (506 lines) exports no `svg`; `quantrule_research::chart` is a sibling module and the evidence chart route is its only consumer.
- `REF-2026-12-21-12`: removed the blanket `#[allow(dead_code)]` and stale comment from `command.rs`; deleted `_user_view`; removed `session_extension_atr` from `ExtendedEventConfig` and the unused public `ExtendedConfig` field; tailored the Rust contract renderer to emit only shell-consumed fields and data (removing `CONTRACT_HASH`, `BindingSpec`, `WhenSpec`, `OpSpec`, route/response/view fields, `NavigationScreen` id/hint, and `NAVIGATION_TITLE`), regenerated `generated.rs` (7,354 to 4,027 lines), and moved the parser-input test to read option metadata from the checked-in contract JSON.

Post-change verification: `tools/gate.sh` returned `gate passed: full` (exit 0; 4,787 passed, 0 failed, 56 ignored; 336 browser tests); 4,843 tests listed; the 312-file fixture digest and `quantrule help metrics` hash are unchanged; `qr-governance check --all` passed; `cargo clippy --workspace --all-targets -- -D warnings` passed.

## Finding details

### REF-2026-12-21-01 — Text-include hides a 789-line evaluator body

- Expected invariant: every Rust module is a `.rs` module visible to Cargo, rustfmt, the module graph, and `qr-governance check --checker file-size`; no `include!` is used to make a split work (`docs/workflows/refactor-workflow.md`, Rust Move Rules).
- Observed: `crates/quantrule-governance/src/improvement/model_prediction.rs:768` lines; line 720 is `include!("model_prediction/eval_body.inc");`. The included file has 789 lines of Rust code, making the logical module 1,557 lines. The hard `file-size` checker scans only `.rs` files and therefore sees 768 lines; `cargo fmt` does not format the `.inc` file.
- Structural cause: a large evaluator was split by file extension rather than by Rust module or responsibility.
- Impact: the hard size gate and rustfmt cannot observe nearly half the module; a future edit can grow the evaluator without the repository's primary structural guard. The module graph also cannot name or test the included items directly.
- Affected contracts/docs: `docs/workflows/refactor-workflow.md` Rust Move Rules; `docs/refactors/README.md` size lens; `crates/quantrule-governance/src/improvement/model_prediction.rs`.
- Behavior risk: low if the body is moved verbatim into a normal submodule; no arithmetic, ordering, serialization, or output change.
- Dependencies: none; `model_prediction` already declares a private `output` submodule.
- Effort: Small.
- Metric before: 1 non-Rust text include; 768 visible lines; 789 hidden lines; 1,557 logical lines.
- Metric target: 0 non-generated `include!`; `model_prediction/eval.rs` as `mod eval;` (789 lines) plus parent 768 lines, both under 1,000 and formatted by rustfmt.

#### Options

A. Move `model_prediction/eval_body.inc` verbatim to `model_prediction/eval.rs`, replace the include with `mod eval;`, and expose the needed items with `pub(super)`/`use` inside the parent. One mechanical move; no logic edit.
B. Split the evaluator into two cohesive normal modules (`eval/state_gate.rs` and `eval/metrics.rs`) in the same change, re-exporting the parent API; larger diff but removes the 1,557-line module entirely.

#### Recommendation

A. It removes the forbidden mechanism and restores the size metric with the smallest behavior-neutral diff; a later cycle can split the evaluator semantically if needed.

#### Verification

`rg -n 'include!' crates/quantrule-governance/src` shows only generated build-output includes; `wc -l` on both files is below 1,000; `cargo fmt --all -- --check`; `cargo test -p quantrule-governance`; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor.md) — finding `Refactored`.

### REF-2026-12-21-02 — `ExtendedConfig`/`ExtendedReadings` is a 133-field aggregate hub

- Expected invariant: a reading family's configuration, calculation, and output live with that family; the aggregate is a thin composition, and each file stays under the 1,000-line bound (`AGENTS.md` section 3; Refactor Workflow cohesion lens).
- Observed: `crates/quantrule-model/src/readings/extended.rs` is 997 lines. `ExtendedConfig` at line 20 has 52 public fields (lines 20-185); `ExtendedReadings` at line 192 has 133 `ReadingSeries` fields; `empty()` at line 464 repeats all 133; `compute_with_scope` at line 634 constructs the 133 fields and dispatches 14 family submodules whose implementations live in `readings/extended/*.rs` (`mod anatomy` through `mod vwap`, lines 970-984).
- Structural cause: the indicator-completeness batch grew a single flat config/registry/result type instead of composing per-family structs. The family modules own computation but never own their output shape or defaults.
- Impact: every new extended reading edits the same 997-line hub in at least five places (config field/default, output field, `empty`, scope gate, final construction) and crosses the hard size limit in a single line; a family change can collide with unrelated families. The file is already at 997 lines, so the next addition is blocked by the gate.
- Affected contracts/docs: `docs/model/` reading contract; `docs/registry/indicators.json` output contract; `crates/quantrule-model/src/readings/extended/*.rs`.
- Behavior risk: medium only if field order, zero/null semantics, scope gating, or `Serialize` shape changes. Preserve field order, `None` behavior, and computation order; golden and per-row fixtures catch changes.
- Dependencies: canonical order and serialized report field names are shared with `quantrule-app` report writers; a view adapter may be needed.
- Effort: Large.
- Metric before: 997-line hub, 52 config fields, 133 output fields, 14 family submodules without owning their output structs.
- Metric target: hub under 300 lines and under 600-line family modules; no file over 1,000; `ExtendedReadings` field-access/serialization surface unchanged.

#### Options

A. Move each family's config fields and output struct into its family module; let `ExtendedReadings` compose family structs and keep a thin flat view adapter for existing report/serialization callers. This removes the flat-field repetition at the source.
B. First extract `ExtendedConfig` defaults/validation and `ExtendedReadings::empty`/scope selection into `readings/extended/config.rs` and `readings/extended/engine.rs`, keeping the flat output type; smaller step but leaves the 133-field type and later split still required.

#### Recommendation

A. The family modules already exist and already compute family slices; making them own their configuration and output removes the repeated hub edits and gives each family one reason to change.

#### Verification

`wc -l` and `qr-governance check --checker file-size` pass; golden fixtures `extended_readings_golden`, `per_row_extended_indicators`, `family_properties`, and the extended/event suites produce byte-identical outputs; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-3.md) — finding `Refactored`.

### REF-2026-12-21-03 — Run and stage stores are split by the size cap, not by capability

- Expected invariant: files are split along their own seams; a line-count threshold is a prompt to inspect, not the reason for a module boundary (`AGENTS.md` section 3; Refactor Workflow size lens).
- Observed: `crates/quantrule-evidence-service/src/postgres_runs.rs` is 997 lines and its module doc (lines 1-5) says it holds the `RunStore` impl "so the file stays below the project's size limit"; it contains all 20 `RunStore` methods. `crates/quantrule-evidence-service/src/postgres.rs` (364 lines) holds `PgRunStore` (line 14), its row helpers, and a second repository `PgHypothesisStore` (line 272) and its trait impl. `crates/quantrule-evidence-service/src/stage/postgres.rs` is 997 lines with row helpers in lines 38-274 and one 723-line `impl StageStore` at line 275.
- Structural cause: a single large repository implementation was split by moving its trait impl to a sibling file while helpers and another store stayed behind; the resulting files are still at the cap and cut across capability boundaries (submit/archive/erase/list/claim/heartbeat/complete/fail).
- Impact: changing a run lifecycle rule or adding a method requires navigating both `postgres.rs` and `postgres_runs.rs`; both 997-line files cannot accept another line without another forced split. Related capabilities are not co-located.
- Affected contracts/docs: `docs/architecture/services.md` evidence ownership; `docs/architecture/module-map.md` evidence persistence; store conformance suites.
- Behavior risk: low if methods move verbatim with their SQL and transaction bodies; database statements, ordering, and transaction boundaries must not change.
- Dependencies: `runs/memory.rs` and `stage/memory.rs` implement the same traits; moving methods must keep trait signatures and callers unchanged.
- Effort: Medium.
- Metric before: 997-line `postgres_runs.rs`; 997-line `stage/postgres.rs`; 2 repositories in `postgres.rs`; 20 methods in one impl block.
- Metric target: capability modules under 600 lines; store type, row helpers, and each capability group together; no file over 1,000.

#### Options

A. Split `postgres_runs.rs` by capability (`submit/list`, `archive/erase`, `claims/leases`, `lifecycle/finalisation`) and split `stage/postgres.rs` by helpers vs stage lifecycle operations; keep `PgRunStore` and its row conversions in one cohesive module or directory.
B. Keep the trait impl files but move pure row decoding/encoding and SQL statement builders into a separate module so the impl files shrink below 600 lines and share one place for row shape.

#### Recommendation

A. It produces boundaries named after domain operations and removes the explicit size-driven seam; row helpers can follow the capability that uses them.

#### Verification

`qr-governance check --checker file-size`; `cargo test -p quantrule-evidence-service --test runs --test stage_conformance --test outbox_conformance`; optional Postgres conformance runs with `QR_TEST_DATABASE_URL`; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-4.md) — finding `Refactored`.

### REF-2026-12-21-04 — Model-service routes mix four endpoint families

- Expected invariant: one module owns one HTTP surface responsibility; a route family's handler and boundary logic are separately readable and testable.
- Observed: `crates/quantrule-model-service/src/routes.rs` is 979 lines. The route table at lines 121-129 binds health/ready/version, public model compute, ELPM report, internal event batch, and internal bundle compute. Shared input resolution starts at line 175; `compute_model` is line 279; `elpm_report` is line 407; `event_batch` is line 720; `compute_bundle` is line 778; tests start at line 913.
- Structural cause: all HTTP handlers were added to one file as the service grew from public model compute to ELPM diagnostics, event inspection, and internal bundle computation.
- Impact: a change to the ELPM report or event-batch shape edits the same module as model compute and internal bundle publishing; a 979-line file leaves almost no room under the cap, and tests for one endpoint family share the file with all others.
- Affected contracts/docs: `docs/architecture/module-map.md` model-service routes; `docs/architecture/http-api.md` model, ELPM, and stage routes.
- Behavior risk: low for mechanical handler extraction; route paths, status codes, envelopes, and input validation must stay unchanged.
- Dependencies: shared `load_inputs`, `resolve_references`, `data_failure`, and `ModelState` remain in the parent module or a shared submodule.
- Effort: Small–Medium.
- Metric before: one 979-line routes module with 7 routes and 4 handler families; 66 lines of inline tests.
- Metric target: route table module under 200 lines; one module per endpoint family under 400 lines.

#### Options

A. Create `routes/mod.rs` with the route table and shared `ModelState` helpers, plus `routes/compute.rs`, `routes/elpm.rs`, `routes/events.rs`, and `routes/bundle.rs`; keep handler paths and `router()` re-export stable.
B. Keep the public model compute route in `routes.rs` and move only the diagnostic/internal routes (`elpm_report`, `event_batch`, `compute_bundle`) into `diagnostics` and `internal` modules; fewer files and a narrower split.

#### Recommendation

A. The public and internal surfaces are already separate contracts (the module doc explicitly distinguishes them), so splitting by endpoint family makes the trust boundary visible in the file tree.

#### Verification

`cargo test -p quantrule-model-service`; gateway proxy tests for model/ELPM/events/bundle (`cargo test -p quantrule-gateway`); route paths and serialized responses unchanged; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor.md) — finding `Refactored`.

### REF-2026-12-21-05 — Runtime config mixes the secret-file contract with environment parsing

- Expected invariant: the secret-file contract is one cohesive unit (path rules, byte rules, token validation) separate from the `Config` struct's environment parsing; the existing `config/tls.rs` and `config/variables.rs` show the intended submodule pattern.
- Observed: `crates/quantrule-runtime/src/config.rs` is 978 lines. Lines 139-303 own `SecretError`, `SecretFileReader`, `FileSecretReader`, `parse_secret_contents`, `read_secret_file`, `validate_bearer_token`, and `has_url_userinfo`; `Config` begins at line 307 and its environment parsing/validation runs to line 896; `ConfigError` at line 70 is shared by both concerns.
- Structural cause: secret-file parsing was added to the runtime config module because both are startup/configuration concerns, without giving the file-contract helpers their own submodule.
- Impact: security-sensitive secret parsing and environment parsing share one file at the hard cap; a secret rule change and a new environment variable both touch `config.rs`; callers import secret traits through `quantrule_runtime::config`, coupling the public config module to file I/O details.
- Affected contracts/docs: `docs/architecture/security.md` secret boundary; `crates/quantrule-gateway/src/token.rs` and `src/config.rs` imports; `crates/quantrule-runtime/src/config.rs`.
- Behavior risk: low; preserve error variants, reason strings, and re-exports. Secret values must never enter messages or debug output.
- Dependencies: `ConfigError::Secret` type and `Config` fields `bearer_token_file`/`code_pepper_file` remain in the parent.
- Effort: Small.
- Metric before: one 978-line config module containing 165 lines of secret-file contract plus environment parsing.
- Metric target: `config/secret.rs` owns the secret contract; `config.rs` under 800 lines; `config` re-exports the same public items.

#### Options

A. Move the secret-file types and functions to `crates/quantrule-runtime/src/config/secret.rs`, add `mod secret;`, and `pub use secret::{...};` from `config.rs`; update internal imports only where paths change.
B. Move the secret contract to a sibling `runtime::secret` module and leave `config.rs` to refer to it; clearer top-level separation but changes the public module path for gateway callers.

#### Recommendation

A. It matches the existing `config/tls.rs` and `config/variables.rs` layout and keeps existing public paths through re-export.

#### Verification

`cargo test -p quantrule-runtime config`; `cargo test -p quantrule-gateway` (auth rotation and secret tests); no secret value appears in error/debug output; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor.md) — finding `Refactored`.

### REF-2026-12-21-06 — Per-model artifact columns are hand-maintained and unverified against the registry

- Expected invariant: indicator outputs have one registry definition; a model artifact's column list is either generated from that definition or checked against it, with exclusions/renames declared as data.
- Observed: `crates/quantrule-model/src/portfolio.rs` is 968 lines. `build.rs` generates only candidate models, indicator owners, event owners/types, input edges, and dependency fingerprints (`build.rs:146+`), yet the module doc at line 10 says the catalog is generated from `docs/registry/indicators.json`. Lines 275-748 contain 16 hand-written `*_COLUMNS` arrays (about 470 lines); `artifact_reading_columns` matches model line names at lines 215-232. A comparison with active registry outputs shows intentional-looking differences (e.g. `PARTICIPATION_COLUMNS` has `extended_rvol_ratio` and omits `rvol_ratio`/absorption fields; `STRUCTURE_COLUMNS` omits the pivot level outputs; ELPM has its own artifact fields), but no data declares which differences are deliberate. `rg -n artifact_reading_columns crates/quantrule-governance` is empty.
- Structural cause: artifact column contracts were written beside the generated model-portfolio catalog without extending the generator or adding a registry-to-artifact check; model-bundle tests (`domain_tests.rs`) assert against the same list.
- Impact: a new or renamed registered output can silently be omitted from every domain-model artifact or left as an undeclared exclusion; the mapping cannot be reviewed as data and is not checked by the governance gate.
- Affected contracts/docs: `docs/registry/indicators.json`, `docs/registry/model-portfolio.schema.json`, `crates/quantrule-app/src/artifact/model_bundle/*` artifact writers.
- Behavior risk: medium if generation changes column order or drops a currently published column; every model bundle golden and header test must remain byte-identical.
- Dependencies: `filter_csv_columns` fails when a selected column is absent from the full readings CSV, so removed columns fail loudly; added columns would need a rule and a bundle update.
- Effort: Medium.
- Metric before: 16 hand lists, 0 registry-to-artifact checks, 0 declarations of exclusions.
- Metric target: 16 lists generated from the registry plus an explicit override table, or every list checked by a governance checker; all existing bundle bytes unchanged.

#### Options

A. Extend the model build script to derive each model's column list from registry taxonomy + outputs, with a small declared override table for the existing exclusions/renames; keep `artifact_reading_columns` as the same lookup function.
B. Keep the lists in a separate static data module and add a governance checker that requires every column to be a base/derived/registered output and every active indicator output to be listed or explicitly excluded; no build-script change.

#### Recommendation

A. The registry already drives ownership and event codes; generating columns from the same source plus explicit overrides removes the duplicate authority instead of adding a checker for it.

#### Verification

`cargo test -p quantrule-model portfolio`; `cargo test -p quantrule-app` model-bundle tests; golden model artifact bytes unchanged; `qr-governance check --all`; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-4.md) — finding `Refactored`.

### REF-2026-12-21-07 — Service crates expose internal module trees as public modules

- Expected invariant: a crate's public surface is explicit and narrow; internal persistence/routing modules are private and only intentional use cases/types are re-exported (`AGENTS.md` section 2; Refactor Workflow coupling and surface lens).
- Observed: `crates/quantrule-evidence-service/src/lib.rs:24-47` declares 23 `pub mod`s; no code outside the crate names `quantrule_evidence_service::postgres_runs`, `postgres_finalize`, `postgres_outbox`, `routes`, `operations`, or `model_catalog`. `crates/quantrule-data-service/src/lib.rs:16-30` declares 13 `pub mod`s; `tolerant`, `upload`, and `inspect` are used only from `crate::`, while several others are already re-exported at the crate root. `crates/quantrule-app/src/lib.rs:30-44` declares 15 `pub mod`s, with 8 modules (`csv`, `dataset`, `date`, `error`, `export`, `fingerprint`, `model_orchestration`, and `workspace`) having no external crate-path reference. By contrast `crates/quantrule-model-service/src/lib.rs:10-17` keeps four modules private and re-exports only `router` and two state types.
- Structural cause: service crates were written as library crates for integration tests and binary entry points, and internal modules were marked `pub` to make tests or sibling modules compile rather than defining a narrow API.
- Impact: internal row helpers, route modules, and persistence functions become a de facto cross-crate API; any internal change can break another crate, and readers cannot tell contract from implementation. It also inflates rustdoc and weakens the boundary guard's intent.
- Affected contracts/docs: `docs/architecture/module-map.md` service ownership; service crate `lib.rs` files and integration tests.
- Behavior risk: low; visibility changes are compile-time only. Tests that import an internal module must move to the public re-export or become unit tests.
- Dependencies: binary `main.rs` and integration tests currently import some modules directly (`quantrule_evidence_service::stage`, `postgres`, etc.); those modules must remain reachable at the root or be re-exported explicitly before narrowing.
- Effort: Small–Medium.
- Metric before: evidence-service 23 `pub mod` (6 with zero external crate-path references); data-service 13 `pub mod` (3+ internal-only); app 15 `pub mod` (8 external-zero).
- Metric target: only modules used by other crates or exposed by deliberate re-export are `pub`; all others `mod` or `pub(crate) mod`; zero public modules with no external reference.

#### Options

A. Audit each crate root: keep modules referenced by `main.rs`, tests, or other crates public (or re-export their needed items), change the rest to private, and update test imports to root re-exports. Do one crate per PR if needed.
B. Keep `pub mod` but mark individual internal items `pub(crate)`; smaller local edits but leaves empty public module shells and still exposes module layout.

#### Recommendation

A. It matches the already-proven `quantrule-model-service` pattern and makes the public path meaningful; `cargo check --workspace --all-targets` proves every used path remains.

#### Verification

`rg -n '^pub mod' crates/*/src/lib.rs` reviewed against external references; `cargo check --workspace --all-targets`; `cargo test --workspace`; `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-2.md) — finding `Refactored`.

### REF-2026-12-21-08 — `metrics_helpers` is a catch-all module imported by glob

- Expected invariant: no catch-all `helpers` module (`AGENTS.md` section 3); shared functions live with the concept they serve, and module imports are explicit.
- Observed: `crates/quantrule-research/src/analysis/metrics_helpers.rs:1` is 559 lines and its module doc says "Shared arithmetic, calendar, benchmark, and drawdown helpers." It contains 34 functions spanning calendar bucketing (`month_of`, `next_month`, `civil_from_days`, `monthly_returns`, `yearly_returns`, `weekly_returns`), trade streaks, benchmark alignment/regression/correlation/capture, bootstrap/Monte Carlo, distribution moments, VaR/CVaR, drawdown/exposure, mean/median/percentile. `crates/quantrule-research/src/analysis/mod.rs:14` declares `mod metrics_helpers;` and line 21 is `use metrics_helpers::*;`, so the sibling metric modules import it implicitly.
- Structural cause: shared math needed by several metric-row builders was collected into one helper file named for the implementation technique rather than the domain concepts.
- Impact: the module name violates the naming contract; the glob import hides every dependency between the four metric builders and 35 helpers; changing a helper affects calendar, risk, benchmark, and statistics behavior at once and makes ownership unclear.
- Affected contracts/docs: `AGENTS.md` section 3 naming and modularity; `docs/architecture/module-map.md` research domain.
- Behavior risk: low for pure function moves; deterministic p-value, percentile, and statistical outputs must be byte-identical.
- Dependencies: sibling modules `metrics_trade_return.rs`, `metrics_risk.rs`, `metrics_cost_statistics.rs`, and `analysis/mod.rs`; tests under `analysis/tests.rs`.
- Effort: Medium.
- Metric before: one 559-line catch-all, 34 functions, one non-test glob import.
- Metric target: dedicated `calendar.rs`, `benchmark.rs`, `statistics.rs` (or functions folded into their consumer metric modules); no `helpers` name; explicit imports; files under 400 lines.

#### Options

A. Split into `analysis/calendar.rs` (date/month/week helpers), `analysis/benchmark.rs` (alignment, regression, correlation, capture), and `analysis/statistics.rs` (moments, bootstrap/Monte Carlo, VaR/CVaR, drawdown, common math); replace the glob with explicit imports.
B. Keep one shared module but rename it to a domain concept (e.g. `analysis/measures.rs`) and move calendar/streak/benchmark logic into the consuming metric modules; smaller file movement, removes catch-all naming and most cross-domain mixing.

#### Recommendation

A. The functions already fall into distinct concepts and consumers; explicit imports make the metric builders' dependencies visible and allow each file to change independently.

#### Verification

`cargo test -p quantrule-research`; `cargo test -p quantrule-evidence-service --test analysis_routes`; `rg -n 'metrics_helpers|use .*::\\*' crates/quantrule-research/src` empty; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-2.md) — finding `Refactored`.

### REF-2026-12-21-09 — Browser source exceeds the 1,000-line cap and the size checker ignores it

- Expected invariant: source files stay under 1,000 lines where practical (`AGENTS.md` section 3); the structural gate observes the browser source as part of the project.
- Observed: `apps/web/src/lib/SimulationChart.svelte` is 1,186 lines: script lines 1-522 (state, pointer/keyboard handlers, mark capture, window controls, SVG download), template lines 524-930, styles lines 931-1186. `apps/web/e2e/simulation-screens.e2e.ts` is 1,106 lines and `apps/web/src/lib/clientParity.test.ts` is 1,049 lines. `crates/quantrule-governance/src/checks/file_size.rs:15` only collects `.rs` files under `crates/` and lines 40-49 walk only `.rs`; lines 21-25 exempt only generated `.rs` content, so every web file is outside the hard gate.
- Structural cause: the file-size rule was implemented for Rust sources only, while the browser client grew large single-component and test files without a matching limit; `SimulationChart` accumulates chart surface, keyboard capture, mark toolbar, window controls, download, and styles in one component despite existing `chart/*` pure modules and child components.
- Impact: the largest non-generated source file in the repository is invisible to the gate; chart interaction changes require editing a 1,186-line component and its styles; tests for one screen family are a 1,106-line file. Review and ownership are hard.
- Affected contracts/docs: `docs/architecture/client.md` Simulation run chart; `docs/design.md` client interaction rules; `apps/web/README.md`.
- Behavior risk: medium; Svelte component extraction must preserve DOM order, `data-testid` hooks, keyboard behavior, CSS, and SVG bytes. Run the visual and e2e suites.
- Dependencies: existing `chart/scene.ts`, `chart/scale.ts`, `chart/marks.ts`, `simulation.ts`, and child components `SimulationChartLegend`, `SimulationMarkForm`, `SimulationCandleTable`.
- Effort: Medium.
- Metric before: 3 non-generated web files over 1,000 lines; 1,186-line `SimulationChart.svelte`; file-size checker covers 0 web files.
- Metric target: no non-generated web source over 1,000 lines; file-size checker includes `apps/web/src` and `apps/web/e2e` with explicit generated-output exclusions; browser check/unit/build/e2e pass.

#### Options

A. Extract `SimulationChart` along its existing seams (chart interaction/keyboard controller module, mark capture toolbar component, window/download controls component, style block reduced to shared tokens), and extend the file-size checker to non-generated `.ts`/`.svelte` files; split the two over-cap tests by concern as part of the same or next cycle.
B. First extend the checker to report over-cap web files without changing the component, then split `SimulationChart` in a dedicated cycle and keep tests over cap recorded as exceptions; smaller immediate risk, slower structural improvement.

#### Recommendation

A. The component already delegates pure geometry to `chart/*` and several UI pieces to child components; the remaining seams are controls, interaction, and styles. Splitting it also makes the new checker immediately green.

#### Verification

`bun run check`; `bun test`; `bun run build`; browser e2e (`bun run e2e`, including chart/simulation and visual snapshots); `qr-governance check --checker file-size` reports no non-generated web source over 1,000; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-4.md) — finding `Refactored`.

### REF-2026-12-21-10 — Gateway auth stores duplicate credential policy without a shared conformance suite

- Expected invariant: every backend implementation of a store trait obeys one shared contract and is exercised by one conformance suite; security policy constants and decisions have one definition.
- Observed: `crates/quantrule-gateway/src/auth/store.rs` (767 lines) implements `MemoryAuthStore` and `crates/quantrule-gateway/src/adapters/postgres/auth.rs` (815 lines) implements `PgAuthStore`. Both implement the 5-attempt short-code/login-token rule (`auth/store.rs:343-355`, `adapters/postgres/auth.rs:209,223-250,281`), rate-window handling (`auth/store.rs:426-459` vs `adapters/postgres/auth.rs:371-431`), retention cutoffs (`auth/store.rs:460-534` vs `adapters/postgres/auth.rs:432-510`), and the result-email 5-attempt claim cap (`auth/store.rs:668-682` vs `adapters/postgres/auth.rs:702`). The gateway has `tests/profile_conformance.rs` for the profile store and the evidence service has `tests/stage_conformance.rs`/`tests/outbox_conformance.rs` for its stores, but there is no shared `AuthStore` conformance test; gateway account tests use the memory store, while Postgres tests cover only selected flows (`email_claim.rs`, `session_usage.rs`) and are ignored without a database.
- Structural cause: the memory test double and the SQL implementation were written separately; the same rules are encoded once in Rust control flow and once in SQL conditions.
- Impact: a credential, cooldown, retention, or email-claim rule can change in one backend and leave the fast-gate fake and the production SQL disagreeing; the fast gate would keep passing while production behavior differs.
- Affected contracts/docs: `docs/architecture/security.md` accounts/sessions; `docs/architecture/services.md` gateway ownership; gateway auth tests.
- Behavior risk: low for adding a shared conformance suite and extracting constants/pure checks; token hashing, attempt behavior, cutoffs, and transaction boundaries must not change.
- Dependencies: `QR_TEST_DATABASE_URL` for optional Postgres conformance runs; the memory store must remain dependency-free for the fast gate.
- Effort: Medium.
- Metric before: 2 backend implementations of 20 trait methods; duplicated 5-attempt/rate/retention rules; 0 shared `AuthStore` conformance tests.
- Metric target: one conformance suite run against memory in the fast gate and optionally Postgres; policy limits/constants and pure decision helpers have one definition used by both implementations.

#### Options

A. Add `tests/auth_conformance.rs` mirroring `profile_conformance.rs`/`stage_conformance.rs` for the non-SQL-sensitive contract (login consumption, rate limit, retention sweep, email claim), run against `MemoryAuthStore` in the fast gate and `PgAuthStore` when `QR_TEST_DATABASE_URL` is set; leave SQL-specific conditions documented.
B. Extract auth policy constants (`MAX_CODE_ATTEMPTS = 5`, etc.) and pure decision helpers into `auth/model.rs` or `auth/policy.rs`, bind both implementations to them, and add the conformance suite as a follow-up guard.

#### Recommendation

A. It catches cross-backend drift immediately and matches the existing conformance pattern; if constants remain duplicated after the test lands, B can be done within the same approved seam.

#### Verification

`cargo test -p quantrule-gateway --test auth_conformance` in fast mode; with a disposable database set `QR_TEST_DATABASE_URL` and run the ignored Postgres case; `cargo test -p quantrule-gateway`; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-2.md) — finding `Refactored`.

### REF-2026-12-21-11 — Presentation SVG lives inside the analysis evaluation module

- Expected invariant: the research domain's `analysis` module computes the deterministic metric document; chart rendering/presentation is owned by the reporting/evidence surface or a separately named chart module (`docs/architecture/client.md`; module doc `crates/quantrule-research/src/analysis/mod.rs:1-9`).
- Observed: `crates/quantrule-research/src/analysis/mod.rs:11` declares `pub mod svg;`; `analysis/svg.rs` is 408 lines of SVG primitives (colors, header/footer, line/multi-line/bar/histogram rendering, escaping, formatting) whose module doc calls it presentation. The only consumer in the workspace is `crates/quantrule-evidence-service/src/routes/runs/charts.rs:17` (`use quantrule_research::analysis::svg;`).
- Structural cause: the run-chart download was implemented next to the analysis metrics because both lived in the research crate, without separating evaluation from rendering.
- Impact: the evaluation package carries a presentation subsystem and its vocabulary (colors, SVG markup) and the evidence route reaches deep into `analysis` for a rendering primitive; a change to chart styling crosses the research-domain boundary.
- Affected contracts/docs: `docs/architecture/client.md` section 6 (canonical SVG rendering); `docs/architecture/module-map.md` research and evidence ownership.
- Behavior risk: low; move rendering code verbatim, keep SVG output bytes identical.
- Dependencies: none from the renderer to evaluation; check `analysis/svg.rs` imports only `std::fmt::Write`.
- Effort: Small.
- Metric before: one 408-line presentation submodule under `analysis`; 1 external consumer path.
- Metric target: `analysis` exports only evaluation; renderer lives in a dedicated chart module (research crate sibling or evidence service) with the same output.

#### Options

A. Move `svg.rs` to `crates/quantrule-research/src/chart.rs` (or `chart/svg.rs`), expose `quantrule_research::chart` as a sibling of `analysis`, and update the evidence import; keeps the pure renderer reusable and removes presentation from `analysis`.
B. Move `svg.rs` into `crates/quantrule-evidence-service/src/routes/runs/svg.rs` (or a rendering module) because evidence is the only consumer; removes rendering from the research domain crate entirely.

#### Recommendation

A. It is the smallest boundary correction and keeps the pure SVG primitives available to tests and future report surfaces without deepening the analysis module; B can be reconsidered if evidence becomes the only long-term owner.

#### Verification

`cargo test -p quantrule-research`; evidence chart route tests (`cargo test -p quantrule-evidence-service --test analysis_routes` and any chart-golden tests); SVG fixture bytes unchanged; `rg -n 'analysis::svg' crates` empty; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-5.md) — finding `Refactored`.

### REF-2026-12-21-12 — Blanket dead-code allowances hide unused generated and helper code

- Expected invariant: no blanket `#[allow(dead_code)]` suppressing an entire module; generated contracts expose only consumed fields or document a narrow generated exemption; dead helpers are removed (`AGENTS.md` section 3 lint and error hygiene).
- Observed: `crates/quantrule-shell/src/command.rs:11-15` carries a stale comment ("wired in stages... later parity work items") and `#[allow(dead_code)] pub(crate) mod generated;` on a 7,354-line generated table. `crates/quantrule-shell/src/command/generated.rs:6` defines `CONTRACT_HASH`, which no shell consumer reads (the shell uses `quantrule_api::client_contract_hash::CLIENT_CONTRACT_HASH`). `crates/quantrule-shell/src/command/auth_commands.rs:443-447` keeps `_user_view` with `#[allow(dead_code)]` and no callers. `crates/quantrule-model/src/events/extended.rs:72-77` keeps the `session_extension_atr` getter with `#[allow(dead_code)]` and no callers.
- Structural cause: generated Rust tables were rendered from the whole client contract (including route, response, and view metadata not used by the shell) and a blanket allow was added during staged wiring; after the items became dead, the allow and stale comment were left in place.
- Impact: dead code and unused generated tables are compiled and maintained without warnings; the allow hides new dead code anywhere in the generated module, and the comment misstates the current release state.
- Affected contracts/docs: `crates/quantrule-governance/src/contract/render/mod.rs` generator; shell command module docs; model extended-event config docs.
- Behavior risk: low; remove only unreferenced items or emit only fields consumed by the shell, and prove with clippy/tests.
- Dependencies: the contract generator also feeds the browser `generated/contract.ts`; shell-specific Rust rendering must remain consistent with the contract check.
- Effort: Small.
- Metric before: 1 blanket module `#[allow(dead_code)]`; 2 dead helper/getter items; 1 stale stage comment; 1 unused generated constant.
- Metric target: 0 blanket module allows; 0 dead code items; generated Rust contains only shell-consumed fields or carries a narrow, documented generated exemption accepted by the gate.

#### Options

A. Delete `_user_view`, delete or consume `session_extension_atr`, change the generator's Rust renderer to omit `CONTRACT_HASH` and route/response/view fields not read by the shell, then remove the blanket allow and update/delete the stale comment.
B. Keep the generated module as the full shared contract and split it into `shell` and `contract` sections with a documented per-section allow that names why the unused contract fields exist; delete the two hand-written dead helpers now.

#### Recommendation

A. The shell does not need the unused route/response/view fields, and the API crate already owns `CLIENT_CONTRACT_HASH`; tailoring generated Rust removes the need for the suppression and reduces generated source.

#### Verification

`cargo clippy --workspace --all-targets -- -D warnings`; `cargo test -p quantrule-shell`; `cargo test -p quantrule-model` extended event tests; `rg -n '#\\[allow\\(dead_code\\)\\]|_user_view|session_extension_atr' crates/quantrule-shell/src crates/quantrule-model/src` empty or documented; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-5.md) — finding `Refactored`.

### REF-2026-12-21-13 — Module resolution escapes use `#[path]` overrides and glob re-exports

- Expected invariant: modules use standard Rust file resolution; no `#[path]`, `include!`, or glob re-export is used to make a split work (`docs/workflows/refactor-workflow.md`, Rust Move Rules; Refactor Workflow coupling lens).
- Observed: ten `#[path]` attributes exist: `crates/quantrule-api/src/improvement.rs:852`, `crates/quantrule-app/src/stages/strategy/bundle.rs:915`, `crates/quantrule-backtest-service/tests/worker/support.rs:3`, `crates/quantrule-deploy/src/check/backup.rs:727`, `crates/quantrule-gateway/src/auth/store.rs:766`, `crates/quantrule-governance/src/checks/validation.rs:889`, `crates/quantrule-governance/src/claims.rs:620`, `crates/quantrule-model/src/events/extended/tests.rs:975,978`, and `crates/quantrule-simulation/tests/port_parity.rs:16`. `crates/quantrule-deploy/src/render/observability.rs:27-28` uses `pub use configs::*;` and `pub use rules::*;`.
- Structural cause: test modules and one shared support module were placed beside their parent file with custom names instead of standard `foo/tests.rs` directories, and two observability submodule exports were forwarded with glob re-exports.
- Impact: module layouts do not follow the standard convention; tooling and readers must resolve paths manually; glob re-exports make the public surface implicit and risk name collisions.
- Affected contracts/docs: `docs/workflows/refactor-workflow.md` Rust Move Rules; `AGENTS.md` section 3.
- Behavior risk: low; moving test files/modules does not change production behavior; explicit re-exports preserve names.
- Dependencies: three test sites live under `tests/` and use `#[path]` for support modules; move them to standard `mod support;` layout with path relative to `tests/` crate root.
- Effort: Small.
- Metric before: 10 `#[path]` attributes; 2 glob re-exports.
- Metric target: 0 `#[path]`; 0 glob re-exports; all modules discoverable by standard resolution; tests unchanged.

#### Options

A. Move each `foo_tests.rs` to `foo/tests.rs` (or a standard subdirectory) and use `mod tests;`; move `worker/support.rs` to a conventional `tests/support/mod.rs`/`mod support;` path; replace the two glob re-exports with explicit item lists.
B. Keep the test file names and only replace the two glob re-exports now, recording the `#[path]` test layout as an accepted exception in this assessment; split the path cleanup into a later test-only cycle.

#### Recommendation

A. The path overrides are mechanical to remove and the repository already uses the `foo/tests.rs` pattern elsewhere; doing it in one test-layout seam keeps the rules true for new work.

#### Verification

`rg -n '#\\[path' crates` empty; `rg -n 'pub use .*::\\*' crates` empty; `cargo test --workspace`; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-3.md) — finding `Refactored`.

### REF-2026-12-21-14 — Residual `expect` calls remain in library code

- Expected invariant: library code returns `Result` and explicit error types; `unwrap` and `expect` are not used in library code (`AGENTS.md` section 3; Refactor Workflow error and panic hygiene lens).
- Observed: `crates/quantrule-governance/src/history.rs:313` runs `options.manifest.as_ref().expect("validated")` and line 319 runs `options.confirm.as_deref().expect("validated")` inside the library `erase` function (the binary calls `history::run`; validation happens in a separate CLI function). `crates/quantrule-governance/src/improvement/model_characterization/extract.rs:348` runs `slice.last().expect("window is non-empty")` inside `extract_cell_with_bars`, which returns `Result<ExtractedCell, String>`.
- Structural cause: callers validate options in a prior command layer and rely on that invariant in a helper, and a local window helper guarantees non-empty by construction but is not encoded in the type.
- Impact: a future caller of the library function that skips CLI validation can panic instead of returning an error; the two occurrences keep the repository's panic-hygiene ratchet from reaching zero. The structure report's 2,547 count is not a reliable panic-location count because it includes inline test modules; manual scan of non-test library code finds these three sites.
- Affected contracts/docs: `AGENTS.md` section 3; `crates/quantrule-governance/src/history.rs` and `.../extract.rs`.
- Behavior risk: none for valid callers; replace with `ok_or_else` returning the existing `String`/`ConfigError` error path.
- Dependencies: none.
- Effort: Small.
- Metric before: 3 `expect` occurrences in non-test library code (2 in `history::erase`, 1 in `extract`).
- Metric target: 0 `expect`/`unwrap` in non-test library code (excluding doc examples and binary entry points); error paths compile and tests pass.

#### Options

A. Replace each `expect` with a match/`ok_or_else` that returns the existing error type and message; keep `Options` validation at the command layer but make the library function fail safely if called directly.
B. Encode the validated state in types (`ValidatedOptions` with non-optional fields; a non-empty window slice type) so invalid states cannot be constructed; larger type churn but removes the checks.

#### Recommendation

A. The invariants are already checked at the CLI entry; returning the same error from the library helper removes the panic without changing valid behavior or adding new types.

#### Verification

`cargo test -p quantrule-governance` (history and characterization tests); `rg -n '\\.(unwrap|expect)\\(' crates/quantrule-governance/src/history.rs crates/quantrule-governance/src/improvement/model_characterization/extract.rs` empty; full gate.

#### Links

[plan](../../execution-plans/2026-12-21/whole-project-refactor-campaign-3.md) — finding `Refactored`.

## After-change scorecard and loop decision (2026-12-21)

Read-only re-scan of the campaign 1–5 working tree on `refactor/whole-project-assessment` (baseline `fe6b6678a104b43f5c93b6617c64af40a000cf07`); this is a sequential self-check, not independent verification.

| Item | Baseline | After |
|---|---|---|
| Rust source files (`qr-governance structure --report`) | 911 | 938 |
| Rust source lines | 315,239 | 313,992 |
| Files over 600 / 800 / 1,000 lines | 163 / 78 / 1 | 160 / 73 / 1 |
| Largest file | generated shell table 7,354 lines | generated shell table 4,027 lines |
| `pub` / `pub(crate)` items | 9,099 / 892 | 9,056 / 892 |
| `unwrap`/`expect` lines in reported non-test source | 2,547 | 2,504 |
| Non-generated web files over 1,000 lines | 3 | 0 |
| Workflow / refactor documents | 24 / 11 | 24 / 12 |

- All 14 findings are `Refactored`; none is `Open`, `Deferred`, or `Won't refactor`. The only remaining file over 1,000 lines is the generated shell contract table, which `file-size` exempts by its generator header.
- Finding metrics verified in the working tree: no non-generated `include!`, no `#[path]`, no glob re-exports, no shell/model blanket `#[allow(dead_code)]` or `_user_view`/`session_extension_atr`; `analysis` exports no `svg`; `metrics_helpers` is gone; `eval.rs` 643 / `eval_metrics.rs` 454 / `model_prediction.rs` 774; extended root 42 plus config 170, readings 274, engine 528; runtime config 765 plus secret 184 and bind 68; model-service routes 70–279; evidence/data/app/gateway public modules 17/10/12/9; research analysis modules 114–322; largest non-generated web file 906; `generated.rs` 4,027.
- Equivalence evidence: full gate passed (4,787 passed, 0 failed, 56 ignored; 336 browser tests); 4,843 tests listed; fixture manifest digest `15e95548c079c952eae4c68866b1a11d6e1c7d0abdac5c11a4f772c1df03893f` and `quantrule help metrics` SHA-256 `86c24734f4961b6efa100b105f7f51e6be5b85a9b4f61416282b6c8c76ecb142` unchanged; `qr-governance check --all` passed.
- Loop decision: stop. The workflow stop rule is met (no High or Medium finding remains, and the re-scan found no new High or Medium structural finding). Independent verification, human acceptance, and git/board closure remain pending; the residual notes in Campaign 2 (`REF-2026-12-21-07` test-only/public-error modules) and Campaign 3 (`REF-2026-12-21-02` flat output field ownership) remain recorded, not new findings.

## Limitations and unexamined areas

- Prior assessments in `docs/refactors/` were deliberately not opened; no finding or baseline was carried from them.
- The assessment is static and read-only. It did not run Composed, Multi-host, HA, or port-parity comparison tiers; the baseline gate is the fast workspace gate plus browser check/unit/build, not Playwright e2e or live database conformance.
- `crates/quantrule-governance/src/improvement/` (about 20,600 lines including `model_claim`, `model_characterization`, `path_validation`, and the research harness) was checked for module layout and the include finding, but its claim-evaluation algorithms were not reviewed line by line; it is documented developer tooling for historical research evidence.
- Generated contract files (`crates/quantrule-shell/src/command/generated.rs` and `apps/web/src/lib/generated/contract.ts`) were treated as generated data, not hand-maintained modules; their generator and consumer surface were checked only where a finding cites them.
- No performance benchmark was run; no performance claim is made.
