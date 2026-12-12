# Whole-Project Independent Audit — Remediation Plan

- Date: 2026-12-12 (UTC)
- Status: In Progress
- Baseline: `02cdfed05992783187005d346e1d3ce6f86d57d1`
- Audit: [`docs/audits/2026-12-12/whole-project-independent-audit.md`](../../audits/2026-12-12/whole-project-independent-audit.md)
- AI log: [whole-project-independent-audit-remediation.md](../../ai-transparency-log/2026-12-12/whole-project-independent-audit-remediation.md)
- Claim type: Behaviour Claim
- Owner: Planner (plan), Implementer (execution), Reviewer (verification), Human (approval)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), [Execution Plan Workflow](../../workflows/execution-plan.md)

## 1. Intent

Close the 26 findings in the published independent audit, starting with the two
Critical findings and the security/availability Majors, without weakening a
test or changing model or strategy behavior outside an approved decision.

## 2. Current state

The audit found 2 Critical, 15 Major, and 9 Minor findings across analytics,
identity, model, data, services, clients, and documentation. The full workspace
gate passed at the baseline; the findings are semantic, contract, availability,
and traceability gaps that the gate does not detect. The audit document is
`Status: Published`; findings are `Triaged`.

## 3. Scope

Included:

- Analytics metric formulas and exact metric tests (`AUD-101`).
- Identity validation and strategy identity (`AUD-102`, `AUD-103`).
- Model event/reading contract and verification evidence (`AUD-108`–`112`).
- Data ingestion/coverage boundary and catalog edge cases (`AUD-125`, `AUD-126`).
- Service deadlock, auth CSRF, research references/baselines, outbox,
  reconciliation, simulation bounds, and grouped hardening (`AUD-117`–`124`).
- Shell/contract/browser parity (`AUD-113`–`116`, `AUD-106`).
- Documentation and config validation (`AUD-104`, `AUD-105`, `AUD-107`).

Excluded:

- New features, new indicators, new strategies, or model/strategy behavior
  changes not required to close a finding.
- A dependency addition without separate approval.
- Compose/multi-host/HA deployment changes, except tests needed by a finding.
- Commits, pushes, PRs, merges, releases, and tags; these retain their separate
  Git gates.

## 4. Assumptions and uncertainty

- The audit baseline is the comparison point; a moved `main` requires a rebase
  and re-running the affected findings.
- `AUD-103` (strategy identity) and `AUD-110` (session/panel availability)
  contain architecture choices that the human must confirm before execution.
- `AUD-120` (baseline heads) may require a data repair decision for the seeded
  historical rows.
- `AUD-117` (stage gate) needs a Composed-tier concurrency test; the fast gate
  can prove the logic with a fake, but the pool behavior needs Postgres.
- Generated golden fixtures may change; each change must be deliberate and
  reviewed, never regenerated casually.

## 5. Decisions

| ID | Decision | Recommendation | State |
|---|---|---|---|
| D1 | Strategy identity for v5 packs: add a validated `id` (A) or amend the ADR to use the pack content id (B) | A | Decided 2026-12-12: A |
| D2 | Session/panel events: add them to the base model (A), merge spec batches into the strategy input (B), or mark them spec-only (C) | C | Decided 2026-12-12: C; the coupled run has no panel inputs and the families are computed by the spec path |
| D3 | Baseline heads: repair/supersede the seeded multiple heads and add a partial unique index | A + C | Decided 2026-12-12: A + C |
| D4 | Analytics trade-statistics basis: implement `return_fraction` (A) or change the dictionary to account-level returns (B) | A | Decided 2026-12-12: A |
| D5 | Stage-gate lock: dedicated connection (A) or try-lock/backoff (B) | A + B | Decided 2026-12-12: A + B |

The human approved implementation on 2026-12-12 and directed the recommendations above. Implementation started on the same date.

## 6. Acceptance criteria

- Every Critical and Major finding is closed with a regression guard or a
  recorded reason a fail-before test is impossible.
- Every Minor finding is fixed or explicitly accepted by the human.
- `cargo fmt`, `cargo clippy --all-targets`, `cargo test`, `cargo doc`, the
  governance checkers, and the browser checks pass on the merged tree.
