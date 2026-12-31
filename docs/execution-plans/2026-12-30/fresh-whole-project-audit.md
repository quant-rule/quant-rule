# Fresh Whole-Project Audit Remediation

- Status: In Progress
- Date: 2026-12-30 (UTC)
- Issue: none (fresh audit work item; no issue number invented)
- Claim type: Behaviour Claim
- Owner: Orchestrator / Implementation Agent
- Workflow: [Execution Plan](../../workflows/execution-plan.md)
- Audit: [`docs/audits/2026-12-30/fresh-whole-project-audit.md`](../../audits/2026-12-30/fresh-whole-project-audit.md)
- Approval: Human, 2026-12-30 (UTC), instruction `APPROVE PROCEED`
- Exclusion: model-behavior findings `AUD-2026-12-30-86` and `-87` are routed to the
  separate proposed model-change plan `fresh-whole-project-model.md`; no model
  output, model edition, or registry claim changes are made by this plan.

## Intent

Remediate the program, client, tooling, test-evidence, documentation, and governance
findings from the fresh 2026-12-30 audit without mixing a model behavior change into
the same plan. The outcome is a tree whose high-impact code and client defects are
fixed, whose verification/governance checks fail closed, and whose current docs match
the implementation. Model behavior findings remain a separate Quant/model-edition
decision.

## Current state

The audit at baseline `9dd82ce4` records 33 findings: 11 Major and 22 Minor. Two Major
findings (`-86` CMF cross direction and `-87` measured-move identity) are model-behavior
changes requiring a new frozen model edition and Quant Validator record. The remaining
31 findings are program, client, tooling, test-evidence, documentation, and governance
defects in the current tree. The audit worktree is at
`/home/zantgo/Proyectos/quant-rule--audit-fresh-whole-project-2026-12-30`.

## Scope

Included:
- Fix all non-model findings `AUD-2026-12-30-88` through `AUD-2026-12-30-118`.
- Keep model behavior findings `-86` and `-87` out of code/registry/edition changes;
  reference them only in the separate model plan.
- Update audit finding statuses to `Triaged` (model) or `Planned` (this plan), and
  update this plan's verification table with observed evidence.
- Update `CHANGELOG.md` under `[Unreleased]` for meaningful fixes.

Excluded:
- Any model event/reading behavior change, registry revision, new model edition, or
  golden-fixture update (`AUD-2026-12-30-86`, `-87`).
- Commits, pushes, PRs, tags, deployments, board mutations, or branch cleanup.
- New dependencies or unrelated refactors.

## Assumptions and uncertainty

- The human instruction `APPROVE PROCEED` authorizes this program remediation plan;
  it does not authorize a model behavior change or a new future-dated model edition.
- Some audits require test/tooling updates (event coverage, golden evidence, checker
  behavior) without model output changes; those remain test/evidence fixes.
- Full workspace gate and browser tools may be expensive; targeted commands plus the
  governance checker are required, and unrun checks stay `Pending` rather than claimed.
- If a finding's recommended fix changes model behavior unexpectedly, stop and route
  it to the model plan rather than editing model outputs here.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Split program remediation from model behavior remediation | Keeps trading/model change out of the program branch per Audit Workflow | Human `APPROVE PROCEED` for program; separate model plan later approved `APPROVE PROCEED` 2026-12-30 |
| D2 | Fix governance checkers fail-closed rather than weakening checks | Missing/corrupt required inputs fail the gate | Plan approval |
| D3 | Keep historical model contract text and add a dated correction | Preserves append-only history per Audit Workflow | Plan approval |
| D4 | Do not commit/push/PR in this run | Git approval gates preserved | Human gate |

## Acceptance criteria

- All non-model findings `AUD-2026-12-30-88`..`-118` have code/docs/test fixes or are
  explicitly recorded as blocked with reason in the plan verification table.
- `qr-governance check --all` passes on the changed tree.
- Targeted Rust tests for changed crates, web check/unit/build, syntax/self-tests, and
  `cargo fmt --all -- --check` pass; full-gate limitations are stated.
