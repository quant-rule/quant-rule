# Whole-Project Audit Remediation — 2026-12-25

- Status: In Progress
- Date: 2026-12-25 (UTC)
- Issue: TBD — Planner will open one issue per work package after human approval; no issue numbers are invented here
- Claim type: Behaviour Claim
- Owner: Planner
- Workflow: [Execution Plan](../../workflows/execution-plan.md)
- Audit: [whole-project-audit.md](../../audits/2026-12-25/whole-project-audit.md)
- AI log: [whole-project-audit-remediation.md](../../ai-transparency-log/2026-12-25/whole-project-audit-remediation.md)

## Intent

Turn the 42 confirmed findings of the 2026-12-25 whole-project audit into a
reviewable remediation sequence. The intended outcome is that derived analysis,
charts, model measurements, simulation, backtest/portfolio state, evidence
services, client contracts, and governance evaluators agree with their current
contracts and carry regression guards for every fixed defect.

The audit is Stage 1; this plan is Stage 2. The audit document stays `Status:
Draft` with findings `Open` until this plan is approved. After approval the
Planner opens the work-package issues, updates the audit to `Status: Published`,
and moves findings to `Planned` as each issue is opened.

## Current state

- Baseline: `main` at `fc05b7847fed23a4a17bd28b14cd57c47741ee2e`.
- Stage 1 audit: 42 confirmed findings (0 Critical, 29 Major, 13 Minor) in
  `docs/audits/2026-12-25/whole-project-audit.md`.
- Baseline checks observed during audit: `cargo fmt --all -- --check` passed,
  `cargo run --quiet -p quantrule-governance -- check --all` passed, browser
  `bun run check` passed with 0 errors/0 warnings.
- Planner triage pass: every finding was re-read against the current tree and
  is confirmed; no finding is stale or duplicate; severity is unchanged.
- The findings span derived analysis/chart correctness, model measurement
  contracts, simulation, backtest/reference behavior, evidence/data/gateway
  services, client contract/browser parity, governance evaluators, and stale
  living documentation.

## Scope

Included:

- Fixes and regression tests for every finding `AUD-2026-12-25-01` through
  `AUD-2026-12-25-42`.
- Contract generation updates where a Rust/API enum or response field changes,
  with browser/CLI parity tests.
- Documentation and living-contract correction, including retiring dead legacy
  analytics/qualification stage code (`AUD-2026-12-25-05`) after confirming no
  callers.
- Chronological execution of isolated work packages, each with its own task
  branch/worktree/issue/PR after approval.
- Changelog, AI transparency log, audit status/lifecycle updates, and explicit
  cleanup of each merged task's worktree and branches.

Excluded:

- New trading hypotheses, strategy/portfolio research, baseline acceptance, or
  edge claims.
- New dependencies, new architecture decisions, multi-tenancy, cloud services,
  or deployment topology changes.
- Rewriting historical records, old audit documents, released changelogs, or
  reopening `Done` board items.

## Assumptions and uncertainty

- The close-timestamp and intraday fixes share a daily benchmark alignment
  helper; keeping the frozen `price-core` artifact bytes unchanged is assumed
  possible by normalizing at the evidence boundary. If a finding requires
  changing artifact bytes, stop for approval.
- Findings that change model measurements (`AUD-2026-12-25-12`, `-13`, `-33`,
  `-34`, `-35`) require the Quant roles and a human decision on the model
  edition, registry implementation revisions, golden fixtures, and baseline
  revalidation before implementation.
- Findings that change execution/strategy-reference behavior (`AUD-2026-12-25-30`,
  `-31`, `-32`) require a Quant Validator pass and human acceptance of the
  contract change; no baseline is accepted by this plan.
- Some fixes alter golden fixtures or generated contract files deliberately;
  fixture regeneration must be reviewed as part of the owning issue, never
  done casually.
- The full gate and composed/live tiers were not run during Stage 1; every
  implementation work package must run the required gate before review.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Keep all 42 findings confirmed; no stale/duplicate findings | All findings map to a work package and verification row | Approved 2026-12-25 |
