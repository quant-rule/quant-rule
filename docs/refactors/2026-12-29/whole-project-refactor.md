# Whole-Project Refactor Assessment — 2026-12-29

- Date: 2026-12-29 (UTC)
- Scope: whole repository — crates, `apps/web`, `deploy`, `tools`, `docs`
- Baseline commit: `419dca46f037f58a84c6547aedda3cf0b9ee30e2` (`main`)
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Format: [Refactor Assessment Format](../README.md)
- Status: `REF-2026-12-29-01` and `-02` are `Verified` after merged PRs #1858 and #1859; other findings `Triaged`
- Prior assessments: deliberately not consulted (`DO NOT LOOK OLD ONES` instruction)

## Baseline

| Item | Content |
|---|---|
| Commit | `419dca46f037f58a84c6547aedda3cf0b9ee30e2` (`Merge pull request #1855 from quant-rule/fix/audit-model-identity-2026-12-29`) |
| Toolchain | `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)` |
| Test inventory | `CARGO_TARGET_DIR=$PWD/target/gate cargo test --workspace -- --list 2>/dev/null \| grep -c ': test$'` → `5335` |
| Golden fixtures | 307 tracked files under `crates/*/tests/fixtures/`, `docs/port-parity/`, and `docs/registry/model-golden-lock.json`; `sort \| xargs sha256sum \| sha256sum` → `571f2bd1891be047ad21b6cbaef7a660957fb89bd796b42171937678abde9b5e` |
| Representative output | `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-shell --bin quantrule -- help \| sha256sum` → `a85adc1ae80c475919c9ff46ae5cc93353adb4176acd7d939356721ec3376aba` |
| Gates | `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-governance -- check --all` → `governance check ok`; `tools/gate.sh` → `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule/target/gate` (exit 0; cargo test results 247 binaries/runs, 0 failed; Bun 387 passed; tooling checks ok) |
| Scorecard | Structural report above; see table below |

### Before-change scorecard

| Metric | Observed | Source |
|---|---:|---|
| Rust source files in `crates/*/src` | 991 | `qr-governance structure --report` |
| Rust source lines in `crates/*/src` | 340065 | `qr-governance structure --report` |
| All tracked Rust files / lines | 1289 / 430176 | `find crates -name '*.rs' \| wc -l`, `find crates -name '*.rs' \| xargs wc -l` |
| Workspace crates | 20 | `Cargo.toml` |
| `crates/*/src` Rust files over 600 / 800 / 1,000 lines | 178 / 79 / 1 | `qr-governance structure --report` |
| Rust, web, and shell files: over 800 / at least 900 / at least 950 lines | 101 / 43 / 24 | `find … \| xargs wc -l` (excluding generated files and ignored `deploy/v3/evidence`) |
| `pub` / `pub(crate)` items | 9176 / 997 | `qr-governance structure --report` |
| Non-test `unwrap`/`expect` lines | 0 | `qr-governance structure --report` |
| Integration test files under `crates/*/tests` / lines | 304 / 92645 | `find crates -path '*/tests/*' -name '*.rs'` |
| Hand-maintained browser source lines | 51144 | `find apps/web/src -type f \( -name '*.ts' -o -name '*.svelte' -o -name '*.css' \)` excluding `generated/` |
| Shell files under `deploy/` and `tools/` / lines | 61 / 14778 | `find deploy tools -name '*.sh'` |
| Workflow documents / refactor documents | 24 / 13 | `qr-governance structure --report` (before this file) |

## Findings