- Audit findings `-88`..`-118` are `Fixed` after code/docs land (or remain `Planned`
  with a recorded blocker); `-86`/`-87` were initially `Triaged` and were later fixed under the separate model plan.
- Changelog and AI transparency log record the actual work and evidence.

## Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| 1 | Engine/API contract fixes: contrarian direction validation, manifest/digest duplicate validation, RFC3339 strict parser | Implementation + Test | Plan approved | `crates/quantrule-backtest/src/strategy/{event,claim}.rs`; `crates/quantrule-service-api/src/manifest.rs`; `crates/quantrule-api/src/digest.rs`; `crates/quantrule-evidence-service/src/governance/validate.rs` | code + unit tests | targeted `cargo test` |
| 2 | Services/gateway/deploy fixes: IPv6 loopback helpers, renderer symlink refusal, shell signal streaming fetch, governance fail-closed checkers, gate docs inputs | Implementation + Test + Security | Plan approved | `crates/quantrule-gateway/src/{config.rs,auth/mailer.rs}`; `crates/quantrule-deploy/src/render/{mod.rs,secrets.rs}`; `crates/quantrule-shell/src/{client.rs,command/artifact_commands.rs}`; `crates/quantrule-governance/src/{gate.rs,checks/*}` | code + tests | targeted `cargo test` + governance check |
| 3 | Test-evidence fixes: make 17-event construct test assert every emission, add checker rejection, address golden evidence with checked-in expectations/contract-safe tests, harden Rust test scanner | Implementation + Test | Phase 2 checker context | `crates/quantrule-model/src/events/extended/{domain_events.rs,tests*,row_*}`; `crates/quantrule-governance/src/checks/{rust_tests,verification,validation}.rs`; `docs/registry/{validation,verification}.json` as needed | tests/checker + manifests | targeted `cargo test` + `check --all` |
| 4 | Browser client fixes: record URL state, accounts signed-out state, simulation meta formatting, RunTrades max/full-export disclosure, research preflight race, history limit placeholder | Implementation + Test | Plan approved | `apps/web/src/lib/{WorkbenchPanel,StagePanel,SimulationRunsPanel,ConfigsPanel,DatasetsPanel,PacksPanel,connection.svelte.ts,connection.ts,ConnectionRemedy.svelte,SimulationMetaPanel,RunTrades,ResearchPanel,HistoryPanel,history.ts}` and tests | web changes + tests | `bun run check`, `bun test`, `bun run build` |
| 5 | Tooling/CI fixes: release workflow main-push run resolution, curl token header/config handling, remote.sh atomic secret writer | Implementation + Test + Security | Plan approved | `.github/workflows/release.yml`; `tools/{verify.sh,remote.sh,accounts/seed.sh,accounts/smoke.sh,env_file.sh,test_secrets.sh}` | scripts/workflow + self-tests | shell self-tests + syntax |
| 6 | Documentation/contract fixes: rule purity log10 exception, canonical digest wording, subtype/source docs, stage output fields, model contract addendum, model-portfolio attribution, research-swarm stale content, module-map path, AGENTS planes/Stage0, data-source links + link checker, manual troubleshooting error codes | Implementation + Docs | Plan approved | `AGENTS.md`; `docs/tutorials/*`; `docs/config/*`; `docs/workflows/*`; `docs/model/*`; `docs/architecture/*`; `docs/manual/*`; `data/sources/README.md`; `crates/quantrule-governance/src/checks/links.rs` | docs consistency | `check --all` + link/manual/term checks |
| 7 | Verification and records: run fmt/checker/targeted tests/web checks/shell self-tests, update plan verification table, audit finding statuses, changelog, AI log | Orchestrator / Test / Reviewer | Phases 1–6 | plan, audit doc, `CHANGELOG.md`, `docs/ai-transparency-log/2026-12-30/fresh-whole-project-audit.md` | evidence report | gate/check results |

## Traceability