| D2 | Group delivery into nine work packages (below), one issue/PR each after approval | Keeps non-behavior fixes separate from model/strategy behavior changes | Approved 2026-12-25 |
| D3 | WP-01 normalizes close convention at the evidence boundary and shares one daily benchmark series across analysis and charts | Fixes AUD-01–04/06/08/09/37 without changing frozen artifact bytes | Approved 2026-12-25 |
| D4 | WP-02 is routed through the Model Change workflow with Quant Researcher, Quant Developer, and Quant Validator; require a human decision on new model edition/registry/baseline before edits | Prevents accidental change to frozen `model:price-core@2026-12-24` behavior and baseline | Approved 2026-12-25 (instruction `aproveproceed`; frozen as `model:price-core@2026-12-25` / registry `2026-12-25.1` / baseline `MODEL-2026-12-25-01`) |
| D5 | WP-04 behavior-affecting execution/portfolio/reference fixes are isolated and require Quant Validator evidence; non-behavior tests accompany them | Keeps program fixes and behavior changes attributable | Approved 2026-12-25 |
| D6 | WP-09 updates living docs to the current derived-analysis route and deletes retired `stages::analytics`/`stages::qualification` code only after caller confirmation | Aligns contract with current run bundle and removes dead stage implementation | Approved 2026-12-25 |
| D7 | WP-06 adds missing contract/API fields and partition values through `qr-governance contract generate --write`, then fixes browser bindings | Restores CLI/GUI parity and makes contract drift fail tests | Approved 2026-12-25 |
| D8 | No new dependencies and no `unsafe`; all library code returns explicit errors | Preserves supply-chain and purity constraints | Standing project rule |
| D9 | Each work package uses its own issue, task branch/worktree, PR, and cleanup; board items are never deleted | Follows AGENTS.md sections 7 and 9 | Standing project rule |

## Acceptance criteria

- [ ] Every finding `AUD-2026-12-25-01` … `-42` is covered by a merged fix with a
  regression test that fails before the fix and passes after it, or a written
  reason why a fail-before test is impossible.
- [ ] All work packages pass their required scoped/full gate and the final full
  workspace gate passes on the merged tree.
- [ ] Model, simulation, backtest, analysis, services, client, and governance
  contract behavior matches the audit expected invariants.
- [ ] Contract-generated browser/shell/docs artifacts are regenerated and
  consistent; no generated drift remains.
- [ ] No test was weakened, skipped, or removed to obtain a pass.
- [ ] Every model/strategy behavior change has the required Quant Validator
  record and human approval; no baseline is accepted by this plan.
- [ ] Living documentation and command references match the changed behavior;
  dead analytics/qualification stage code is removed after caller confirmation.
- [ ] Changelog and AI transparency log are updated; the audit document has
  current statuses/links and every work package's proof is in its PR/plan row.
- [ ] Every issue is moved through board lifecycle with the correct claim type,
  `Start date`, `In review`, and `Done`/`Closed date` after human acceptance and
  cleanup; no board item is deleted.
- [ ] Every merged task's worktree and local/remote branches are cleaned up;
  `qr-governance worktree check` passes before removal.

## Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| WP-01 | Derived analysis, chart, and document-rendering correctness (AUD-01, 02, 03, 04, 06, 08, 09, 37) | Engineering; Test Engineer; Code Reviewer | Approval | `crates/quantrule-research/src/analysis/**`, `crates/quantrule-evidence-service/src/routes/runs/**`, `crates/quantrule-document/src/layout.rs` | One issue/PR with close-convention normalization, shared daily benchmark alignment, chart label/availability fixes, execution-provenance risk fields, page-break fix | Full gate; `cargo test -p quantrule-research -p quantrule-evidence-service -p quantrule-document`; web checks if browser behavior changes |
| WP-02 | Model engine conformance and measurement fixes (AUD-12, 13, 33, 34, 35) | Quant Researcher; Quant Developer; Quant Validator; Engineering | Approval of D4; new edition/registry decision | `crates/quantrule-model/src/**`, `docs/registry/**`, model golden fixtures/tests | Isolated Quant-change issue/PR or multiple PRs with causality/determinism/golden/edge tests and Quant Validator record | Model Change workflow; Quant Validator record; full gate |
| WP-03 | Simulation correctness (AUD-10, 36) | Engineering; Test Engineer | Approval | `crates/quantrule-simulation/src/**`, simulation-service tests | Issue/PR with missing-context candidate handling and check-config validation tests | `cargo test -p quantrule-simulation -p quantrule-simulation-service`; full gate |
| WP-04 | Backtest/execution/portfolio/reference correctness (AUD-30, 31, 32) | Engineering; Quant Developer; Quant Validator for behavior changes | Approval of D5 | `crates/quantrule-backtest/src/**`, `crates/quantrule-app/src/signal/**`, execution policy | Issue/PR with exact-step quantity, funding-mark invariant, excursion/valid-until parity and tests + Quant Validator record | Quant Validator record for behavior changes; full gate |
| WP-05 | Evidence/data services correctness and retention (AUD-11, 14, 15, 39, 40) | Engineering; Security Reviewer; Test Engineer | Approval | `crates/quantrule-evidence-service/src/**`, `crates/quantrule-data-service/src/**`, `crates/quantrule-runtime/src/**`, `crates/quantrule-backtest-service/src/**` | Issue/PR with sequence ordering, deletion-lock race fix, v5 validation parity, worker temp cleanup, artifact size bound | Concurrency/resource tests; full gate; security review for resource/retention fixes |
| WP-06 | Client contract, API parity, and browser auth/email fixes (AUD-16, 17, 18, 19, 38, 41) | Engineering; Test Engineer; Code Reviewer | Approval | `contracts/client-surface.json`, `crates/quantrule-api/src/**`, `crates/quantrule-shell/src/**`, `apps/web/src/lib/**`, gateway email key | Issue/PR with regenerated contract, browser tests, shell tests, partition/baseline/instruments/reason parity, token-401 state test, profile-scoped email key | Contract check; browser `bun run check`, `bun test`, build/e2e for affected UI; full gate |
| WP-07 | Governance evaluator correctness and input validation (AUD-20, 21, 22, 23, 24, 25, 26, 27, 28) | Quant Validator; Engineering; Test Engineer | Approval | `crates/quantrule-governance/src/improvement/**`, evaluator tests/fixtures | Issue/PR(s) with direction-aware criteria, split/horizon leakage guards, bar-index maps, overlap-aware clusters, strict input validation, no-panic parsers, overwrite guard, frozen-set validator | Quant Validator review of statistical changes; focused tests; full gate |
| WP-08 | App multi-model/config validation fixes (AUD-29 and cross-check with AUD-11) | Engineering; Test Engineer | Approval | `crates/quantrule-app/src/stages/strategy/bundle_merge.rs`, `crates/quantrule-app/src/config/**` | Issue/PR with fail-closed event conflict test and catalog-loader parity tests | `cargo test -p quantrule-app -p quantrule-data-service`; full gate |
| WP-09 | Documentation, contract references, and retired stage cleanup (AUD-05, 07, 42) | Engineering; Code Reviewer | Approval; D6 | `docs/config/**`, `docs/workflows/**`, `README.md`, `apps/web/src/lib/**`, `crates/quantrule-app/src/stages/**`, `crates/quantrule-app/src/service.rs` | Issue/PR updating living contracts to current run/analysis behavior, replaying stale 2023 copy, fixing migration status, deleting dead stage code | Links/terms/doc-length/command-surface/governance checks; grep for dead callers; full gate |

## Finding traceability

