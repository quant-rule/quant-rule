# Whole-Project Refactor Assessment

- Date: 2026-11-29 (UTC)
- Status: Assessment complete; REF-2026-11-29-01 through -05 and -07 are `Verified`; REF-2026-11-29-06 and -08 are `Won't refactor`; no finding is `Open`. V15 passed 2026-12-03.
- Scope: Rust modules, HTTP surfaces, tests, repository layout, documentation, and tooling
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Baseline commit: `955927ecc8fe155a8f316da0e3256b41d921b0d5`
- Claim type: Behaviour Claim

## Method

One agent performed the Structure Auditor pass. The pass was sequential, not
independent. No code, test, issue, or pull request was changed while assessing;
the only write is this assessment.

Reproduce the inventory with:

```sh
git rev-parse HEAD
find crates -name '*.rs' -exec wc -l {} + | sort -rn | head -30
CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace -- --list | grep -c ': test$'
tools/gate.sh
./target/debug/qr-governance structure --report
./target/debug/qr-governance check --all
```

## Baseline

| Item | Content |
|---|---|
| Commit | `955927ecc8fe155a8f316da0e3256b41d921b0d5` |
| Toolchain | `rustc 1.99.1`, `cargo 1.99.1` |
| Test inventory | 3,544 tests listed by `cargo test --workspace -- --list`; 0 `#[ignore]` |
| Golden fixtures | Aggregate SHA-256 `b246aaef21267b69ed63ee38ed8b735d9c9daeccce265780b3434b9455156b8a` over 291 files under `crates/**/tests/fixtures/*`, sorted by path |
| Representative output | `quantrule help`: 76 lines, SHA-256 `d9834155967ada229e7665921f00927fc65e8b3d33b4ac74dcf2d81cd964f9c7` |
| Gates | Full `tools/gate.sh` PASS, exit 0: fmt, clippy, 3,544 tests, rustdoc, and 30 checkers. |
| Repository pack | 136.53 MiB; 6,670 objects |

### Scorecard

| Metric | Before |
|---|---|
| Rust source files, all tracked | 846 |
| Rust source lines, all tracked | 266,827 |
| Rust `src` files / lines | 652 / 208,188 |
| Files over 600 / 800 / 900 / 990 lines, all | 132 / 54 / 26 / 3 |
| Files over 600 / 800 / 900 / 990 lines, `src` | 103 / 42 / 21 / 2 |
| `pub` / `pub(crate)` items | 6,414 / 544 |
| Tracked Markdown documents / lines | 1,254 / 156,433 |
| Tracked config files | 2,191 |
| AI transparency logs / execution plans / improvement records / reports | 549 / 225 / 103 / 67 |
| Commit touches since 2026-09-01: shell `help.rs` / gateway `server.rs` / data `routes.rs` / deploy `cli.rs` / release checker | 54 / 14 / 12 / 6 / 4 |

## Findings