| Finding | Phase | Issue/sub-issue | PR | Verification row |
|---|---|---|---|---|
| AUD-2026-12-30-88 | 2 | — | — | V2 |
| AUD-2026-12-30-89 | 4 | — | — | V4 |
| AUD-2026-12-30-90 | 5 | — | — | V5 |
| AUD-2026-12-30-91 | 2/6 | — | — | V2, V6 |
| AUD-2026-12-30-92 | 2 | — | — | V2 |
| AUD-2026-12-30-93 | 3 | — | — | V3 |
| AUD-2026-12-30-94 | 3 | — | — | V3 |
| AUD-2026-12-30-95 | 6 | — | — | V6 |
| AUD-2026-12-30-96 | 6 | — | — | V6 |
| AUD-2026-12-30-97 | 6 | — | — | V6 |
| AUD-2026-12-30-98 | 1 | — | — | V1 |
| AUD-2026-12-30-99 | 1 | — | — | V1 |
| AUD-2026-12-30-100 | 2 | — | — | V2 |
| AUD-2026-12-30-101 | 1 | — | — | V1 |
| AUD-2026-12-30-102 | 4 | — | — | V4 |
| AUD-2026-12-30-103 | 4 | — | — | V4 |
| AUD-2026-12-30-104 | 5 | — | — | V5 |
| AUD-2026-12-30-105 | 4 | — | — | V4 |
| AUD-2026-12-30-106 | 4 | — | — | V4 |
| AUD-2026-12-30-107 | 4 | — | — | V4 |
| AUD-2026-12-30-108 | 3 | — | — | V3 |
| AUD-2026-12-30-109 | 6 | — | — | V6 |
| AUD-2026-12-30-110 | 6 | — | — | V6 |
| AUD-2026-12-30-111 | 2 | — | — | V2 |
| AUD-2026-12-30-112 | 6 | — | — | V6 |
| AUD-2026-12-30-113 | 6 | — | — | V6 |
| AUD-2026-12-30-114 | 6 | — | — | V6 |
| AUD-2026-12-30-115 | 6 | — | — | V6 |
| AUD-2026-12-30-116 | 6 | — | — | V6 |
| AUD-2026-12-30-117 | 6 | — | — | V6 |
| AUD-2026-12-30-118 | 6 | — | — | V6 |

## Verification