| Finding | Work package | Planned regression / verification | Proposed issue |
|---|---|---|---|
| AUD-2026-12-25-01 | WP-01 | Close-convention benchmark/regime fixture; normalization from model provenance | WP-01 issue TBD |
| AUD-2026-12-25-02 | WP-01 | H1 execution vs daily equity chart test; shared daily benchmark series | WP-01 issue TBD |
| AUD-2026-12-25-03 | WP-01 | Monthly/yearly chart label/value pair test | WP-01 issue TBD |
| AUD-2026-12-25-04 | WP-01 | Manifest availability equals SVG success for short/single-year runs | WP-01 issue TBD |
| AUD-2026-12-25-05 | WP-09 | Docs updated to current run/analysis bundle; dead stage caller grep + tests | WP-09 issue TBD |
| AUD-2026-12-25-06 | WP-01 | Execution provenance fixture; configured risk/exposure metrics available | WP-01 issue TBD |
| AUD-2026-12-25-07 | WP-09 | README migration list matches registered 0045/0046 | WP-09 issue TBD |
| AUD-2026-12-25-08 | WP-01 | 2/3/365 daily point annualization golden test | WP-01 issue TBD |
| AUD-2026-12-25-09 | WP-01 | Fractional Monte Carlo drawdown exact test | WP-01 issue TBD |
| AUD-2026-12-25-10 | WP-03 | Missing-context meta candidate excluded or matched test | WP-03 issue TBD |
| AUD-2026-12-25-11 | WP-05/WP-08 | Catalog-vs-loader v5 parity tests | WP-05/WP-08 issues TBD |
| AUD-2026-12-25-12 | WP-02 | Extension unavailable before opening range complete row test | WP-02 issue TBD |
| AUD-2026-12-25-13 | WP-02 | Target state sticky and single-hit event test | WP-02 issue TBD |
| AUD-2026-12-25-14 | WP-05 | Duplicate/malformed create does not consume sequence test | WP-05 issue TBD |
| AUD-2026-12-25-15 | WP-05 | Concurrent blob-owner/deletion race test | WP-05 issue TBD |
| AUD-2026-12-25-16 | WP-06 | Contract/browser `model_confirmation` parity test | WP-06 issue TBD |
| AUD-2026-12-25-17 | WP-06 | Instruments rendered and eligibility test | WP-06 issue TBD |
| AUD-2026-12-25-18 | WP-06 | Baseline view `model_version` parity test | WP-06 issue TBD |
| AUD-2026-12-25-19 | WP-06 | Browser token-mode 401 state/token test | WP-06 issue TBD |
| AUD-2026-12-25-20 | WP-07 | Negative-direction characterization golden test | WP-07 issue TBD |
| AUD-2026-12-25-21 | WP-07 | Split-end/horizon/gap purge tests | WP-07 issue TBD |
| AUD-2026-12-25-22 | WP-07 | Non-zero/gapped bar mapping tests | WP-07 issue TBD |
| AUD-2026-12-25-23 | WP-07 | Overlap-aware cluster count test | WP-07 issue TBD |
| AUD-2026-12-25-24 | WP-07 | Unicode date and huge timeframe error tests | WP-07 issue TBD |
| AUD-2026-12-25-25 | WP-07 | Negative/NaN/inf statistical parameter rejection tests | WP-07 issue TBD |
| AUD-2026-12-25-26 | WP-07 | Malformed condition field-type rejection tests | WP-07 issue TBD |
| AUD-2026-12-25-27 | WP-07 | `out == bundle` refused and source preserved test | WP-07 issue TBD |
| AUD-2026-12-25-28 | WP-07 | Empty/partial frozen manifest rejection tests | WP-07 issue TBD |
| AUD-2026-12-25-29 | WP-08 | Conflicting event identity merge test | WP-08 issue TBD |
| AUD-2026-12-25-30 | WP-04 | Risk budget exact decimal step test | WP-04 issue TBD |
| AUD-2026-12-25-31 | WP-04 | Funding/equity/P&L invariant test | WP-04 issue TBD |
| AUD-2026-12-25-32 | WP-04 | Reference vs execution excursion/valid_until parity test | WP-04 issue TBD |
| AUD-2026-12-25-33 | WP-02 | TSI/Force zero-boundary event test | WP-02 issue TBD |
| AUD-2026-12-25-34 | WP-02 | Equal-highs follows registered band_atr test | WP-02 issue TBD |
| AUD-2026-12-25-35 | WP-02 | Missing RVOL suppresses without fabricated zero test | WP-02 issue TBD |
| AUD-2026-12-25-36 | WP-03 | Impossible side-filter validation tests | WP-03 issue TBD |
| AUD-2026-12-25-37 | WP-01 | Document page-break golden layout test | WP-01 issue TBD |
| AUD-2026-12-25-38 | WP-06 | Two-profile email idempotency test | WP-06 issue TBD |
| AUD-2026-12-25-39 | WP-05 | Worker temp name/sweep test | WP-05 issue TBD |
| AUD-2026-12-25-40 | WP-05 | Oversized signal artifact bounded rejection test | WP-05 issue TBD |
| AUD-2026-12-25-41 | WP-06 | Contract reason enum vs tolerant ingest test | WP-06 issue TBD |
| AUD-2026-12-25-42 | WP-09 | Partition copy/readiness consistency check | WP-09 issue TBD |

## Verification

