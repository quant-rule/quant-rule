# Whole-Project Refactor Assessment

- Date: 2026-12-06 (UTC)
- Status: Assessment complete and approved 2026-12-06; REF-2026-12-06-01 through -03 are `Refactored`; REF-2026-12-06-04 is `In progress`; REF-2026-12-06-05 is `Triaged`; REF-2026-12-06-06 is `Deferred`; REF-2026-12-06-07 is an `Open` Info watch-list. No finding is `Verified` yet.
- Scope: Rust modules, HTTP surfaces, tests, repository layout, documentation, and tooling
- Workflow: [Refactor Workflow](../../workflows/refactor-workflow.md)
- Baseline commit: `cb46e101847e94baac7299e94a798ce802fc92ee`
- Claim type: Behaviour Claim

## Method

One agent performed the Structure Auditor pass. The pass was sequential, not
independent. No code, test, issue, or pull request was changed while assessing;
the only writes are this assessment, its proposed plan, and the AI transparency
log.

Reproduce the inventory with:

```sh
git rev-parse HEAD
find crates -name '*.rs' -not -path '*/target/*' -exec wc -l {} + | sort -rn | head -40
CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace -- --list | grep -c ': test$'
CARGO_TARGET_DIR="$PWD/target/gate" cargo run -p quantrule-governance -- structure --report
tools/gate.sh
```

The assessment read the module docs, the route and worker seams named below,
the test-family boundaries, and the architecture map. It did not read every
module; the unexamined areas are listed under Limitations.

## Baseline

| Item | Content |
|---|---|
| Commit | `cb46e101847e94baac7299e94a798ce802fc92ee` |
| Toolchain | `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)` |
| Test inventory | 3,986 tests listed by `cargo test --workspace -- --list`; 3,933 passed; 53 `#[ignore]` (composed Postgres suites) |
| Golden fixtures | Aggregate SHA-256 `cc0e6e5b228c465f16d5b3a18d5a014ec37e3913660d90ebf86382ea2f2134e9` over 292 files under `crates/**/tests/fixtures/*`, sorted by path |
| Representative output | `quantrule help`: 111 lines, SHA-256 `d6e4006cf35b95ce2c80f9c8a0748188bdca0a1e4c185b43b3cb1768f2b187ba` |
| Gates | Full `tools/gate.sh` PASS, exit 0: fmt, clippy, 3,933 passed, rustdoc, and 36 checkers |
| Repository size | 975 tracked Rust files; 310,362 lines; 752 `src` files, 221 integration test files, 2 other |

### Scorecard

| Metric | Before |
|---|---|
| Rust source files, all tracked | 975 |
| Rust source lines, all tracked | 310,362 |
| Rust `src` files / lines | 752 / 242,471 |
| Files over 600 / 800 / 900 / 990 lines, hand-maintained | 149 / 68 / 29 / 1 |
| Files over 600 / 800 / 900 / 990 lines, including the generated table | 150 / 69 / 30 / 2 |
| Test files within 10 lines of the 1,000-line cap | 3 (`stage_conformance.rs` 994, `accounts.rs` 992, `stages.rs` 990) |
| Test files within 50 lines of the cap | 8 |
| `pub` / `pub(crate)` items | 7,197 / 680 |
| Tracked Markdown documents / lines | 1,416 / 177,921 |
| Tracked config-family files | 2,438 |
| AI transparency logs / execution plans / improvement records / reports | 607 / 244 / 108 / 73 |
| Commit touches since 2026-09-01: `routes/runs.rs` / `backtest/worker.rs` / `gateway/tests/accounts.rs` / `stage_conformance.rs` / `stages.rs` | 35 / 11 / 8 / 10 / 10 |
| Commit touches since 2026-11-29: `routes/runs.rs` / `backtest/worker.rs` / `gateway/tests/accounts.rs` / `stage_conformance.rs` / `stages.rs` | 17 / 4 / 8 / 5 / 4 |

## Findings