| Check | Command | Expected |
|---|---|---|
| Format | `cargo fmt --all -- --check` | clean |
| Governance | `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Targeted Rust | `cargo test -p quantrule-api -p quantrule-service-api -p quantrule-backtest -p quantrule-governance -p quantrule-evidence-service -p quantrule-gateway -p quantrule-deploy -p quantrule-shell` | pass; environment-gated Postgres tests may remain ignored with reason |
| Web | `cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build` | pass |
| Scripts | `bash -n tools/*.sh deploy/multi-host/*.sh deploy/v3/*.sh .github/scripts/*.sh`; `bash tools/test_secrets.sh`; `bash tools/test_project_sync.sh`; `bash tools/test_verify.sh`; `bash tools/test_release_contract.sh` | pass |
| Full gate | `tools/gate.sh` | pass if run; otherwise explicitly unrun limitation |

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Program edits accidentally change model output | Do not edit model behavior code; keep `-86`/`-87` in separate plan | Revert accidental model code; route to model plan |
| Checker hardening rejects valid fixtures | Run `check --all` after each checker phase | Fix fixture/test, not weaken check |
| Web changes regress e2e | Run bun check/test/build; keep existing route helpers | Revert isolated component change |
| Shell streaming/download change risky | Reuse existing streaming pattern; add boundary tests | Revert client change |
| Full gate unavailable/slow | Run targeted commands and record exact unrun checks | Report `Pending`/limitation; do not claim pass |
| History/docs rewrite violates append-only | Add dated corrections/addenda; preserve historical text | Restore preserved text and annotate |

## Stop conditions

- Any required change alters model output, registry claim behavior, or frozen model identity.
- A new dependency, schema, or architecture decision is required.
- A test must be weakened or a fixture regenerated casually to pass.
- A verification command fails and the fix expands beyond this plan or into model behavior.
- A human approval gate (commit, push, PR, merge, release, board, model edition) is reached.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Phase 1 engine/API contract fixes | Contrarian validation, manifest/digest duplicates, strict RFC3339 parser fixed with regression tests | `cargo test -p quantrule-backtest -p quantrule-service-api -p quantrule-api -p quantrule-evidence-service` | tests pass | Full workspace tests pass; targeted contract tests and clippy pass | Pass | Sequential same-agent check (not independent) | 2026-12-30 |  |
| V2 | Phase 2 services/gateway/deploy/checker fixes | Shell signal streaming, IPv6 loopback, renderer symlink refusal, gate docs classifier, fail-closed checkers fixed | `cargo test -p quantrule-shell -p quantrule-gateway -p quantrule-deploy -p quantrule-governance`; `qr-governance check --all` | tests and checker pass | Full workspace tests pass; governance check --all, clippy, rustdoc, shell self-tests pass | Pass | Sequential same-agent check (not independent) | 2026-12-30 |  |
| V3 | Phase 3 test-evidence fixes | Event construct emission assertions, golden/evidence handling, Rust test scanner hardened | `cargo test -p quantrule-model`; `qr-governance check --all` | tests and checker pass | Full workspace tests pass including strengthened 17-event construct test and fixture-backed row golden tests; check --all ok | Pass | Sequential same-agent check (not independent) | 2026-12-30 |  |
| V4 | Phase 4 browser fixes | Route state, accounts state, meta format, trades export bound, research race, history label fixed | `cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build` | web checks pass | svelte-check 0 errors and 0 warnings; bun test 397 pass 0 fail; vite build pass | Pass | Sequential same-agent check (not independent) | 2026-12-30 |  |
| V5 | Phase 5 tooling/CI fixes | Release workflow filters push-main run; tokens not in curl argv; remote.sh uses safe writer | `bash -n ...`; `bash tools/test_secrets.sh`; `bash tools/test_release_contract.sh`; workflow assertion | scripts pass | bash -n pass; test_secrets, test_verify, test_project_sync, test_release_contract, tooling-checks pass | Pass | Sequential same-agent check (not independent) | 2026-12-30 |  |
| V6 | Phase 6 documentation/contract/link fixes | All listed docs corrected and link/manual/term/type checks pass | `qr-governance check --all`; docs link check | checker passes | governance check --all ok; link, manual, term, changelog checks pass | Pass | Sequential same-agent check (not independent) | 2026-12-30 |  |
| V7 | Verification/records | Plan table, audit statuses, changelog, AI log updated truthfully | `git diff --stat`; `qr-governance check --all`; `git status` | records updated; checker passes | Plan table, audit statuses, changelog and AI log updated; `tools/gate.sh` passed full | Pass | Sequential same-agent check (not independent) | 2026-12-30 |  |
| V8 | Closure / git gates | No commit/push/PR/merge/release/board change without separate human authorization; worktree retained | `git status --short --branch` | only intended uncommitted changes; no commit | Only intended uncommitted worktree changes; no commit, push, PR, merge, release, or board change | Pass | Sequential same-agent check (not independent) | 2026-12-30 |  |
| V9 | Model exclusion | Findings `-86`/`-87` not mixed into program changes; separate model plan remains a separate approved record | `rg -n -e AUD-2026-12-30-86 -e AUD-2026-12-30-87 docs/execution-plans/2026-12-30/fresh-whole-project-model.md` | separate plan records them; program pass made no model output change | At program completion rg confirmed findings 86/87 only in separate model plan and no model behavior/fixture/registry/edition change; a later separate model pass under human approval changed them in the same worktree | Pass | Sequential same-agent check (not independent) | 2026-12-30 | Model pass recorded in fresh-whole-project-model.md |

## Related documents

- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/workflows/audit-workflow.md`](../../workflows/audit-workflow.md)
- [`docs/audits/2026-12-30/fresh-whole-project-audit.md`](../../audits/2026-12-30/fresh-whole-project-audit.md)
- [`AGENTS.md`](../../../AGENTS.md)