- The analytics metrics match the published dictionary with exact tests.
- A current run cannot omit its model identity; a v5 run names the chosen
  strategy identity.
- The stage gate does not exhaust the pool; login CSRF is closed; a duplicate
  research create leaves no orphan; one baseline head per tier is enforced.
- Dead-lettered intents recover; reconciliation is bounded; simulation criteria
  are bounded.
- The audit document links each finding to its issue/PR and verification.

## 7. Work breakdown

| Phase | Work | Findings | Owner | Depends on | Paths |
|---|---|---|---|---|---|
| WP0 | Create the fix issues and the task worktree/branch; record the plan | all | Planner / Implementer | plan approval | `docs/execution-plans/2026-12-12/`, `docs/ai-transparency-log/2026-12-12/` |
| WP1 | Evidence stage-gate pool fix plus a concurrency test | 117 | Implementer / Test | WP0 | `evidence-service/src/stage/gate.rs`, `routes/stages.rs`, `runtime/adapters/postgres.rs` |
| WP2 | Login-CSRF origin/nonce check | 118 | Implementer / Security | WP0 | `gateway/src/auth/middleware.rs`, `auth/routes.rs` |
| WP3 | Analytics formulas and exact metric tests | 101 | Quant Developer / Test | D4 | `quantrule-research/src/analysis/`, `evidence-service/routes/runs/analysis.rs`, `charts.rs` |
| WP4 | Model identity requirement and strategy identity | 102, 103 | Implementer / Quant Developer | D1 | `app/src/config/run.rs`, `pack/strategy.rs`, `evidence-service/routes/runs/model.rs`, model bundle |
| WP5 | Model event/reading contract and evidence | 108–112 | Quant Developer / Test | D2 | `model/src/events/`, `model/src/readings/`, `model/src/panel.rs`, `model/src/spec/`, tests/fixtures |
| WP6 | Data caps, coverage, session H4, catalog edges | 125, 126 | Implementer / Data Steward | D3 where affected | `data-service/src/`, `data/src/ladder.rs`, `bucket.rs`, `timeframe_set.rs` |
| WP7 | Research references, baseline heads, outbox, reconciliation, simulation bounds, services hardening | 119–124 | Implementer / Security | D3, D5 | evidence research/outbox/reconcile, simulation criteria, gateway auth/retention, model/backtest temp |
| WP8 | Shell env/profile/Windows, contract routes, client parity, output hints | 113–116, 106 | Implementer / Test | WP0 | shell session/profile/completion/output, `contracts/`, `apps/web/`, gateway routes |
| WP9 | Doc-length checker, release status, config-ladder validation | 104, 105, 107 | Implementer / Test | WP0 | `governance/src/checks/`, `CHANGELOG.md`, `README.md`, `docs/architecture/README.md`, `app/src/config/run.rs` |
| WP10 | Verification, changelog, AI log, audit links, cleanup | all | Reviewer / Human | all | audit document, `CHANGELOG.md`, plan, worktree |

Order: WP1 and WP2 first (Critical/Major availability/security), then WP3, WP4,
WP6, WP7, WP8, WP9. WP5 depends on D2 and the golden-fixture decision.

## 8. Verification