| ID | Impact | Area | Finding | Evidence | Principle | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| REF-2026-12-06-01 | Medium | tests | The evidence stage conformance suite is 994 lines, six lines below the hard cap, and its shared body is one 527-line function | `wc -l crates/quantrule-evidence-service/tests/stage_conformance.rs` 994; `run_conformance` `:87`-`:614`; 4 `#[tokio::test]`, 3 ignored at `:688`, `:722`, `:836`; 5 commits since 2026-11-29 | atomicity, testability, readability | A / B / C | A | File-size gate; the same 4 tests and 3 ignores; full gate | Refactored | [#1493](https://github.com/quant-rule/quant-rule/issues/1493), [#1498](https://github.com/quant-rule/quant-rule/pull/1498) |
| REF-2026-12-06-02 | Medium | tests | The gateway account test file is 992 lines, eight lines below the hard cap, and mixes four account families | `wc -l crates/quantrule-gateway/tests/accounts.rs` 992; 23 `#[tokio::test]`; fixtures `:123`-`:306`; tests `:307`-`:992`; 8 commits since 2026-11-29 (all in the accounts cycle) | atomicity, readability | A / B / C | A | File-size gate; the same 23 tests; full gate | Refactored | [#1494](https://github.com/quant-rule/quant-rule/issues/1494), [#1499](https://github.com/quant-rule/quant-rule/pull/1499) |
| REF-2026-12-06-03 | Medium | tests | The evidence stage route test file is 990 lines, ten lines below the hard cap, and mixes submission, lifecycle, and artifact families | `wc -l crates/quantrule-evidence-service/tests/stages.rs` 990; 16 `#[tokio::test]`; submission `:27`-`:465`; lifecycle `:466`-`:889`; artifacts `:582`-`:724`; delete `:919`-`:990`; helpers `:890`, `:904` | atomicity, readability | A / B / C | A | File-size gate; the same 16 tests; full gate | Refactored | [#1495](https://github.com/quant-rule/quant-rule/issues/1495), [#1500](https://github.com/quant-rule/quant-rule/pull/1500) |
| REF-2026-12-06-04 | Medium | evidence | The evidence runs route module is 906 production lines and mixes submission, lifecycle, and artifact serving; it changed 17 times in eight days | `wc -l crates/quantrule-evidence-service/src/routes/runs.rs` 908 (production 906); submission `:58`-`:438`; lifecycle `:439`-`:795`; artifacts `:796`-`:906`; 7 child modules already exist; 35 commits since 2026-09-01 | cohesion, atomicity, coupling | A / B / C | A | No runs module over 400; route table unchanged; runs and evidence suites; full gate | In progress | [#1496](https://github.com/quant-rule/quant-rule/issues/1496) |
| REF-2026-12-06-05 | Medium | backtest | The backtest worker is 967 lines and mixes the run sequence, the claim lease, failure/retry, artifact publication, and stage progress | `wc -l crates/quantrule-backtest-service/src/backtest/worker.rs` 967; `process` `:101`-`:588`; `LeaseHeartbeat` `:588`; failure/retry `:667`-`:812`; artifacts `:813`-`:928`; stage progress `:929`-`:966`; 4 commits since 2026-11-29 | cohesion, atomicity | A / B / C | A | No worker module over 600; `process` unchanged; worker and no-partial-publish tests; full gate | Triaged | Follow-up after this campaign |
| REF-2026-12-06-06 | Low | data | The dataset catalog keeps the store contract and the 366-line in-memory adapter in one module | `wc -l crates/quantrule-data-service/src/catalog.rs` 928 (production 575); trait `:87`; `MemoryCatalog` `:209`-`:575`; Postgres adapter `postgres.rs` 793; `docs/architecture/data-active-active.md:19` records the mix; 5 commits lifetime, 2 since 2026-11-29 | cohesion | A / B / C | B | File-size gate; the catalog and erase tests; no behavior change | Deferred | Human approved 2026-12-06 (plan D4) |
| REF-2026-12-06-07 | Info | Rust | Large-file distribution is a review trigger: 29 hand-maintained files exceed 900 lines, 68 exceed 800, and 149 exceed 600; most large files are one cohesive store, contract, validator, or aggregate | `structure --report`; largest are `research/ledger/postgres.rs` 990, `runtime/config.rs` 978, `backtest/worker.rs` 967, `deploy/check/remote.rs` 968, `validate/v3.rs` 963, `service-api/stage.rs` 982, `api/improvement.rs` 962; the actionable mixed files are REF-01 through REF-05 | size, cohesion | A / B | A | Review trigger; no file over 1,000 except the generated table and REF-01 | Open | Watch list; no action approved |

## Findings in detail

### REF-2026-12-06-01 — The evidence stage conformance suite is at the hard cap

- Expected invariant: a conformance suite grows by adding a case or a fixture
  helper, not by finding room under a hard size limit; the one shared contract
  body calls phase helpers that each fit on a screen.
- Observed: the file is 994 lines. `run_conformance` is one 527-line function
  (`:87`-`:614`). The helper block is `:27`-`:86`, the cited-stage retention case
  is `:615`-`:679`, and the four test entry points are `:680`, `:687`, `:721`,
  and `:835`; three of them are ignored without
  `QR_TEST_DATABASE_URL`. There are six lines of headroom; a single new
  assertion or fixture line count pushes the gate over 1,000.
- Structural cause: the shared suite was written as one linear body so the
  memory and Postgres stores execute the same sequence. The case and the
  storage-specific sweeps stayed in the same integration target, and the
  helpers were appended at the top rather than moved to a support module.
- Impact: Medium. The next conformance case cannot be added without splitting
  the file first, and the 527-line body makes a single assertion hard to locate.
  The fast gate still passes, but the file is one small edit from failing it.
- Affected contracts/docs: the stage store contract, the evidence stage
  conformance test, and the composed Postgres tier.
- Behavior risk: Low. This is test code. The store calls, their order, the
  assertions, and the ignored Postgres entry points must stay identical.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 994 lines; longest function 527 lines.
- Metric target: no test module over 600 lines; no shared helper over 200 lines;
  4 tests and 3 ignores unchanged.

#### Options

A. Keep `tests/stage_conformance.rs` as the integration target root. Move the
helpers to `tests/stage_conformance/support.rs`, move the cited-stage and sweep
tests to `tests/stage_conformance/sweep.rs`, and split `run_conformance` into
ordered phase helpers (`create`, `claim`, `complete`, `fail`, `cancel`,
`artifacts`) in `tests/stage_conformance/contract.rs`. The root calls
`contract::run_conformance` for the memory and Postgres entry points.
B. Move only the helpers and the sweep tests out, leaving the 527-line contract
body in a roughly 600-line root. This is the smallest diff and gives headroom,
but the long function remains.
C. Leave the file and accept that the next case must start with a split. This
does not remove the cost; it defers it to a change that also has to add a case.

#### Recommendation

A. The phase boundaries are already in the order the body executes, the support
and sweep split follows the existing `tests/` layout, and the 4-test contract is
unchanged. B is a valid fallback if the human prefers the smaller diff.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, `cargo test -p
quantrule-evidence-service --test stage_conformance`, the full workspace test
inventory (3,986), the same 4 test names and 3 ignores, the file-size checker,
and the full gate.

#### Links

Plan: [proposed four-cycle plan](../../execution-plans/2026-12-06/refactor-2026-12-06.md).

### REF-2026-12-06-02 — The gateway account tests are at the hard cap

- Expected invariant: a test file is named for the family it covers, and adding
  a sign-in, session, or token case edits that family's module rather than a
  992-line file shared by all of them.
- Observed: `crates/quantrule-gateway/tests/accounts.rs` is 992 lines with 23
  `#[tokio::test]` functions. The shared fixtures and request helpers are
  `:123`-`:306`; sign-in and profile scoping are `:307`-`:424`; single-use,
  rate-limit, legacy-owner, and claim tests are `:426`-`:669`; cookie, origin,
  agent-token, HTTPS, and sign-in-page tests are `:670`-`:841`; profile-count
  and token-mode tests are `:842`-`:992`. The file has eight commits since
  2026-11-29, all in the accounts cycle, and eight lines of headroom.
- Structural cause: the account work added cases to one integration file as each
  route arrived. The fixtures are at the top and the families are separated only
  by comments and position.
- Impact: Medium. The next account case fails the size gate. A failing test name
  does not predict which family owns it without reading the whole file.
- Affected contracts/docs: the gateway account HTTP contract, the accounts
  development overlay, and the gateway integration suite.
- Behavior risk: Low. Test-only. The same 23 test names, assertions, fixtures,
  and observable HTTP responses must remain.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 992 lines; 23 tests.
- Metric target: no module over 350 lines; 23 tests unchanged; the same
  family names.

#### Options

A. Keep `tests/accounts.rs` as the integration target root and add
`tests/accounts/{signin,limits,sessions,tokens,support}.rs`; move each test with
its family and the fixtures into `support.rs`. The root declares the modules.
B. Move only the cookie, agent-token, and token-mode tests (roughly 320 lines)
to `tests/accounts/tokens.rs`, leaving sign-in and limits in the root. This is
the smallest diff, but the root stays near 670 lines and the next sign-in case
repeats the pressure.
C. Leave the file and accept that the next account test must start with a split.

#### Recommendation

A. It matches the family boundaries that already exist and gives each family a
name. B leaves the structural cause in place.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, `cargo test -p quantrule-gateway
--test accounts`, the same 23 test names, the full workspace test inventory
(3,986), the file-size checker, and the full gate.

#### Links

Plan: [proposed four-cycle plan](../../execution-plans/2026-12-06/refactor-2026-12-06.md).

### REF-2026-12-06-03 — The evidence stage route tests are at the hard cap

- Expected invariant: stage submission, lifecycle, and artifact download have
  separate test modules; a new submission case does not edit the lifecycle and
  artifact cases.
- Observed: `crates/quantrule-evidence-service/tests/stages.rs` is 990 lines
  with 16 `#[tokio::test]` functions. Submission and derivation are
  `:27`-`:465`; lifecycle, failure, cancellation, and actions are `:466`-`:889`;
  artifact download is `:582`-`:724`; delete is `:919`-`:990`; the two shared
  helpers are `:890` and `:904`. The file has 4 commits since 2026-11-29 and ten
  lines of headroom.
- Structural cause: one integration target covers the whole stage surface, so
  every new stage case shares the file even when it has no setup in common with
  the others.
- Impact: Medium. The next stage case fails the size gate, and the three
  families are distinguishable only by line ranges.
- Affected contracts/docs: the stage HTTP contract, the stage lifecycle
  contract, and the explicability of a failing stage test.
- Behavior risk: Low. Test-only. The same 16 test names, assertions, and
  fixture setup must remain.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 990 lines; 16 tests.
- Metric target: no module over 450 lines; 16 tests unchanged.

#### Options

A. Keep `tests/stages.rs` as the integration target root and add
`tests/stages/{submission,lifecycle,artifacts,support}.rs`; move the 16 tests
with their families and the `stage_json`/`stage_list` helpers into `support.rs`.
B. Move only the artifact and delete tests (roughly 260 lines) to
`tests/stages/artifacts.rs`, leaving submission and lifecycle in the root. The
root stays near 730 lines.
C. Leave the file and accept that the next stage test must start with a split.

#### Recommendation

A. It gives the three families their own modules and removes the cap pressure
for the whole stage surface. B is a fallback if the human prefers the smallest
diff.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, `cargo test -p
quantrule-evidence-service --test stages`, the same 16 test names, the full
workspace test inventory (3,986), the file-size checker, and the full gate.

#### Links

Plan: [proposed four-cycle plan](../../execution-plans/2026-12-06/refactor-2026-12-06.md).

### REF-2026-12-06-04 — The evidence runs route module mixes three operation families

- Expected invariant: one route module owns one resource family, and a
  submission change does not edit the archive, erase, cancellation, or artifact
  handlers.
- Observed: `crates/quantrule-evidence-service/src/routes/runs.rs` is 906
  production lines. It holds the config validation and frozen-pack check
  (`:58`-`:159`), submission (`:160`-`:438`), listing (`:439`-`:484`),
  archive and erase (`:485`-`:700`), detail and cancellation (`:701`-`:795`),
  and artifact and digest serving (`:796`-`:906`). The child modules
  `annotations`, `artifact`, `compare`, `equity`, `references`, `report`, and
  `trades` are already split. The file changed 35 times since 2026-09-01 and 17
  times since 2026-11-29.
- Structural cause: the run route began as one module and its reporting and
  reference submodules were extracted as they grew. The submission, lifecycle,
  and artifact handlers stayed together because each is short enough to append.
- Impact: Medium. The file has 94 lines of headroom but the highest churn in the
  evidence service. A submission change and an erase change still share a
  module, so review scope is wider than the change.
- Affected contracts/docs: `docs/architecture/module-map.md:64` names
  `src/routes/` for the evidence service; the run HTTP contract and the run
  lifecycle tests.
- Behavior risk: Low if move-only. Route paths, registration order, methods,
  status codes, bodies, error strings, profile checks, and the frozen-pack rule
  must not change.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 906 production lines.
- Metric target: `runs.rs` under 150 lines; no runs module over 400; the route
  table unchanged.

#### Options

A. Split into `routes/runs/submit.rs` (`require_frozen_packs`, `model_version`,
`validated_config`, `submit_validated_pipeline`, `submit_pipeline_run`,
`submit_run`), `routes/runs/lifecycle.rs` (`list`, `archive`, `erase`,
`run_detail_view`, `parse_run_id`, `get`, `cancel`), and
`routes/runs/artifacts.rs` (`check_artifact_name`,
`artifact_content_type`, `get_run_artifact`, `get_run_digest`). Keep `runs.rs`
as the module root with the child declarations and re-exports.
B. Move only the submission path to `routes/runs/submit.rs`, leaving the
lifecycle and artifact handlers in the root. Smaller diff; the root stays near
530 lines and the next archive or artifact change still shares it with the
other family.
C. Leave the file and rely on the existing child modules. This does not address
the 17-commit churn or the mixed review scope.

#### Recommendation

A. The three groups are already separated by function and by comment-free
ordering, and the child module directory exists. B is a fallback if the human
prefers the smallest diff.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, the evidence run route and
integration tests, the full workspace test inventory (3,986), a byte-identical
representative response for submit, list, get, cancel, artifact, and digest,
the file-size checker, and the full gate. Review the diff with move detection
and stop on any logic edit.

#### Links

Plan: [proposed four-cycle plan](../../execution-plans/2026-12-06/refactor-2026-12-06.md).

### REF-2026-12-06-05 — The backtest worker mixes the run sequence with lease and artifact mechanics

- Expected invariant: the worker module reads as the run sequence; the claim
  lease, failure transition, and artifact publication are separate seams that a
  reader can open on their own.
- Observed: `crates/quantrule-backtest-service/src/backtest/worker.rs` is 967
  lines. `process` is `:101`-`:588` (487 lines). `LeaseHeartbeat` and `stopped`
  are `:588`-`:666`; `client_failure`, `verify_artifact_identity`, retry,
  exhaust, and fail are `:667`-`:812`; `remove_run_manifest`, `publish`,
  `merge_model_artifacts`, `publish_artifacts`, and `walk_paths` are
  `:813`-`:928`; `computed_stages` and `failed_stages` are `:929`-`:966`. The
  file has 11 commits since 2026-09-01 and 4 since 2026-11-29; it has 33 lines
  of headroom.
- Structural cause: the worker was written as one module and the lease and
  artifact helpers were appended as the control-plane rules grew. The helper
  groups share only the `WorkerServices` and run-id inputs.
- Impact: Medium. The next lease or artifact rule has 33 lines of room, and the
  run sequence, the lease lifetime, and the CAS publication are reviewed
  together even when only one changes.
- Affected contracts/docs: the control-plane lease contract, the no-partial-
  publish rule, the worker retry test, and `docs/architecture/module-map.md:63`.
- Behavior risk: Low if move-only. The lease must still start before the run
  work and abort on drop; the retry, exhaust, and fail transitions must keep
  their order and status codes; the artifact identity guard and publish order
  must not change.
- Dependencies: none.
- Effort: Medium, one cycle and one PR.
- Metric before: 967 lines; `process` 487 lines.
- Metric target: no worker module over 600 lines; `process` unchanged; the
  worker, retry, and no-partial-publish tests unchanged.

#### Options

A. Split into `backtest/worker/lease.rs` (`LeaseHeartbeat`, `stopped`),
`backtest/worker/failure.rs` (`client_failure`, `retry_or_exhaust`, `exhaust`,
`fail`), and `backtest/worker/artifacts.rs` (`verify_artifact_identity`,
`remove_run_manifest`, `publish`, `merge_model_artifacts`,
`publish_artifacts`, `walk_paths`, `computed_stages`, `failed_stages`). Keep
`process`, the types, and `terminal` in `worker.rs`.
B. Move only the lease and the artifact helpers, leaving failure and retry in
the worker. This is the smallest diff and removes the largest two groups; the
worker stays near 700 lines.
C. Leave the file and re-scan at the next worker change. The 33-line headroom
means the next helper may already need a split.

#### Recommendation

A. The three groups have explicit boundaries and no shared mutable state beyond
the run id and services. B is a valid fallback if the human prefers the smallest
diff.

#### Verification

`cargo fmt`, `cargo clippy --all-targets`, `cargo test -p
quantrule-backtest-service`, the retry and no-partial-publish tests, the full
workspace test inventory (3,986), the file-size checker, and the full gate.
Review the diff with move detection and stop on any lease or transition change.

#### Links

Plan: [proposed four-cycle plan](../../execution-plans/2026-12-06/refactor-2026-12-06.md);
this finding is the first follow-up, not a campaign cycle.

### REF-2026-12-06-06 — The dataset catalog keeps its contract and memory adapter together

- Expected invariant: a store contract, its in-memory adapter, and its Postgres
  adapter are separate modules, as they are for the evidence stage and run
  stores.
- Observed: `crates/quantrule-data-service/src/catalog.rs` is 928 lines, 575 of
  them production. The `DatasetCatalog` trait is `:87`; `MemoryCatalog` and its
  object gate are `:209`-`:575`; the inline tests are `:576`-`:928`. The
  Postgres adapter is the separate `crates/quantrule-data-service/src/postgres.rs`
  (793 lines). `docs/architecture/data-active-active.md:19` explicitly records
  that `catalog.rs` holds the trait, `DatasetInsert`, `ObjectGuard`, and the
  memory catalog.
- Structural cause: the catalog was written first with its reference memory
  implementation; the Postgres implementation arrived in its own file.
- Impact: Low. The production part is under the 600-line scan trigger, the file
  is stable (5 commits lifetime, 2 since 2026-11-29), and the documentation
  names the mix. The cost is reading the memory adapter to change the contract,
  and the pattern differs from the evidence stores.
- Affected contracts/docs: `docs/architecture/data-active-active.md`,
  `docs/architecture/module-map.md:61` and `:78`.
- Behavior risk: Low if move-only; the object guard and erase transaction order
  must not change.
- Dependencies: none.
- Effort: Small.
- Metric before: 575 production lines; 928 including tests.
- Metric target: `catalog.rs` under 250; `catalog/memory.rs` under 400.

#### Options

A. Convert `catalog.rs` into `catalog/mod.rs` (trait, types, errors) and
`catalog/memory.rs` (`MemoryCatalog`, `MemoryInner`, the object guard, and the
memory tests). Update the two architecture references.
B. Leave the module as the documented reference implementation, and split it
only if it changes twice in one cycle or a second contract consumer appears.
C. Move only `MemoryInner` and the object guard, leaving the memory store in the
contract file. This reduces the file but not the mixed responsibility.

#### Recommendation

B. The production part is below the scan trigger, the module is stable, and the
documentation records the design. A is available when the catalog next changes;
splitting a stable reference implementation for the count alone would violate
the size rule's intent.

#### Verification

No action. If A is taken: `cargo test -p quantrule-data-service`, the catalog,
erase, and object-guard tests, a byte-identical erase and reference response,
`check_links`, and the full gate.

#### Links

Plan: none; follow-up.

### REF-2026-12-06-07 — Large-file distribution is a review trigger

- Expected invariant: the 1,000-line cap is a prompt to look, not a packing
  target. Cohesive modules are not split for the count.
- Observed: 29 hand-maintained Rust files exceed 900 lines, 68 exceed 800, and
  149 exceed 600. The largest production files are
  `research/ledger/postgres.rs` 990, `runtime/config.rs` 978,
  `backtest/worker.rs` 967, `deploy/check/remote.rs` 968,
  `validate/v3.rs` 963, `service-api/stage.rs` 982, `api/improvement.rs` 962,
  `model/progression/leg.rs` 958, and `deploy/render/infra.rs` 953. Most are one
  cohesive store, contract aggregate, validator, or renderer. The test tier is
  denser: 12 integration test files exceed 900 lines, and 8 are within 50 lines
  of the cap. Only the generated `shell/src/command/generated.rs` exceeds 1,000
  and is exempt and contract-checked.
- Structural cause: the repository has grown from 846 to 975 Rust files and
  from 3,544 to 3,986 tests since the 2026-11-29 assessment; the test files grew
  with the accounts and stage surfaces.
- Impact: Info. REF-01 through REF-05 are the files with mixed
  responsibilities or imminent cap pressure. The rest are watch-list items.
- Recommendation: no action beyond REF-01 through REF-05. Treat 600 as a
  review trigger; do not split a cohesive file for the count. Re-scan after the
  campaign and reconsider the next test tier (the 985-, 980-, and 974-line
  files) if they gain another case.

## Examined and not findings

| Area | Observation |
|---|---|
| Crate dependency graph | 19 workspace crates, one-way and acyclic. `check_structure` passes the purity, naming, layout, and data-allowlist rules; the gateway's `service_boundary.rs` remains the guard. |
| Engine purity | The purity scan passes. No engine module reads the clock, the filesystem, the network, or an unseeded random source. |
| Test discipline | 3,986 tests listed; 3,933 passed; 53 composed Postgres tests are explicitly ignored. No test was removed or weakened by this assessment. Golden fixtures are unchanged. |
| Panic hygiene | The structural report's 1,991 `unwrap`/`expect` count includes inline `#[cfg(test)]` modules. The production count is 60, almost all mutex/object-store lock guards with a message or rustdoc examples; no new production panic path was found in the reviewed modules. `#![forbid(unsafe_code)]` holds; no `unsafe` block is used. |
| `#[allow]` attributes | 36, mostly `clippy::too_many_arguments` on the extended-event shared helpers and `clippy::type_complexity`; no new blanket allow was added by this assessment. |
| Banned module names | None under `crates/`. |
| Dependencies | No new dependency is proposed; `Cargo.toml` and `Cargo.lock` are unchanged. |
| Shell structure | `command/generated.rs` is 5,710 lines of generated, contract-checked data. The hand-written shell files are `command/types.rs` 714, `tests/support/default_routes.rs` 905 (a route fixture), `command/parse/mod.rs` 616, and smaller modules; no mixed-responsibility module at the shell scale. |
| Gateway structure | The 2026-11-29 split held: `server/mod.rs` 239, `server/http.rs` 294, `server/routes.rs` 156, `server/probe.rs` 163, and one proxy module per upstream. The largest gateway file is `auth/store.rs` 880 (production 557), one account-store trait with its memory adapter; it is below the production scan trigger and not a finding. |
| Browser client | 148 TypeScript/Svelte files, 30,211 lines. The largest hand-written components are `ResearchPanel.svelte` 926 and `SimulationChart.svelte` 894; both are single-screen renderers with their helpers extracted under `research` and `chart`, and no mixed-responsibility component was found at the shell scale. `clientParity.test.ts` 971 is a parity table. |
| Documentation checkers | `doc-length`, `links`, `terms`, `workflows`, `command-surface`, and `registry` all pass. The module map and data-active-active references match the current files except where the planned splits will require an update. |
| Historical records | 607 AI logs, 244 plans, 108 improvement records, and 73 reports remain governed evidence; no new finding. |
| Prior deferred decisions | The 2026-11-20 and 2026-11-29 `Deferred`/`Won't refactor` decisions stand; this assessment does not reopen them. REF-2026-11-29-06 (path-validation phases) and REF-2026-11-29-08 (large-file watch) remain closed. |

## Prior findings

The 2026-11-29 campaign is closed. Its verified findings still hold at this
baseline: the gateway, data route, and deploy test splits are in place; the
release checker is split; the six `failure` copies and five `request_profile`
copies are now the single `quantrule_runtime::http` pair, with the gateway's
async profile lookup kept separate; the `AGENTS.md` crate list matches
`ls crates`. The three `#[ignore]` sweep tests are new composed-tier cases, not a
weakening. REF-2026-11-29-06 and REF-2026-11-29-08 were closed by the human and
are not reopened.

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
- The 1,000-line rule is a gate, not a proof of cohesion. REF-06 is recorded
  as a Low finding precisely because the production file is below the scan
  trigger and the design is documented.

## Campaign recommendation

A four-cycle campaign, one seam per cycle and one PR per seam:

| Cycle | Finding | Seam | Named metric |
|---|---|---|---|
| 1 | REF-2026-12-06-01 | Evidence stage conformance test: phase helpers, support, and sweep modules | 994 lines to no module over 600; 4 tests and 3 ignores unchanged |
| 2 | REF-2026-12-06-02 | Gateway account tests: sign-in, limits, sessions, tokens, and support modules | 992 lines to no module over 350; 23 tests unchanged |
| 3 | REF-2026-12-06-03 | Evidence stage route tests: submission, lifecycle, artifacts, and support modules | 990 lines to no module over 450; 16 tests unchanged |
| 4 | REF-2026-12-06-04 | Evidence runs route: submit, lifecycle, and artifact modules with a thin root | 906 production lines to a root under 150 and no module over 400 |

Campaign cap: 4. REF-2026-12-06-05 (backtest worker) is the first follow-up and
becomes a new cycle or campaign after this one is verified. REF-2026-12-06-06
(catalog) is deferred. REF-2026-12-06-07 is a watch-list item.

The equivalence contract for every cycle: no test removed, skipped, weakened,
or renamed without a recorded mapping; the test inventory stays 3,986; the
golden fixture aggregate stays `cc0e6e5b...`; the `help` hash stays
`d6e4006c...`; no route, command, status code, header, body, error string,
schema, or fixture changes; no dependency or `Cargo.toml`/`Cargo.lock` change;
the full gate passes before and after.

## Approval (2026-12-06)

The human approved all four decisions on 2026-12-06:

1. D1: the four-cycle campaign above.
2. D2: the plan filename
   `docs/execution-plans/2026-12-06/refactor-2026-12-06.md` and the worktree
   slug `refactor-2026-12-06`.
3. D3: one `Behaviour Claim` issue per cycle: #1493, #1494, #1495, and #1496.
4. D4: REF-2026-12-06-05 is the first follow-up, REF-2026-12-06-06 is
   `Deferred`, and REF-2026-12-06-07 is a watch-list item.

The plan is `Approved`; implementation proceeds in cycle order.