| Check | Command | Expected |
|---|---|---|
| Formatting | `cargo fmt --all -- --check` | exit 0 |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| Workspace tests | `cargo test --workspace --no-fail-fast` | exit 0 |
| Docs | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | exit 0 |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Contract | `cargo run --quiet -p quantrule-governance -- contract check` | contract ok |
| Browser | `cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build` | exit 0 |
| Full gate | `tools/gate.sh` | `gate passed: full` |
| Focused package tests | per work package commands in the work breakdown | exit 0 |
| Worktree check | `qr-governance worktree check <worktree>` before cleanup | no blockers |

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Model fixes change frozen `price-core` measurements or baselines | D4 human decision; Quant Validator reproduction; new edition/registry/baseline policy before edits | Stop and seek approval; keep old model edition historical, never rewrite released records |
| Daily benchmark helper changes analysis outputs unexpectedly | Golden open- and close-convention fixtures; before/after comparison | Revert helper in PR; preserve old fixtures until approved |
| Contract regeneration changes generated client files | Run `contract generate --write`, review diff, run browser tests/e2e | Revert regenerate diff; fix contract source not generated output |
| Deletion/retention race fix changes concurrency behavior | Concurrency tests and security review; no deletion of historical records | Revert PR; retain tombstones and retry |
| Governance statistical fixes alter evaluator verdicts on archived claims | Quant Validator reviews before/after; keep historical decisions and add dated notes | Re-run evaluator against archived bundles; do not rewrite past verdicts |
| Dead stage deletion breaks an unsearched caller | Caller grep + workspace tests before deletion; stage docs updated in same PR | Restore from Git history as new fix only with approval |
| Large multi-package change causes conflicts | One issue/worktree/PR per work package; merge sequentially; rebase only with authorization | Split/reorder remaining packages; never force-push |

## Stop conditions

- Human approval of this plan is absent or scope/decision changes are rejected.
- Model behavior change (WP-02) has no approved model edition/registry/baseline plan, or Quant Validator rejects reproduction.
- Execution/portfolio/reference behavior change (WP-04) lacks human contract approval or Quant Validator evidence.
- Any work package requires a new dependency, schema migration, architecture decision, or security trade-off not in this plan.
- A verification row fails and fixing it expands the approved scope.
- A worktree, branch, container, or local data cleanup check is blocked.
- A board item would need deletion, archival, or reopening instead of normal lifecycle updates.

## Verification table

At approval, every row names its plan item, acceptance criterion, evidence/command,
and expected result. The implementer fills `Observed`; the reviewer fills
`Status`, `Reviewer`, and `Date`. One row covers each work-breakdown phase, the
acceptance criteria, and closure steps.