| ID | Impact | Area | Finding | Evidence | Principle | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| REF-2026-11-29-01 | Medium | gateway | The gateway HTTP surface is one 976-line module holding the route table, probes, shared proxy helpers, and five upstream proxy families | `wc -l crates/quantrule-gateway/src/server.rs` 976; `server.rs:273` route table; proxy families at `:514`, `:592`, `:645`, `:723`, `:801`; only `server/tests.rs` is extracted; 14 commits since 2026-09-01 | cohesion, atomicity, coupling | A / B / C | A | File-size gate, 3,544 tests, byte-identical `help` and HTTP responses, no module over 400 lines | Verified | [#1294](https://github.com/quant-rule/quant-rule/issues/1294), [#1297](https://github.com/quant-rule/quant-rule/pull/1297), [Plan](../../execution-plans/2026-11-29/refactor-2026-11-29.md) |
| REF-2026-11-29-02 | Medium | data | The data-service HTTP surface is one 959-line module mixing dataset upload, config, inspection, ladder, erase, and reference routes | `wc -l crates/quantrule-data-service/src/routes.rs` 959; route table `:58`; handlers `:153`-`:943`; `artifacts/routes.rs` and `packs/routes.rs` are already separate; 12 commits since 2026-09-01 | cohesion, atomicity, coupling | A / B / C | A | File-size gate, 3,544 tests, identical routes and responses, no module over 400 lines | Verified | [#1295](https://github.com/quant-rule/quant-rule/issues/1295), [#1298](https://github.com/quant-rule/quant-rule/pull/1298), [Plan](../../execution-plans/2026-11-29/refactor-2026-11-29.md) |
| REF-2026-11-29-03 | Medium | tests | The deploy CLI test file is exactly at the 1,000-line hard cap and mixes validate, render, and check families | `wc -l crates/quantrule-deploy/tests/cli.rs` 1000; 22 `#[test]`; `checks/file_size.rs:9` fails above 1,000; 6 commits since 2026-09-01 | testability, atomicity | A / B / C | A | File-size gate, the same 22 tests, identical observed CLI output | Verified | [#1296](https://github.com/quant-rule/quant-rule/issues/1296), [#1299](https://github.com/quant-rule/quant-rule/pull/1299), [Plan](../../execution-plans/2026-11-29/refactor-2026-11-29.md) |
| REF-2026-11-29-04 | Low | tools | The release checker is 999 lines; 310 of them are an inline test module and the checker spans release notes, tag map, supply chain, and changelog | `wc -l crates/quantrule-governance/src/checks/releases.rs` 999; `#[cfg(test)]` at `:689`; `check` `:37`, `current_tags` `:213`, `living_tag_claims` `:366`, `check_supply_chain` `:405`, `changelog_releases` `:575` | cohesion, testability | A / B / C | A | File-size gate, `check --checker releases`, identical diagnostics | Verified | [#1301](https://github.com/quant-rule/quant-rule/issues/1301), [#1304](https://github.com/quant-rule/quant-rule/pull/1304), [Plan](../../execution-plans/2026-11-30/refactor-followups.md) |
| REF-2026-11-29-05 | Low | runtime | Six services repeat the same `failure` helper and five repeat `request_profile`; the envelope and profile-header parsing have six and five copies | `failure` at data `routes.rs:44`, evidence `routes/mod.rs:34`, gateway `server.rs:249`, model `routes.rs:39`, simulation `routes/mod.rs:36`, strategy `routes.rs:27`; `request_profile` at data `:134`, evidence `:171`, model `:169`, simulation `:110`, strategy `:89` | duplication, boundary | A / B / C | B | Same status codes and envelopes; 3,544 tests; one implementation | Verified | [#1302](https://github.com/quant-rule/quant-rule/issues/1302), [#1305](https://github.com/quant-rule/quant-rule/pull/1305), [Plan](../../execution-plans/2026-11-30/refactor-followups.md) |
| REF-2026-11-29-06 | Low | tools | The path-validation model is one 964-line module for loading, evaluation, controls, and grading | `wc -l crates/quantrule-governance/src/improvement/path_validation/model.rs` 964; module doc names all four phases; 1 commit since 2026-09-01 | cohesion | A / B / C | defer | File-size gate; revisit if the file changes twice in one cycle | Won't refactor | [#1303](https://github.com/quant-rule/quant-rule/issues/1303), [#1306](https://github.com/quant-rule/quant-rule/pull/1306), [Plan](../../execution-plans/2026-11-30/refactor-followups.md) |
| REF-2026-11-29-07 | Low | docs | The normative crate list in `AGENTS.md` omits `quantrule-governance`, which is a workspace crate | `ls crates` lists 19; `AGENTS.md:50`-`:67` lists 18; module map section 4 documents the crate at `docs/architecture/module-map.md:95` | readability, boundary | A / B / C | A | The crate list matches `ls crates`; `check_links` passes | Verified | [#1303](https://github.com/quant-rule/quant-rule/issues/1303), [#1306](https://github.com/quant-rule/quant-rule/pull/1306), [Plan](../../execution-plans/2026-11-30/refactor-followups.md) |
| REF-2026-11-29-08 | Info | Rust | 26 files exceed 900 lines and 3 exceed 990, but most large files are one cohesive aggregate or implementation | `stage/postgres.rs` 997, `runs/memory.rs` 985, `validate/v3.rs` 963 plus `v3/tests.rs` 985, `render/infra.rs` 967, `service-api/stage.rs` 944, `runtime/config.rs` 941, `app/config/strategy.rs` 935, `api/improvement.rs` 932, `postgres_runs.rs` 923, `checks/registry.rs` 925 | size, cohesion | A / B | A | Review trigger; no file over 1,000 | Won't refactor | [#1303](https://github.com/quant-rule/quant-rule/issues/1303), [#1306](https://github.com/quant-rule/quant-rule/pull/1306), [Plan](../../execution-plans/2026-11-30/refactor-followups.md); supersedes REF-2026-11-20-06 |

2026-12-03 verification note: V15 passed. REF-04, REF-05, and REF-07 are
`Verified`. The verifier was a fresh subagent session in the same model family,
not a different-model or human review. The cycle-3 commit listed in the plan is
`19aefda7`; `a047019f` is the PR head that fixes the V05 table cell, and
`check --all` passes at the merge `3e7e7810`.

## Findings in detail

### REF-2026-11-29-01 — The gateway HTTP surface is one near-cap module

- Expected invariant: one upstream family is one proxy module; the route table
  is the only place that names a path; adding a route does not edit a 976-line
  file.
- Observed: `server.rs` is 976 lines. It holds `Services` and `AppState`
  (`:54`, `:78`), the route table (`:273`-`:316`), health, readiness, probe, and
  version (`:345`-`:476`), the profile lookup (`:478`), `proxy_data` and
  `forward_data` (`:514`, `:524`), `proxy_events` and `forward_events`
  (`:592`, `:602`), `proxy_model` and `forward_model` (`:645`, `:655`),
  `proxy_simulation` and `forward_simulation` (`:723`, `:733`), `proxy_evidence`
  and `forward_evidence` (`:801`, `:811`), and the header, body, and serve
  helpers (`:894`-`:975`). Only `server/tests.rs` is a separate module. The file
  has 14 commits since 2026-09-01.
- Structural cause: the proxy table was written as one module and only the tests
  were split. The gateway now proxies five upstream families, and each family's
  path allowlist, forwarder, and error mapping sit next to the others.
- Impact: Medium. The next route family has 24 lines of headroom; a change to
  one upstream can touch a file that also holds every other upstream's
  forwarding, which raises review and merge cost. The route contract stays
  readable only while the whole file is read.
- Affected contracts/docs: `docs/architecture/module-map.md:60`,
  `docs/architecture/http-api.md`, and the gateway route tests.
- Behavior risk: Low if the cycle is move-only. The route table, status codes,
  headers, body streaming, and error strings must not change.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 976 lines.
- Metric target: no gateway module over 400 lines; the route table remains one
  function; each upstream family is one module.

#### Options

A. Split `server.rs` into a thin `server/mod.rs` (state, `serve`, re-exports),
`server/routes.rs` (the route table and router), `server/probe.rs` (health,
readiness, version, probe), `server/http.rs` (failure, request and response
headers, artifact name), and `server/proxy/{data,events,model,simulation,evidence}.rs`.
Keep `server/tests.rs` where it is.
B. Move only the five proxy families into `server/proxy/`, leaving the route
table, probes, and HTTP helpers in `server.rs`. Lower effort, but the file stays
near 600 lines and the probe and helper responsibilities remain mixed.
C. Leave the file and re-scan at the next 250-line growth. This defers the
split until a route addition needs it.

#### Recommendation

A. It is a move along seams that already exist: the route table already calls one
function per family, and the tests already use a child module. B does not remove
the near-cap pressure; C does not remove it at all.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, 3,544 tests, `cargo doc`,
`check_file_size`, the gateway integration tests, and a byte-identical
representative response for each family before and after. Review the diff with
move detection and stop on any logic edit.

#### Links

Plan: [proposed three-cycle plan](../../execution-plans/2026-11-29/refactor-2026-11-29.md).

### REF-2026-11-29-02 — The data-service HTTP surface is one near-cap module

- Expected invariant: one resource family is one route module; the route table
  names the paths; a dataset or reference change does not edit a file that also
  holds config and inspection.
- Observed: `routes.rs` is 959 lines. The route table is `:58`-`:101`. Dataset
  upload is `:149`-`:283`, config upload and sync is `:284`-`:364`, internal
  config and dataset reads are `:383`-`:472`, ladder and CSV responses are
  `:473`-`:562`, dataset list/get is `:665`-`:747`, archive and erase is
  `:748`-`:875`, and references are `:876`-`:959`. The crate already has
  separate `artifacts/routes.rs` (555 lines) and `packs/routes.rs` (363 lines);
  `evidence-service` and `simulation-service` already use `routes/` directories.
  The file has 12 commits since 2026-09-01.
- Structural cause: the first routes were written in one file and later
  subdomains were extracted only when they grew their own store. The residual
  dataset, config, inspection, and reference handlers stayed together.
- Impact: Medium. The file has 41 lines of headroom. A new route or a change to
  the dataset lifecycle edits the same file as config and inspection, so review
  scope is wider than the change.
- Affected contracts/docs: `docs/architecture/module-map.md:61`,
  `docs/architecture/http-api.md`, and the data-service route tests.
- Behavior risk: Low if move-only. The route table, status codes, body limits,
  CSV ETags, and error strings must not change.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 959 lines.
- Metric target: no route module over 400 lines; one module per resource family.

#### Options

A. Split into `routes/{datasets,configs,inspect,references}.rs` with
`routes/mod.rs` holding the route table and the shared `failure`,
`request_profile`, health, ready, and version handlers. Move each handler and its
tests without editing logic.
B. Split only the dataset upload, archive, erase, and reference handlers
(roughly 500 lines), leaving config and inspection in `routes.rs`. Smaller diff,
but the file remains near 500 lines and the route table still sits beside a
resource implementation.
C. Leave the file and re-scan at the next 200-line growth.

#### Recommendation

A. It matches the split already used by `artifacts/`, `packs/`,
`evidence-service`, and `simulation-service`, and it leaves one module per
resource. B is a partial move that would need a second cycle.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, 3,544 tests, `cargo doc`,
`check_file_size`, the data-service route tests, and identical responses for a
dataset upload, a config upload, an inspection, a ladder read, an erase, and a
reference. Review the diff with move detection.

#### Links

Plan: [proposed three-cycle plan](../../execution-plans/2026-11-29/refactor-2026-11-29.md).

### REF-2026-11-29-03 — The deploy CLI test file is at the hard cap

- Expected invariant: one test module covers one command family; a new CLI test
  does not force a split before it can be written.
- Observed: `crates/quantrule-deploy/tests/cli.rs` is exactly 1,000 lines and
  carries 22 tests. The file-size checker fails only above 1,000
  (`checks/file_size.rs:9`), so the next test fails the gate. The file mixes
  shared fixtures (`:15`-`:218`), v3 validate (`:220`-`:300`), v2 validate
  (`:264`), render (`:301`-`:630`), and check (`:642`-`:731`), and it has 6
  commits since 2026-09-01.
- Structural cause: the v2 and v3 surfaces were tested in one integration file
  and the shared fixtures were added at the top rather than in a support module.
- Impact: Medium. The file is not over the limit, but it blocks the next test
  addition, and the test names do not predict which family owns a failing test.
- Affected contracts/docs: `crates/quantrule-deploy/tests/`, the v3 deploy
  contract, and the change-scope gate.
- Behavior risk: None to product behavior. The test count and observed binary
  output must not change.
- Dependencies: none.
- Effort: Small, one cycle and one PR.
- Metric before: 1,000 lines, 22 tests.
- Metric target: no test module over 500 lines; the same 22 tests; identical
  observed stdout and stderr.

#### Options

A. Split into `tests/cases/{validate,render,check}.rs` plus
`tests/cases/support.rs`, moving the shared fixtures and each test with its
command family. Keep a thin `tests/cli.rs` module root if the test harness
needs it.
B. Move only the v3 check tests (about 300 lines) to `tests/cases/check.rs`,
leaving validate and render in `cli.rs`. Smaller diff, but the file stays near
700 lines and the next render test repeats the problem.
C. Raise the limit for test files. This changes a project rule and is not a
refactor.

#### Recommendation

A. It splits along the command families that already exist and gives the shared
fixtures one support module. B leaves the structural cause in place.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, 3,544 tests, `cargo doc`, and the
deploy CLI tests before and after with identical observed output. The test count
must remain 22 in this file's families and no test may be renamed without a
recorded mapping.

#### Links

Plan: [proposed three-cycle plan](../../execution-plans/2026-11-29/refactor-2026-11-29.md).

### REF-2026-11-29-04 — The release checker is at the cap

- Expected invariant: one checker owns one rule family; its tests live in a test
  module; adding a release rule does not require compressing another rule.
- Observed: `checks/releases.rs` is 999 lines. The inline test module starts at
  `:689` and accounts for 310 lines. The production part covers release notes
  (`check` `:37`, `current_tags` `:213`, `living_tag_claims` `:366`),
  supply chain (`check_supply_chain` `:405`), and changelog alignment
  (`changelog_releases` `:575`), plus tag parsing helpers. It has 4 commits since
  2026-09-01.
- Structural cause: three rule families and their shared tag vocabulary were
  written in one checker, and the tests were appended inline.
- Impact: Low. The next release rule fails the size gate, and the checker's
  diagnostic order is the only thing that keeps the three families distinct.
- Affected contracts/docs: `docs/workflows/release-operations.md`,
  `docs/releases/README.md`, and the checker registry.
- Behavior risk: Low. Diagnostics, order, and exit behavior must not change.
- Dependencies: none.
- Effort: Small, one cycle and one PR.
- Metric before: 999 lines, 310 of tests.
- Metric target: no module over 400 lines; tests in `releases/tests.rs`.

#### Options

A. Convert `checks/releases.rs` into `checks/releases/{mod,supply_chain,changelog,tests}.rs`.
`mod.rs` keeps `check` and the shared tag helpers; `supply_chain` and `changelog`
own their rule families; `tests` moves unchanged.
B. Move only the inline test module to `checks/releases/tests.rs`, leaving the
three rule families in a 689-line file. Smaller diff; the file still mixes
supply chain and changelog.
C. Leave the file and re-scan after the next release.

#### Recommendation

A. It removes both causes in one move: the cap pressure and the mixed rule
families. B is a valid fallback if the human prefers the smallest diff.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, `cargo test -p quantrule-governance`,
`cargo doc`, `check_file_size`, and `check --checker releases` with identical
diagnostics. Review the diff with move detection.

#### Links

Plan: none; outside this campaign.

### REF-2026-11-29-05 — The service HTTP bootstrap is copied six times

- Expected invariant: the profile header and the error envelope have one
  implementation, so a change to either cannot drift between services.
- Observed: `failure` is the same six-line function in
  `quantrule-data-service/src/routes.rs:44`,
  `quantrule-evidence-service/src/routes/mod.rs:34`,
  `quantrule-gateway/src/server.rs:249`,
  `quantrule-model-service/src/routes.rs:39`,
  `quantrule-simulation-service/src/routes/mod.rs:36`, and
  `quantrule-strategy-service/src/routes.rs:27`. `request_profile` is the same
  fifteen-line function in data `:134`, evidence `:171`, model `:169`,
  simulation `:110`, and strategy `:89`; the gateway's version at `:478` adds a
  profile-store lookup. The shared `quantrule_api::ErrorCode::status` and
  `ErrorEnvelope::of` already own the contract.
- Structural cause: each service was bootstrapped from the same template and the
  helpers were never moved into `quantrule-runtime`, which every service already
  depends on.
- Impact: Low. The copies are small and currently identical, but a change to the
  profile header rule or the envelope mapping must be made six times; the
  gateway's async variant is already different.
- Affected contracts/docs: `docs/architecture/http-api.md`, the profile header
  contract, and the service route modules.
- Behavior risk: None if the helper is a pure move. Status codes, error codes,
  messages, and header parsing must be identical.
- Dependencies: none.
- Effort: Small, one cycle and one PR.
- Metric before: 6 `failure` copies, 5 `request_profile` copies.
- Metric target: 1 each, in `quantrule_runtime::http`.

#### Options

A. Add `quantrule_runtime::http::{failure, request_profile}` and use it in every
service; leave the health, readiness, and version handlers in place because they
read service-specific state.
B. Move only `failure` and `request_profile` (the exact duplicates) and leave
the health handlers alone. Smaller diff and no generic state.
C. Leave the copies and rely on the conformance tests. The copies are small, but
the drift risk remains.

#### Recommendation

B. It removes the named invariant's duplication without inventing a generic
service-state abstraction. A is acceptable if the health handlers are moved in a
later cycle; C does not address the drift.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, 3,544 tests, `cargo doc`, and the
service boundary and conformance tests. Compare a rejected request and a missing
profile header before and after.

#### Links

Plan: none; outside this campaign.

### REF-2026-11-29-06 — The path-validation model mixes four phases

- Expected invariant: loading, evaluation, controls, and grading are separable;
  a change to one phase does not require reading the other three.
- Observed: `crates/quantrule-governance/src/improvement/path_validation/model.rs`
  is 964 lines. The module doc names loading, evaluation, controls, and grading.
  `load_bundle` and the CSV/event readers are `:21`-`:269`; the path and barrier
  arithmetic is `:270`-`:330`; event and state selection is `:332`-`:488`;
  `evaluate` is `:489`-`:629`; the base and mean helpers are `:630`-`:685`; the
  random and shuffle controls are `:686`-`:759`; the lagged counts are
  `:760`-`:800`; instrument statistics and `grade` are `:801`-`:876`; the
  sensitivity and scalar helpers are `:877`-`:964`. It has 1 commit since
  2026-09-01.
- Structural cause: the path-validation pipeline grew as one research primitive
  and its phases share the same bundle and cell types.
- Impact: Low. The file is stable and the phases are a single computation; the
  cost is reading the whole file to change one phase. There is no current
  change pressure.
- Affected contracts/docs: the improvement run contract and the path-validation
  output contract.
- Behavior risk: Low if move-only, but the statistical arithmetic is
  order-sensitive; any move must preserve call order and accumulation.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 964 lines.
- Metric target: `load`, `evaluate`, and `grade` modules, each under 400 lines.
- Recommendation: defer. Revisit if the file changes twice in one cycle or a
  second consumer needs one phase. Splitting a stable, order-sensitive
  statistical pipeline for the count alone violates the size rule's intent.

#### Options

A. Split into `model/{load,evaluate,grade}.rs` with the shared types in
`model/mod.rs`.
B. Leave the module and record it as a watch-list item; the file is cohesive as
one pipeline.
C. Split only the loader, which has no statistical ordering. This is the
smallest move if a change is needed.

#### Recommendation

B. The phase boundaries are real, but the file is stable and the arithmetic is
order-sensitive. A is available when the file next changes; C is the smallest
first step.

#### Verification

No action. If A or C is taken: `cargo test -p quantrule-governance`, the
path-validation golden output, and a byte-identical review document.

#### Links

Plan: none.

### REF-2026-11-29-07 — The normative crate list omits the governance crate

- Expected invariant: the normative crate list names every workspace crate.
- Observed: `ls crates` lists 19 crates; `AGENTS.md:50`-`:67` lists 18 and omits
  `quantrule-governance`. The module map documents the crate at
  `docs/architecture/module-map.md:95` as the `qr-governance` binary for
  historical repository evidence. `AGENTS.md:107` already names the binary in
  the no-Python rule.
- Structural cause: the governance crate was added as tooling after the
  normative list was written, and the module map was updated but the list was
  not.
- Impact: Low. A reader of the normative list cannot tell that governance is a
  workspace crate; the omission does not affect the build or the gate.
- Affected contracts/docs: `AGENTS.md` section 2 and the module map.
- Behavior risk: None. This is a documentation change.
- Dependencies: none.
- Effort: Small.
- Metric before: 18 listed, 19 present.
- Metric target: 19 listed.

#### Options

A. Add one bullet: `crates/quantrule-governance` — the `qr-governance` binary
for repository governance and historical evidence; developer tooling, not a
product service.
B. Leave the list as the product crates only and add a sentence that tooling
crates are listed in the module map. This requires a wording decision.
C. Move governance out of the workspace. This is a build change and is not
proposed.

#### Recommendation

A. It is one sentence and makes the list match the workspace.

#### Verification

The list matches `ls crates`; `check_links` and `check_terms` pass.

#### Links

Plan: none; outside this campaign.

### REF-2026-11-29-08 — Large-file distribution is a review trigger

- Expected invariant: the 1,000-line cap is a prompt to look, not a packing
  target. Cohesive modules are not split for the count.
- Observed: 26 tracked Rust files exceed 900 lines and 3 exceed 990:
  `checks/releases.rs` 999, `stage/postgres.rs` 997, and
  `deploy/tests/cli.rs` 1000. Most of the others are one aggregate or one
  implementation: `runs/memory.rs` 985 (one store), `validate/v3.rs` 963 plus
  its 985-line test module, `render/infra.rs` 967 (one renderer),
  `service-api/stage.rs` 944 (one contract aggregate), `runtime/config.rs` 941
  (one config), `app/config/strategy.rs` 935 (one parser), `api/improvement.rs`
  932 (one contract aggregate), `postgres_runs.rs` 923 (one store impl), and
  `checks/registry.rs` 925 (one checker).
- Impact: Info. Only the four findings above show mixed responsibilities or
  cap pressure. The rest are watch-list items.
- Recommendation: no action beyond REF-01 through REF-04. Treat 600 as a review
  trigger; do not split a cohesive file for the count.

## Examined and not findings

| Area | Observation |
|---|---|
| Crate dependency graph | One-way and acyclic. `quantrule-governance` depends only on `serde_json` and `sha2`; `quantrule-shell` on `quantrule-api`, `serde_json`, and `ureq`; the gateway's `quantrule-service-api` is a dev-dependency only. The `service_boundary.rs` test remains the guard. |
| Engine purity | `check_structure` passes the purity, naming, layout, and data-allowlist rules. |
| Test discipline | 3,544 tests, 0 ignored, no `test_1`-style names, golden fixtures present. No test was removed or weakened by this assessment. |
| Panic hygiene | No production panic path found in reviewed modules. The 15 `unwrap`/`expect` occurrences in `quantrule-runtime/src/client.rs` and its memory clients are lock guards and test-double accessors; the model occurrences are doc examples or inline tests. No new `unsafe`; `check_structure` passes. |
| Banned module names | None in `crates/`. |
| Dependencies | No new dependency is proposed. The prior gateway test-only dependency is fixed. |
| Shell structure | The 2026-11-20 split held: largest shell source is `help.rs` 759, then `types.rs` 525 and `parse/mod.rs` 411. `help` is 76 lines and the command fixture is 49 pre-change contracts. |
| Documentation checkers | `doc-length`, `links`, `terms`, `workflows`, `command-surface`, and `registry` all pass. `docs/README.md` is 81 lines. |
| Browser client | 99 files, 15,534 lines. Largest is `clientParity.test.ts` 949 (a parity table), then `SimulationChart.svelte` 731. No mixed-responsibility file at the shell scale. |
| Historical records | 549 AI logs, 225 plans, 103 improvement records, and 67 reports remain governed evidence. Prior REF-2026-11-20-08 deferred this to Recordkeeping; no new finding. |
| Historical config | 2,191 tracked files, including `config/research/` and the SR/SBE programmes. Prior REF-2026-11-20-07 deferred this to Data Lifecycle; no new finding. |

## Prior findings (2026-11-20)

The 2026-11-20 campaign is closed. Its verified findings still hold at this
baseline: the shell is split by family, `docs/README.md` is 81 lines, the
`research`/`improvement` hierarchy is consistent, the `AGENTS.md` command list is
gone, and the gateway's test-only dependency is a dev-dependency. The four
`Deferred` decisions remain deferred; this assessment does not reopen them.
REF-2026-11-20-06 (large-file distribution) is reconfirmed as
REF-2026-11-29-08.

## Post-merge verification (2026-11-30)

The three pull requests merged into `main` as `27c77e9a` (#1297), `5817d421`
(#1298), and `faaa0a5a` (#1299). The full `tools/gate.sh` passed on `main` after
the merges: fmt, clippy, 3,544 tests, rustdoc, and 30 checkers. The task worktree
and the local and remote task branches were removed. The issues and pull
requests are `Done`, `Closed`, with `Closed date` 2026-11-30 on the board.

The named metrics held: gateway largest module 220 lines, data route largest 365,
deploy test largest 339; the route tables and the original function bodies are
unchanged; `help` and the fixture aggregate are unchanged. The human accepted
the refactor on 2026-11-30. One agent performed the implementation and the
self-check sequentially; the human acceptance is the verification record, not
an independent agent review.

## Limitations

- One agent performed the assessment and will perform the planner pass if the
  human asks; the passes are sequential, not independent.
- Commit counts are a churn proxy, not developer-time measurements.
- The full gate was observed once on this workstation; Cargo cache state was not
  controlled, and no duration is claimed.
- No benchmark was run; this assessment makes no performance claim.
- The assessment examined module size, route ownership, duplicate helpers,
  dependency declarations, test inventory, and the documented structure. It did
  not read every module; SQL migrations, the deploy runtime, and the browser
  component internals were not assessed beyond their file and test inventory.
- An untracked local `crates/quantrule-shell/target` directory exists in the
  project root. It is ignored by Git and is not a repository finding; it was not
  assessed.

## Follow-up closure (2026-11-30)

The human approved closing the remaining findings. REF-04, REF-05, and REF-07
are implemented in #1301, #1302, and #1303 and merged as #1304, #1305, and
#1306 (`886c9e4f`, `27393db3`, `3e7e7810`); REF-06 is `Won't refactor` because
the path-validation pipeline is stable and order-sensitive; REF-08 is
`Won't refactor` as an Info watch-list. No finding is left `Open`. The
post-merge full gate passed, the worktree and branches were removed, and the
board is `Done`/`Closed` with `Closed date` 2026-11-30. The follow-up plan is
`docs/execution-plans/2026-11-30/refactor-followups.md`.

## Campaign recommendation

A three-cycle campaign, one seam per cycle and one PR per seam:

| Cycle | Finding | Seam | Named metric |
|---|---|---|---|
| 1 | REF-2026-11-29-01 | Gateway: thin module, route table, probes, shared HTTP helpers, and per-upstream proxy modules | 976 lines to no module over 400 |
| 2 | REF-2026-11-29-02 | Data service: dataset, config, inspection, and reference route modules with a thin `routes/mod.rs` | 959 lines to no module over 400 |
| 3 | REF-2026-11-29-03 | Deploy CLI tests: validate, render, and check modules with shared support | 1,000 lines to no module over 500, 22 tests unchanged |

Cycle cap: 3. Stop when the three findings are `Verified` by the Refactor Verifier, the budget is
exhausted, a behavior change is required, or the human stops the campaign.
REF-04, REF-05, REF-06, and REF-07 were closed by the follow-up plan on
2026-11-30; REF-08 is closed as an Info watch-list.

The equivalence contract for every cycle: no route, command, status code, header,
body, error string, test count, or fixture changes; the full gate passes before
and after; `quantrule help` stays byte-identical; and the diff contains move
detection with no logic edit.

## Decisions requested

1. Approve the assessment and the three-cycle campaign, or select a subset.
2. Approve the proposed plan at
   `docs/execution-plans/2026-11-29/refactor-2026-11-29.md` (D1 and D2), or
   supply an issue number and a different filename. The plan is `Proposed` and
   does not authorize implementation until it is approved.
3. Confirm that the tooling and documentation follow-ups (REF-04 through REF-07)
   stay outside the campaign or are scheduled separately.