Commands:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
qr-governance check --all
tools/gate.sh
tools/test_tiers.sh composed   # for WP1, WP7, WP6 Postgres paths
cd apps/web && bun run check && bun test && bun run build
```

Limitations: the fast gate uses fakes; the Composed tier is required for the
pool, outbox, reference, and object-store paths. Windows behavior requires a
Windows host or a recorded exception. HA/multi-host tiers remain opt-in.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | WP0 issues/worktree | One issue per work package with claim type and links | project board / `git worktree list` | all issues linked |  | Pending |  |  |  |
| V02 | WP1 stage gate | Eight concurrent gated stage requests make progress; no pool exhaustion | `cargo test -p quantrule-evidence-service`; Composed tier unavailable | pass | Pass (fast) | Pending | Orchestrator | 2026-12-12 | Implementation and unit coverage pass; the Composed concurrency run is not available locally. |
| V03 | WP2 login CSRF | Cross-origin browser verify rejected; same-origin passes | `cargo test -p quantrule-gateway --test accounts` (25 passed) | pass | Pass | Pass | Orchestrator | 2026-12-12 | Cross-origin verify is rejected; same-origin verify passes. |
| V04 | WP3 analytics | Exact metric tests match the dictionary with entry equity ≠ starting cash; one-trade CI/p unavailable | `cargo test -p quantrule-research`; `cargo test -p quantrule-evidence-service` | pass | Pass | Pass | Orchestrator | 2026-12-12 | Exact metrics and chart basis tests pass. |
| V05 | WP4 identity | Config without `model_id` rejected; v5 strategy identity recorded per D1 | `cargo test -p quantrule-app`; data-service pack/config tests; evidence tests | pass | Pass | Pass | Orchestrator | 2026-12-12 | Required model id and strategy pack identity are enforced. |
| V06 | WP5 model | Cross-code uniqueness; ATR-absent events; session/panel behavior per D2; exact edge tests | `cargo test -p quantrule-model`; `qr-governance check --all` | pass | Pass | Pass | Orchestrator | 2026-12-12 | Cross-code, ATR-absent, spec-only, and edge tests pass. |
| V07 | WP6 data | Large-line/row cap; mid-series partial coverage; session H4 decision; catalog edges | `cargo test -p quantrule-data`; `cargo test -p quantrule-data-service`; Composed unavailable | pass | Pass (fast) | Pending | Orchestrator | 2026-12-12 | Fast data/catalog tests pass; Postgres/object paths are not available locally. |
| V08 | WP7 services | Orphan-free duplicate create; one baseline head; DLQ recovery; bounded reconciliation; bounded simulation criteria | `cargo test -p quantrule-evidence-service`; `-p quantrule-simulation`; `-p quantrule-simulation-service`; Composed unavailable | pass | Pass (fast) | Pending | Orchestrator | 2026-12-12 | Memory/store tests pass; Postgres concurrency tests remain ignored. |
| V09 | WP8 clients | Profile/env precedence; Windows home; contract routes; parity/output tests | `cargo test -p quantrule-shell`; `bun run check`; `bun test`; `bun run build`; browser-routes checker | pass | Pass | Pass | Orchestrator | 2026-12-12 | 121 shell HTTP cases, 330 browser tests, and the route checker pass. |
| V10 | WP9 docs/config | Doc-length checker covers current docs; release status agrees; late config validation closed | `qr-governance check --all`; doc-length/current-release checks | pass | Pass | Pass | Orchestrator | 2026-12-12 | All governance checkers pass. |
| V11 | WP10 full gate | Full gate green on merged tree | `tools/gate.sh` | pass | Pass | Pass | Orchestrator | 2026-12-12 | Full gate passed: fmt, clippy, workspace tests, rustdoc, governance, Bun check/test/build. |
| V12 | WP10 records | Changelog, AI log, audit links, worktree/branches cleanup | diff; changelog; AI transparency log | pass | Partial | Pending | Orchestrator | 2026-12-12 | Changelog, audit statuses, plan evidence, and AI log are updated; commit/PR/worktree cleanup awaits authorization. |

## 10. Risks and recovery

- **Model fixture churn:** a WP5 change can move many generated goldens. Regenerate
  deliberately, review the diff, and keep an independent formula test.
- **Identity migration:** requiring `model_id` can reject previously accepted
  configs. Provide a legacy read-only reason, not a silent default.
- **Pool fix:** a dedicated lock connection reduces available pool capacity;
  size it explicitly and test under saturation.
- **Baseline repair:** superseding seeded heads is a data change; record it in
  the audit/baseline history and keep the old rows.
- **Browser routes:** adding contract ops requires regenerating shell, browser,
  and docs; a stale generated artifact fails the contract checker.
- **Docs caps:** trimming a current contract can remove context; keep the
  operational content and move detail to a reference where allowed.

## 11. Stop conditions

Stop and ask the human when:

- D1, D2, or D3 is unresolved.
- A fix requires a new dependency, a schema migration, or a behavior change
  outside the finding.
- A golden-fixture change cannot be explained by the formula change.
- The Composed/HA tier is unavailable for a finding that needs it.
- A finding is stale or false; mark it `Stale` with evidence instead of forcing
  a change.