| ID | Impact | Area | Finding | Evidence | Principle | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| REF-2026-12-29-01 | High | layout | Evidence in-memory stage store sits at the 1,000-line hard limit while its Postgres sibling is split by seam | `wc -l crates/quantrule-evidence-service/src/stage/memory.rs` → 1000; `impl StageStore` at line 199 and `impl StageOutbox` at line 811; `stage/postgres/{mod,submit,claim,finalize,delete,references}.rs` exist; `stage/memory/` holds only `tests.rs` | atomicity / readability | A / B / C | A | Split-serving tests + full gate; file-size check; test count | Verified | [plan](../../execution-plans/2026-12-29/whole-project-refactor.md) · [issue #1856](https://github.com/quant-rule/quant-rule/issues/1856) · [PR #1858](https://github.com/quant-rule/quant-rule/pull/1858) |
| REF-2026-12-29-02 | Medium | layout | Evidence stage submission is one 410-line inline workflow in an 895-line route module | `routes/stages.rs:206 submit_stage` ends at line 615; file 895 lines; `routes/documents.rs` 889; `runs/memory.rs` 940 | cohesion / readability | A / B / C | A | Evidence route tests; full gate; test count | Verified | [plan](../../execution-plans/2026-12-29/whole-project-refactor.md) · [issue #1857](https://github.com/quant-rule/quant-rule/issues/1857) · [PR #1859](https://github.com/quant-rule/quant-rule/pull/1859) |
| REF-2026-12-29-03 | Medium | layout | Governance check and verification rule tables concentrate in near-limit files and monolithic functions | `verification/evidence/events.rs:3 row_event_tests` 645 lines (file 999); `checks/validation.rs:114 check` 654 lines; `checks/registry.rs:170 validate` 512 lines; `checks/structure.rs` 990; `improvement/path_validation/model.rs` 991; `improvement/model_characterization/v2/protocol.rs` 991 | cohesion / atomicity | A / B / C | A | Governance checker tests; `check --all`; full gate | Triaged | — |
| REF-2026-12-29-04 | Low | layout | Governance improvement statistical helpers are duplicated across modules | `improvement/model_claim/stats.rs:407`, `improvement/model_characterization.rs:189`, `improvement/model_path.rs:348` define `mean`; `model_path.rs:356` defines `median`; optional variants at `path_validation/model.rs:657` and `model_prediction/eval_metrics.rs:236`; `feasibility.rs:550` and `research/eval.rs:156` both define `percentile` | duplication | A / B / C | A | Governance unit tests; full gate; exact output equivalence | Triaged | — |
| REF-2026-12-29-05 | Medium | model | Model extended detector and reading routines are monolithic, with several files over 800 lines | `events/extended/signals.rs:24 compute` 691 lines; `readings/extended/domain_extra.rs:79 compute` 512; `events/extended/profile.rs:135 profile_events` 431; `timeframe/scoped.rs:35 compute` 419; `readings/extended/engine.rs:267 compute_with_scope_convention` 410; `events/extended/domain_events.rs:19 compute` 355; `events/extended/fibonacci.rs:26 fibonacci_events` 326; `timeframe.rs` 925, `report/flat.rs` 880, `sessions.rs` 854, `elpm.rs` 847, `portfolio.rs` 852 | cohesion / testability | A / B / C | A | Golden fixture hashes unchanged; causality/determinism tests; model suite; full gate | Triaged | — |
| REF-2026-12-29-06 | Medium | shell | Shell dispatcher, parser, and command types carry monolithic functions and near-limit files | `command/dispatch/mod.rs:127 run` 541 lines with 116 `Command::` arms; `command/parse/simulation.rs:9 parse_simulation` 333 lines; `command/types.rs` 868; `output/run.rs` 913; generated `command/generated.rs` 4404 is exempt | cohesion / readability | A / B / C | A | Shell command output byte-identical; help-surface and command-count checkers; full gate | Triaged | — |
| REF-2026-12-29-07 | Medium | layout | Browser panels, stores, and parity tests exceed the 600-line scan trigger | `App.svelte` 773 (script 1–288, style 508–773); `AccountPanel.svelte` 659; `ResearchPanel.svelte` 641; `SimulationChart.svelte` 614; `RunsPanel.svelte` 612; `DatasetsPanel.svelte` 602; `simulation.ts` 791; `types.ts` 750; `clientParity.test.ts` 703; `stages.svelte.ts` 601; `app.css` 636; `chart/scene.ts` 610 | cohesion / readability | A / B / C | A | `bun run check`, `bun test`, `bun run build`, web percentile/e2e tier, client-parity check, full gate | Triaged | — |
| REF-2026-12-29-08 | Medium | tools | Deploy validation, rendering, and inspection concentrate long functions in near-limit modules | `validate/secrets.rs:258 validate_values` 318 lines (file 986); `validate/v3.rs` 994; `render/bootstrap.rs:55 bootstrap_script` 455; `render/infra.rs:212 host_units` 360; `render/observability/rules.rs:10 alert_rules` 345; `render/observability/configs.rs:12 prometheus_config` 288; `check/remote.rs` 968; `render/swarm.rs` 906; `check/minio.rs` 895 | cohesion / readability | A / B / C | A | Render fixture hashes unchanged; deploy unit/integration tests; `check --all`; full gate | Triaged | — |
| REF-2026-12-29-09 | Medium | layout | Service adapter and application modules cluster in the 741–997-line band | Gateway `auth/store.rs` 909, `auth/routes.rs` 911, `adapters/postgres/auth.rs` 936, `auth/mailer.rs` 741; data `catalog.rs` 968; runtime `client.rs` 959; simulation `research.rs` 968, `postgres.rs` 944; app `stages/strategy/bundle.rs` 939, `artifact/model_bundle/artifacts.rs` 994, `model_bundle/bundle.rs` 858; document `layout.rs` 902; test module `artifact/model_bundle/domain_tests.rs` 997 | atomicity / readability | A / B / C | A | Per-crate tests, golden fixture hashes, file-size check, full gate | Triaged | — |
| REF-2026-12-29-10 | Medium | tests | Integration and module test files concentrate near the hard limit | 304 files / 92645 lines under `crates/*/tests`; 22 files ≥800, 8 ≥900, 4 ≥950: `evidence-service/tests/runs.rs` 994, `simulation-service/tests/simulation.rs` 986, `model/src/events/extended/tests/profile_fib_extended.rs` 966, `model/tests/per_row_extended_indicators.rs` 950; 900–949: `backtest-service/tests/worker/portfolio_stage.rs` 941, `gateway/tests/document_email.rs` 923, `deploy/tests/remote_cli.rs` 905, `evidence-service/tests/research_routes.rs` 903; also `app/src/artifact/model_bundle/domain_tests.rs` 997 | testability / readability | A / B / C | A | Test inventory unchanged (5335); `cargo test --workspace`; file-size check; full gate | Triaged | — |
| REF-2026-12-29-11 | Low | tools | Operational shell scripts over 600 lines mix orchestration phases | `deploy/v3/test.sh` 898; `tools/stateful.sh` 771; `deploy/v3/minio-failover.sh` 614; next largest `tools/queue-definitions.sh` 585, `tools/release.sh` 564, `tools/verify.sh` 549 | readability / cohesion | A / B / C | A | `bash -n`, preview modes, `tools/tooling-checks.sh`, `bash tools/test_verify.sh` | Triaged | — |
| REF-2026-12-29-12 | Low | docs | Governance crate documentation understates its actual module scope | `crates/quantrule-governance/src/lib.rs:1–8` and `docs/architecture/module-map.md:50` name checks/verification/historical evidence, while `src/improvement` has 58 files / 24723 lines and `src/research` has 11 files / 2890 lines; `main.rs` exposes `improvement` and `research` commands | readability / boundary | A / B / C | A | `qr-governance check --all`; doc-length/links; full gate | Triaged | — |
| REF-2026-12-29-13 | Low | layout | Browser payload types are a hand-maintained 750-line mirror of the Rust API | `apps/web/src/lib/types.ts` 750 lines; `apps/web/src/lib/generated/contract.ts` 7163 lines is generated only for commands/views (`quantrule-governance/src/contract/render/ts.rs:191`); no governance check references `types.ts` | coupling / duplication | A / B / C | B | `bun run check`, `bun test`, client-parity/conformance checks, full gate | Triaged | — |

## Finding details

### REF-2026-12-29-01 — Evidence stage memory store at the hard line limit

- Expected invariant: a cohesive store implementation stays below the 1,000-line hard cap, with its seams matching its sibling implementations.
- Observed: `crates/quantrule-evidence-service/src/stage/memory.rs` is exactly 1000 lines (`wc -l`). It holds both `impl StageStore for MemoryStages` starting at line 199 and `impl StageOutbox for MemoryStages` starting at line 811, plus lease, notification, artifact-reference, and reconciliation helpers. The Postgres store is already split into `stage/postgres/{mod,submit,claim,finalize,delete,references}.rs` (six files, total 1283 lines); the memory directory has only `tests.rs` (334 lines). `qr-governance check --checker file-size` passes at exactly 1000 lines, so any added line fails the hard gate.
- Structural cause: the in-memory backend was developed as one file while the Postgres backend was decomposed by operation seam; shared state-machine validation lives in `stage/store.rs`, but the memory backend still carries all state transitions, outbox, and artifact references in one module.
- Impact: any change to the test double or local-development stage store requires a split before it can merge; the asymmetry makes parity review harder.
- Affected contracts/docs: `docs/architecture/module-map.md` (evidence-service stage layout); no product contract change.
- Behavior risk: low if this is a pure move with visibility restricted to `pub(super)`/`pub(crate)`; every state transition must retain its exact error strings and ordering.
- Dependencies: none.
- Effort: S–M (one mechanical split with existing tests).
- Metric before: 1000-line file; 2 trait impls in one file.
- Metric target: no file in `stage/memory/` over 600 lines; `mod.rs` re-exports `MemoryStages` with unchanged API.
- Options:
  A. Split `stage/memory.rs` into `stage/memory/{mod,state,store,outbox,artifacts}.rs` mirroring the Postgres operation seams; move `MemoryState`/lease helpers into `state.rs`, trait impls into `store.rs`/`outbox.rs`, artifact-reference helpers into `artifacts.rs`.
  B. Extract only the `StageOutbox` impl and artifact-reference block (roughly lines 662–1000) into sibling modules, leaving the state machine in `memory.rs` (~660 lines).
  C. Leave as is and require every future edit to remove an equal number of lines; not recommended because it blocks normal change.
- Recommendation: A. Mirror the existing Postgres seams so a parity change lands in the same named module on both backends.
- Verification: `wc -l` every new file; `cargo test -p quantrule-evidence-service`; `qr-governance check --checker file-size`; `tools/gate.sh`; test inventory remains 5335; representative output hash unchanged.
- Links: [issue #1856](https://github.com/quant-rule/quant-rule/issues/1856), [plan](../../execution-plans/2026-12-29/whole-project-refactor.md), [PR #1858](https://github.com/quant-rule/quant-rule/pull/1858), [verification pass](#limitations-and-unexamined-areas)

### REF-2026-12-29-02 — Evidence stage submission is a 410-line inline workflow

- Expected invariant: one route handler composes small named steps; the route module stays under the 600-line scan trigger.
- Observed: `crates/quantrule-evidence-service/src/routes/stages.rs:206 submit_stage` spans lines 206–615 (410 lines) and combines JSON rejection mapping, kind/data-version resolution, data-service calls, provenance checks, stage identity derivation, release handling, store creation, and queue publication. The file is 895 lines; sibling `routes/documents.rs` is 889 lines and `runs/memory.rs` is 940 lines.
- Structural cause: the route handler grew by appending validation and publication steps inline instead of naming each use-case step as a private function or a sibling module.
- Impact: the submission contract is hard to review; changing one validation step requires reading the whole handler; the file has little room before the hard cap.
- Affected contracts/docs: `docs/architecture/stage-surface.md`, `docs/architecture/control-plane.md`; API behavior must remain identical.
- Behavior risk: medium for ordering of validation failures and error messages; extract without reordering checks.
- Dependencies: none.
- Effort: M.
- Metric before: `submit_stage` 410 lines; `routes/stages.rs` 895 lines.
- Metric target: handler under 150 lines; `routes/stages.rs` (or `routes/stages/`) under 600 lines per file.
- Options:
  A. Split into `routes/stages/{submit,provenance,artifacts,list}.rs` (or private submodules) with `submit_stage` composing named steps; keep all existing error codes and validation order.
  B. Extract private functions inside `routes/stages.rs` for dataset validation, provenance resolution, identity derivation, and queue publication, without moving files.
  C. Leave; document why one handler must read top-to-bottom.
- Recommendation: A, using B's helper boundaries first if the diff budget is tight.
- Verification: existing stage route unit/integration tests; full `cargo test --workspace`; test count 5335; `tools/gate.sh`.
- Links: [issue #1857](https://github.com/quant-rule/quant-rule/issues/1857), [plan](../../execution-plans/2026-12-29/whole-project-refactor.md), [PR #1859](https://github.com/quant-rule/quant-rule/pull/1859), [verification pass](#limitations-and-unexamined-areas)

### REF-2026-12-29-03 — Governance rule tables and monolithic checker functions near the hard cap

- Expected invariant: each checker/evidence rule table is split by domain seam, each function is readable in one pass, and hand-maintained files stay below the hard limit with room for change.
- Observed: `crates/quantrule-governance/src/verification/evidence/events.rs` is 999 lines; its first match arm function `row_event_tests` starts at line 3 and occupies 645 lines before the next function at line 649. `checks/validation.rs:114 check` runs 654 lines before `load` at line 769. `checks/registry.rs:170 validate` runs 512 lines before `check_codes` at line 682. `checks/structure.rs` is 990 lines with inline tests starting at line 852. `improvement/path_validation/model.rs` and `improvement/model_characterization/v2/protocol.rs` are 991 lines each. Adding one map entry or rule branch can exceed the 1,000-line hard cap.
- Structural cause: accumulated static evidence tables and a "validate everything in one function" style; tests were kept inline in `structure.rs` even though sibling checkers use `tests.rs`.
- Impact: governance changes are expensive to review and near the gate limit; risk of copy-paste mismatch between evidence maps and tests grows with table size.
- Affected contracts/docs: `docs/workflows/refactor-workflow.md` verification evidence; `docs/architecture/module-map.md` governance scope; no runtime behavior.
- Behavior risk: low (pure repository checks), provided diagnostics/messages/order remain byte-identical.
- Dependencies: none.
- Effort: M.
- Metric before: 999-line evidence map; `row_event_tests` 645 lines; `check` 654 lines; `validate` 512 lines.
- Metric target: each hand-maintained governance module under 600 lines; each function under 150 lines; inline tests moved to sibling `tests.rs`.
- Options:
  A. Split `verification/evidence/events.rs` by event/indicator family (for example `evidence/events/{signals,divergence,levels,indicators}.rs`) and split `validation.rs`/`registry.rs` validation functions into named rule-group helpers; move `structure.rs` tests to `structure/tests.rs`.
  B. Keep files but extract each rule group into private functions in the same module and move tests out; smaller diff, leaves large match tables in place.
  C. Leave; freeze the tables and require deletions for new entries.
- Recommendation: A for the evidence map and checker functions in separate cycles, B only as an interim step.
- Verification: governance checker unit tests; `qr-governance check --all` returns `governance check ok`; full `tools/gate.sh`; no test count decrease; diagnostic text unchanged.
- Links: none yet.

### REF-2026-12-29-04 — Duplicated improvement statistics helpers

- Expected invariant: a single cohesive statistical helper module owns one definition per operation; no module re-implements mean/median/percentile with drifted edge-case behavior.
- Observed: within `crates/quantrule-governance/src/improvement`, `mean` is defined at `model_claim/stats.rs:407`, `model_characterization.rs:189`, and `model_path.rs:348`; `median` at `model_path.rs:356`; optional variants `mean_valid` at `path_validation/model.rs:657` and `mean_optional` at `model_prediction/eval_metrics.rs:236`; `percentile` at `feasibility.rs:550` and `research/eval.rs:156`. The definitions are not all identical in input handling (slice vs optional values vs validated result).
- Structural cause: evaluator modules were added independently without a shared improvement statistics module; cross-crate sharing with `quantrule-research` is intentionally limited by dependency direction.
- Impact: a future fix to an empty-input or non-finite rule can silently apply to only one evaluator.
- Affected contracts/docs: governance developer tooling only; research/improvement evaluator outputs must stay byte-identical.
- Behavior risk: low if helpers are consolidated with per-variant tests; risk is semantic drift if variants are merged blindly.
- Dependencies: none within governance; do not make governance depend on an engine or service crate.
- Effort: S.
- Metric before: 6 mean/median implementations across 5 improvement files plus 2 percentile helpers.
- Metric target: one cohesive `improvement/stats.rs` (or explicit named helpers in one module) with unit tests for empty, odd/even median, optional values, and non-finite handling; one percentile helper shared by `feasibility` and `research/eval` if semantics match.
- Options:
  A. Create one cohesive `improvement/stats.rs` with `mean`, `mean_optional`, `median`, and `percentile_validated`; preserve each caller's exact edge behavior and add characterization tests before deleting private copies.
  B. Deduplicate only the full-slice `mean`/`median` helpers that are identical; leave optional/percentile variants documented.
  C. Leave and document that governance evaluators intentionally keep local copies.
- Recommendation: A, with tests added first so behavior equivalence is proven.
- Verification: `cargo test -p quantrule-governance`; exact outputs for existing evaluator fixtures; full `tools/gate.sh`.
- Links: none yet.

### REF-2026-12-29-05 — Model extended detector and reading routines are monolithic

- Expected invariant: each event family or reading family is a named, testable function; a change to one rule does not require reading a 400–700-line loop.
- Observed: `crates/quantrule-model/src/events/extended/signals.rs:24 compute` is 691 lines; `readings/extended/domain_extra.rs:79 compute` is 512 lines; `events/extended/profile.rs:135 profile_events` is 431 lines; `timeframe/scoped.rs:35 compute` is 419 lines; `readings/extended/engine.rs:267 compute_with_scope_convention` is 410 lines; `events/extended/domain_events.rs:19 compute` is 355 lines; `events/extended/fibonacci.rs:26 fibonacci_events` is 326 lines. The model also has `timeframe.rs` 925, `report/flat.rs` 880, `sessions.rs` 854, `elpm.rs` 847, and `portfolio.rs` 852 lines.
- Structural cause: each extended family appends all bar-loop event checks in one function; per-family helper extraction was not done when families were added. The module docs state each family is a distinct capability, which the code shape does not reflect.
- Impact: model changes are riskier to review; adding or changing one detector requires scanning unrelated detector logic; unit-level test seams are missing for individual families.
- Affected contracts/docs: `docs/model/` contracts for the extended readings and events; `docs/registry/` event formulas and revision notes; no formula or code changes permitted in a refactor cycle.
- Behavior risk: medium — accidental reordering of event emission or changed availability would alter golden fixtures; every extraction must preserve loop order and push order.
- Dependencies: none.
- Effort: L (several behavior-neutral extraction cycles; one family per PR).
- Metric before: longest detector function 691 lines; 5 model source files over 800 lines.
- Metric target: no detector/reading function over 200 lines; no non-test model source file over 800 lines.
- Options:
  A. Extract per-family private helper functions within the same files (for example `volatility_signals`, `structure_signals`, `pattern_signals`), preserving the existing outer bar loop only where ordering requires it; add focused unit tests for each helper.
  B. Split the functions and files into family submodules (`events/extended/signals/…`, `readings/extended/domain_extra/…`) with thin `compute` orchestrators.
  C. Leave as is; use golden fixtures as the only guard.
- Recommendation: A first to establish behavior-neutral seams; B only if file sizes remain above the scan trigger after A.
- Verification: unchanged golden fixture hashes; `cargo test -p quantrule-model`; causality/determinism tests for each affected family; full `tools/gate.sh`.
- Links: none yet.

### REF-2026-12-29-06 — Shell dispatcher, parser, and command types are monolithic

- Expected invariant: command dispatch is a thin family router, each parser family is one cohesive module, and hand-maintained shell files stay under the 600-line scan trigger.
- Observed: `crates/quantrule-shell/src/command/dispatch/mod.rs:127 run` is 541 lines and contains 116 `Command::` match arms, even though sibling modules such as `dispatch/run.rs` (497 lines) and `dispatch/simulation.rs` (455 lines) already exist. `command/parse/simulation.rs:9 parse_simulation` is 333 lines; `command/types.rs` is 868 lines; `output/run.rs` is 913 lines. `command/generated.rs` (4404 lines) is generated and exempt from the file-size check.
- Structural cause: the dispatcher was extended in place with every new command family, while family rendering/parsing modules were added separately; `types.rs` holds the full command enum and helpers.
- Impact: adding a command requires editing a 541-line match and a near-limit type module; review and merge conflicts concentrate in one file.
- Affected contracts/docs: `docs/design.md` command presentation; `docs/architecture/command-surface.md`; `contracts/client-surface.json`; command outputs must remain byte-identical.
- Behavior risk: low for mechanical arm moves; output formatting and error text must not change.
- Dependencies: none; do not regenerate `contracts/client-surface.json` in a behavior-neutral move cycle.
- Effort: M.
- Metric before: 541-line `run`; 868-line `types.rs`; 913-line `output/run.rs`; 333-line `parse_simulation`.
- Metric target: `dispatch/mod.rs::run` under 120 lines; each shell source file under 600 lines except the generated table; family parsers under 200 lines.
- Options:
  A. Move each family's `Command::` arms from `dispatch/mod.rs` into a function in its existing `dispatch/<family>.rs` module; leave a thin match/group dispatcher. Split `parse_simulation` into per-command parse helpers; split `types.rs` only if the move cycle still leaves it over the scan trigger.
  B. Extract large arm blocks into private functions in `dispatch/mod.rs` without moving files; defer `types.rs`/`output/run.rs`.
  C. Leave; accept the central dispatcher as the stable shell seam.
- Recommendation: A, one family group per cycle; start with the families that already have `dispatch/*.rs` files.
- Verification: shell unit tests and `tests/cases/` byte-identical output; help-surface and command-count checkers; full `tools/gate.sh`; test count 5335.
- Links: none yet.

### REF-2026-12-29-07 — Browser panels, stores, and parity tests exceed the scan trigger

- Expected invariant: each Svelte panel is thin markup plus small derived state; data access, state transitions, and tests live in cohesive `.ts` modules under the 600-line scan trigger.
- Observed: `apps/web/src/App.svelte` is 773 lines (script 1–288, style 508–773); `AccountPanel.svelte` 659 (script 1–283); `ResearchPanel.svelte` 641 (script 1–347); `SimulationChart.svelte` 614 (script 1–365, style 555–614); `RunsPanel.svelte` 612 (script 1–378); `DatasetsPanel.svelte` 602; `simulation.ts` 791; `types.ts` 750; `clientParity.test.ts` 703; `stages.svelte.ts` 601; `app.css` 636; `chart/scene.ts` 610. Existing companion modules `account.ts` and `datasets.ts` show the extraction seam.
- Structural cause: panel-local state and API orchestration grew in component scripts; styling was added inline in large blocks; parity fixtures/tests accumulated in two large files.
- Impact: browser changes are harder to review and test at the logic level; file growth approaches the hard cap.
- Affected contracts/docs: `docs/design.md` cross-interface rules; client parity tests; no visible UI behavior change.
- Behavior risk: medium for Svelte state moves (reactivity/runes); low for style/test moves; browser tests and e2e are the guard.
- Dependencies: no new package; reuse existing companion `.ts` modules.
- Effort: M.
- Metric before: 12 hand-maintained web files over 600 lines; largest 791 lines.
- Metric target: no hand-maintained file under `apps/web/src` over 600 lines; panels under 500 where feasible; each extracted module has a focused unit test.
- Options:
  A. Extract panel-local data/state logic into companion `.ts` modules following `account.ts`/`datasets.ts`; split `clientParity.test.ts` and `clientParityFixture.ts` by surface; move repeated panel styles into `app.css`/token classes.
  B. Start with the three largest `.svelte` files only (`App`, `AccountPanel`, `ResearchPanel`) and defer stores/types.
  C. Leave; treat the scan trigger as advisory without remediation.
- Recommendation: A, ordered by largest file first; keep `types.ts` extraction/review separate from panel moves because it is a public type mirror.
- Verification: `cd apps/web && bun run check && bun test && bun run build`; web e2e tier where available; client-parity and design-conformance checkers; full `tools/gate.sh`.
- Links: none yet.

### REF-2026-12-29-08 — Deploy validation, rendering, and inspection are monolithic

- Expected invariant: each deploy rule group or rendered output has a named function/module that can be read and tested independently; generated output remains byte-identical.
- Observed: `crates/quantrule-deploy/src/validate/secrets.rs` is 986 lines with `validate_values` at line 258 spanning 318 lines; `validate/v3.rs` is 994 lines; `render/bootstrap.rs:55 bootstrap_script` is 455 lines; `render/infra.rs:212 host_units` is 360 lines; `render/observability/rules.rs:10 alert_rules` is 345 lines; `render/observability/configs.rs:12 prometheus_config` is 288 lines; `check/remote.rs` is 968; `render/swarm.rs` is 906; `check/minio.rs` is 895.
- Structural cause: rule checks and inline template/render blocks were appended to existing functions; test modules are already separate (`validate/secrets/tests.rs`, `validate/v3/tests.rs`), so production files carry the growth.
- Impact: deploy rule changes risk cross-credential interactions; large render functions obscure template changes and complicate review.
- Affected contracts/docs: `docs/architecture/deployment.md`, `docs/architecture/ha.md`, `docs/architecture/security.md`; rendered deployment fixtures must remain byte-identical.
- Behavior risk: medium for rendered output (YAML/JSON ordering and whitespace) and validation error order; fixture hashes make changes observable.
- Dependencies: none.
- Effort: M–L.
- Metric before: largest deploy function 455 lines; 5 deploy source files over 890 lines.
- Metric target: no deploy function over 150 lines; no hand-maintained deploy source file over 600 lines; rendered fixtures unchanged.
- Options:
  A. Split `validate/secrets.rs` by credential family (gateway token, database URLs, queue URL, MinIO keys, file metadata) and extract rule helpers; split `bootstrap_script`/`host_units`/`alert_rules` into per-unit template functions and sibling modules; keep error codes/messages and rendered bytes unchanged.
  B. Extract only the longest functions in place (`validate_values`, `bootstrap_script`, `host_units`) without moving files; smaller diff.
  C. Leave; add new rules as separate sibling validator modules only.
- Recommendation: A for `validate/secrets.rs` and the render templates; B if a single cycle is required to stay within the diff budget.
- Verification: deploy unit/integration tests with fixture hashes unchanged; `qr-governance check --all`; full `tools/gate.sh`; confirm `deploy/v3/evidence` untouched (ignored runtime data).
- Links: none yet.

### REF-2026-12-29-09 — Service adapter and application modules cluster near the hard cap

- Expected invariant: each service adapter module has one cohesive ownership seam and remains under the hard limit with room to change; inline tests are not what pushes a production module to the threshold.
- Observed: gateway `auth/store.rs` 909, `auth/routes.rs` 911, `adapters/postgres/auth.rs` 936, `auth/mailer.rs` 741; data-service `catalog.rs` 968; runtime `client.rs` 959; simulation-service `research.rs` 968, `postgres.rs` 944; app `stages/strategy/bundle.rs` 939, `artifact/model_bundle/artifacts.rs` 994 (inline tests start at 677; `readings_csv_inner` at 57 is 304 lines), `model_bundle/bundle.rs` 858; document `layout.rs` 902; test module `artifact/model_bundle/domain_tests.rs` 997.
- Structural cause: service stores, route adapters, and artifact assemblies grew by adding methods/files inline; some production files hold large inline test modules or long CSV/template writers.
- Impact: these are the most likely files to breach the hard 1,000-line gate during ordinary feature work; responsibility boundaries are blurred between persistence, conversion, and presentation.
- Affected contracts/docs: `docs/architecture/module-map.md`; per-service architecture contracts (`services.md`, `data-plane.md`, `http-api.md`); no behavior change.
- Behavior risk: low to medium; move tests/helpers mechanically, preserve serialization and error order.
- Dependencies: none.
- Effort: M–L (one module per cycle).
- Metric before: 13 hand-maintained files in the 741–997-line band.
- Metric target: no hand-maintained source file over 800 lines in this set; move inline test modules to sibling `tests.rs` files first; split the largest writers/stores by existing trait or operation seams.
- Options:
  A. Cycle by module: move inline tests (`artifacts.rs`, `catalog.rs`, etc.) to sibling test files; split the largest production seams (gateway auth store/Postgres adapter, evidence app model-bundle artifacts, simulation-service research/Postgres) along operation groups; keep public types and error strings unchanged.
  B. Only extract inline test modules (reduces line counts without changing production structure) and re-scan before deciding further splits.
  C. Leave; split only when a specific change hits the limit.
- Recommendation: B first for the inline-test files, then A for the remaining production gaps (start with `artifact/model_bundle/artifacts.rs` and gateway `auth` pair).
- Verification: per-crate tests, golden fixture hashes, `qr-governance check --checker file-size`, full `tools/gate.sh`; test count 5335.
- Links: none yet.

### REF-2026-12-29-10 — Test files concentrate near the hard limit

- Expected invariant: each test file covers one scenario group and stays below the scan trigger; large suites use the existing `tests/<name>/main.rs` module pattern.
- Observed: 304 integration and module test files under `crates/*/tests` total 92645 lines; 22 files are ≥800 lines, 8 are ≥900, and 4 are ≥950: `crates/quantrule-evidence-service/tests/runs.rs` 994, `crates/quantrule-simulation-service/tests/simulation.rs` 986, `crates/quantrule-model/src/events/extended/tests/profile_fib_extended.rs` 966, `crates/quantrule-model/tests/per_row_extended_indicators.rs` 950; the 900–949 band includes `crates/quantrule-backtest-service/tests/worker/portfolio_stage.rs` 941, `crates/quantrule-gateway/tests/document_email.rs` 923, `crates/quantrule-deploy/tests/remote_cli.rs` 905, and `crates/quantrule-evidence-service/tests/research_routes.rs` 903; the 800–899 band includes `crates/quantrule-evidence-service/tests/governance.rs` 896. `crates/quantrule-app/src/artifact/model_bundle/domain_tests.rs` is a 997-line test module under `src`. The repository already uses `tests/worker/main.rs` and `tests/stage/main.rs` module layouts.
- Structural cause: scenarios were appended to existing integration test files instead of splitting by scenario module; common staging helpers are partially shared through per-crate `tests/common` modules.
- Impact: adding a test can breach the hard gate; large test files hide missing coverage and duplicate setup.
- Affected contracts/docs: no product contract; test tier rules in `AGENTS.md` section 4; golden fixtures unchanged.
- Behavior risk: low if tests move without changing assertions or fixtures.
- Dependencies: none; no test weakening, no fixture edits.
- Effort: M.
- Metric before: 22 test files ≥800 lines; 4 ≥950 lines; 304 integration files.
- Metric target: no hand-maintained test file over 800 lines (first cycle focuses on ≥950); preserve test count and every assertion.
- Options:
  A. Split files ≥900 lines into `tests/<name>/main.rs` with scenario submodules, following the existing backtest-service pattern; move repeated stage/fixture helpers into the crate's `tests/common` support module.
  B. Split only the four ≥950-line files first and re-scan; leave the 800–900 band for a later cycle.
  C. Leave; treat test files as exempt from the advisory scan trigger.
- Recommendation: A, but sequence B as the first cycle if the campaign limits each PR to one seam.
- Verification: `cargo test --workspace`; test inventory count stays 5335 (no decrease); file-size check; full `tools/gate.sh`; golden fixture aggregate hash unchanged.
- Links: none yet.

### REF-2026-12-29-11 — Operational shell scripts over 600 lines

- Expected invariant: operational shell wrappers keep each phase as a named function or sourced library, with a preview path and a file under the scan trigger.
- Observed: `deploy/v3/test.sh` is 898 lines, `tools/stateful.sh` 771, `deploy/v3/minio-failover.sh` 614; next largest are `tools/queue-definitions.sh` 585, `tools/release.sh` 564, `tools/verify.sh` 549. `deploy/v3/test.sh` already sources failover/observability/chaos helpers but still carries many phase functions in one file.
- Structural cause: each operational script grew by appending phase checks and shell functions rather than extracting shared remote/render/evidence helpers.
- Impact: shell behavior is hard to review; repeated SSH/render helpers can drift; preview parity is harder to keep complete.
- Affected contracts/docs: `docs/architecture/deployment.md`, `docs/architecture/ha.md`, `docs/architecture/multi-host.md`; no product behavior change.
- Behavior risk: low for preview; medium for live lab paths; changes must preserve command ordering, quoting, and `--preview` output expectations.
- Dependencies: none; no new tool fan-out.
- Effort: S–M.
- Metric before: 3 scripts over 600 lines; largest 898.
- Metric target: no hand-maintained shell file over 600 lines; shared helpers named and sourced from one library per deployment tier.
- Options:
  A. Extract repeated phase/SSH/render helpers from `deploy/v3/test.sh` and `tools/stateful.sh` into a sourced helper library beside them, leaving each entrypoint as a thin command dispatcher; split phase bodies into named functions.
  B. Split only `deploy/v3/test.sh` (largest) into sourced `deploy/v3/test-*.sh` phase files; defer the rest.
  C. Leave; shell scripts are covered by preview/tooling checks and never compiled.
- Recommendation: B first, then A if the helper duplication is confirmed by review.
- Verification: `bash -n` on changed scripts; `deploy/v3/test.sh --preview` expected sequence; `tools/tooling-checks.sh`; `bash tools/test_verify.sh`; full `tools/gate.sh` (tooling checks). Live HA/composed tiers are opt-in and not run in this assessment.
- Links: none yet.

### REF-2026-12-29-12 — Governance crate documentation understates its actual scope

- Expected invariant: the crate module doc and the architecture module map accurately name the responsibilities a developer will find in the crate.
- Observed: `crates/quantrule-governance/src/lib.rs:1–8` describes repository governance and historical evidence retention; `docs/architecture/module-map.md:50` lists repository governance, structural/documentation checks, and historical evidence. The source also contains `src/improvement` (58 files, 24,723 lines: characterization, claims, path validation, feasibility, evaluation) and `src/research` (11 files, 2,890 lines: program/cell/registry/evaluation commands), plus contract generation (`src/contract`, 3,490 lines) and verification evidence (`src/verification`, 2,426 lines); `main.rs` dispatches `improvement` and `research` commands.
- Structural cause: improvement/research tooling was added to the existing developer binary without updating its ownership statement and module map.
- Impact: a developer looking for "where model-research tooling belongs" gets a misleading internal contract; reviewers cannot tell which modules are repository governance versus improvement lab tooling.
- Affected contracts/docs: `crates/quantrule-governance/src/lib.rs`, `docs/architecture/module-map.md`, possibly `docs/architecture/README.md`.
- Behavior risk: none for documentation-only update; no code or command change.
- Dependencies: none.
- Effort: S.
- Metric before: docs omit improvement/research/contract/verification responsibilities; module map lists only checks + historical evidence.
- Metric target: crate doc and module map name all current governance subdomains and their product-runtime exclusion boundary.
- Options:
  A. Update `lib.rs` module docs and `docs/architecture/module-map.md` to declare the improvement/research tooling and the dependency boundary (developer tooling, no product runtime, no engine dependency); no code change.
  B. Extract improvement/research into a separate internal developer-tooling crate or binary; requires an architecture/deployment decision and is not part of this assessment.
  C. Leave; rely on module names in the source tree.
- Recommendation: A now; consider B only if governance grows further or needs independent ownership.
- Verification: `qr-governance check --all` (links/doc-length/workflows); full `tools/gate.sh`; no test count change.
- Links: none yet.

### REF-2026-12-29-13 — Browser payload types are a hand-maintained mirror of the Rust API

- Expected invariant: cross-language payload definitions have one authoritative source or a mechanical parity proof; a field added in `quantrule-api` cannot silently diverge from the browser type.
- Observed: `apps/web/src/lib/types.ts` is a 750-line hand-maintained set of TypeScript interfaces mirroring Rust API payloads; the generated `apps/web/src/lib/generated/contract.ts` (7163 lines, generator in `crates/quantrule-governance/src/contract/render/ts.rs:191`) covers commands/views/fields, not these payload interfaces. `qr-governance` checks reference `contract.ts` but not `types.ts`.
- Structural cause: the client contract generator was scoped to command/view metadata; payload payload types were written by hand as the browser grew.
- Impact: API response or request field changes can pass Rust and contract checks while leaving the browser's types stale; TypeScript compile checks only see the hand-written mirror.
- Affected contracts/docs: `docs/design.md` central-definition rule; `docs/architecture/client.md`; `contracts/client-surface.json`; browser conformance tests.
- Behavior risk: low if a generator or compile-time check is introduced without changing runtime JSON shapes; medium if types are tightened/replaced in one step.
- Dependencies: generator design may need coordination with `contract generate`; no new dependency is required for a fixture-based parity test.
- Effort: M for generation; S for a fixture parity test.
- Metric before: `types.ts` 750 lines; zero governance references to `types.ts`; only command/view metadata generated.
- Metric target: either generated payload types or a governance/fixture parity check proving every browser-used payload field matches API serialization; `types.ts` reduced or explicitly documented as intentional hand mirror with a failing-on-drift check.
- Options:
  A. Extend the contract generator (or add a small Rust-derived JSON-schema/fixture generator) so payload interfaces are generated from `quantrule-api` serialization; keep `types.ts` as a thin re-export.
  B. Add a fixture-based conformance test that encodes representative API payloads and fails when `types.ts` misses or renames a field, without changing the generator.
  C. Leave and document that `types.ts` is a manual mirror; rely on browser unit tests that use typed fixtures.
- Recommendation: B first (small, catches drift), then A only if the contract generator is the approved abstraction; do not invent a second schema without checking `quantrule-api` serialization.
- Verification: `bun run check`, `bun test`, `conformance.test.ts`, client-parity check, full `tools/gate.sh`; no API or runtime payload change.
- Links: none yet.

## Limitations and unexamined areas

- Stage 1 assessment and Stage 2 planning began read-only; after human plan approval, Campaign 1 implemented only the two selected seams in the dedicated worktree (PRs #1858 and #1859). The repository additions are this assessment, its execution plan, and their AI transparency log; no model or strategy behavior changed.
- Prior refactor assessments were intentionally not read, as instructed. Findings are based on the current tree at `419dca46`.
- `deploy/v3/evidence/` is untracked runtime data with root-only permissions (`drwx------ root root`); it was excluded from scans and was not modified.
- Generated files (`crates/quantrule-shell/src/command/generated.rs`, `crates/quantrule-shell/src/output/labels_generated.rs`, `crates/quantrule-api/src/client_contract_hash.rs`) are hand-exempt by design and were not treated as split candidates.
- The fast gate (`tools/gate.sh`) passed; composed, multi-host, HA, live browser e2e, and Postgres/RabbitMQ tiers were not run (they are opt-in and require external stacks). Some ignored tests require those stacks or regenerate fixtures deliberately.
- File-size and function-length measurements use the current line counts; Rust function lengths were measured by matching braces in source (excluding `generated.rs` and test-only files where noted).
- The assessment does not modify model, strategy, execution, portfolio, or registry behavior; no Quant Validator record is required for an assessment.

## Next gate

Stage 2 (Refactor Plan) requires human approval. The Refactor Planner should verify each finding against current code, mark any `Stale`/`Duplicate`, choose one seam per cycle and PR, write the execution plan under `docs/execution-plans/<date>/`, and create issues only after approval. No implementation may begin before that gate.