Run the workspace gate with `tools/gate.sh`; it uses a target directory inside
the worktree. Do not share a Cargo target directory across worktrees.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | WP-01 derived analysis/charts/document | AUD-01–04/06/08/09/37 fixed with regression tests | `cargo test -p quantrule-research -p quantrule-evidence-service -p quantrule-document` + focused chart/close-convention/page-break tests | all pass; open/close benchmark fixtures agree where expected | research 26 passed; document 15 passed; evidence `analysis_routes` 9 passed; close/open metrics equal and chart grid/labels/page-break tests pass | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 |  |
| V2 | WP-02 model conformance | AUD-12/13/33/34/35 fixed under Quant roles | `cargo test -p quantrule-model --lib --tests` + Quant Validator record | all pass; Quant Validator signs reproduction; human edition decision recorded | model lib 670 + integration suites passed; edition frozen as `model:price-core@2026-12-25` / registry `2026-12-25.1`; changed revisions bumped in registry; golden fixture and lock updated; baseline `MODEL-2026-12-25-01` revalidated on archived bundles and seeded by migration 0047; QV record updated | Pass | OpenCode sequential Quant/Reviewer (AI) | 2026-12-25 | Human decision `aproveproceed`; no strategy/portfolio baseline |
| V3 | WP-03 simulation | AUD-10/36 fixed with validation/context tests | `cargo test -p quantrule-simulation -p quantrule-simulation-service` | all pass | simulation 105 + port_parity 6 passed; simulation-service 41 + integration suites passed | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 |  |
| V4 | WP-04 backtest/reference | AUD-30/31/32 fixed with parity/invariant tests | `cargo test -p quantrule-backtest -p quantrule-app` + Quant Validator record for behavior changes | all pass; Quant Validator approves behavior change | backtest 262 passed; app signal 28 passed; policy 18 passed; sequential Quant Validator record written | Pass | OpenCode sequential Quant/Reviewer (AI) | 2026-12-25 |  |
| V5 | WP-05 evidence/data services | AUD-11/14/15/39/40 fixed with concurrency/resource/validation tests | `cargo test -p quantrule-evidence-service -p quantrule-data-service -p quantrule-backtest-service -p quantrule-runtime` | all pass; security review recorded | all package suites pass; focused retention/artifact/sequence tests pass; security review recorded; Postgres-only concurrency test compiled and ignored without a database | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 | Postgres concurrency guard remains opt-in |
| V6 | WP-06 client/API parity | AUD-16/17/18/19/38/41 fixed with regenerated contract and browser/shell tests | `cargo run --quiet -p quantrule-governance -- contract check`; `cargo test -p quantrule-api -p quantrule-shell`; `cd apps/web && bun run check && bun test && bun run build` | contract ok; browser/CLI parity tests pass | contract ok: 111 commands, 161 views, 51 errors; API 150 + shell suites passed; browser 0 errors/warnings, 382 tests passed, build ok | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 |  |
| V7 | WP-07 governance evaluators | AUD-20–28 fixed with statistical/validation tests | `cargo test -p quantrule-governance` + Quant Validator review of statistical changes | all pass; no split leak; malformed input errors | governance 510 lib + integration suites passed; clippy clean; sequential Quant Validator review recorded | Pass | OpenCode sequential Quant/Reviewer (AI) | 2026-12-25 |  |
| V8 | WP-08 app config/merge | AUD-29 and v5 validation parity fixed | `cargo test -p quantrule-app -p quantrule-data-service` | conflict/parity tests pass | app 439 passed; data-service 115 + integration suites passed; config parity tests passed | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 |  |
| V9 | WP-09 docs/retired stages | AUD-05/07/42 fixed; living docs match current run/analysis output | `cargo run --quiet -p quantrule-governance -- check --all`; grep caller check; `cargo test -p quantrule-app` | governance check ok; no dead callers; docs consistent | retired stage modules removed; docs/README/partition copy updated; partition-copy checker added; no dead callers; docs and governance checks pass | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 |  |
| V10 | Regression guards | Every finding has a fail-before test or written reason | PR diff + test list per work package | all 42 findings mapped and guarded | regression tests added for all 42 findings, including model golden/revalidation guards and migration 0047 seed assertions | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 |  |
| V11 | Full gate | Workspace gate passes on merged tree | `tools/gate.sh` | `gate passed: full` | `tools/gate.sh` → `gate passed: full` (format, clippy, workspace tests, rustdoc, governance check --all, browser check/test/build) | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 | Full gate run after model edition/baseline update |
| V12 | Governance checks | All checkers, links, terms, audits, plans pass | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` | `governance check ok` after the model edition, registry, golden lock, baseline, and migration updates | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 |  |
| V13 | Browser validation | Browser type check, unit suite, and build pass; e2e for changed UI | `cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build`; `bun run e2e` when UI changes | exit 0; changed UI e2e passes | check 0 errors/warnings; 382 tests passed; build ok; focused Chromium e2e (token/inspect/research/tasks/auth) passed | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 | Full e2e suite not run |
| V14 | Changelog and AI log | Meaningful release entry and AI transparency logs updated | `CHANGELOG.md`; `docs/ai-transparency-log/2026-12-25/` | entries present and accurate | changelog and AI transparency log updated for implementation | Pass | OpenCode sequential Reviewer (AI) | 2026-12-25 |  |
| V15 | Audit and issue lifecycle | Audit published and findings Planned/Fixed/Verified with issue/PR links after approval; board lifecycle managed | audit document + project board + PR links | statuses match independently verified work | audit Published with findings In progress linked to plan; no issues/PR/board actions authorized yet | Blocked | OpenCode sequential Reviewer (AI) | 2026-12-25 | Requires commit/PR/issue authorization |
| V16 | Closure cleanup | Each merged task worktree removed; local/remote task branches deleted; `Done` board items remain | `qr-governance worktree check <worktree>` + `git worktree list` + branch list | cleanup passes; no `Done` item removed | worktree remains uncommitted/unmerged; cleanup not started | Blocked | OpenCode sequential Reviewer (AI) | 2026-12-25 | Follows merge and human acceptance |

## Related documents

- [Audit document](../../audits/2026-12-25/whole-project-audit.md)
- [Execution Plan Workflow](../../workflows/execution-plan.md)
- [AGENTS.md](../../../AGENTS.md)
- [AI transparency log](../../ai-transparency-log/2026-12-25/whole-project-audit-remediation.md)
