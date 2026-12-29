# Whole-Project Audit Remediation — 2026-12-29

- Status: In Review
- Date: 2026-12-29 (UTC)
- Baseline: `759156ef94aba2761606e4eb543ffd5110b984de` (`main`)
- Worktree / branch: `../quant-rule--audit-whole-project-2026-12-29` / `docs/audit-whole-project-2026-12-29`
- Claim type: Behaviour Claim
- Audit: [`docs/audits/2026-12-29/whole-project-audit.md`](../../audits/2026-12-29/whole-project-audit.md)
- AI log: [`docs/ai-transparency-log/2026-12-29/whole-project-audit-remediation.md`](../../ai-transparency-log/2026-12-29/whole-project-audit-remediation.md)
- Approval: human instruction `APROVE PROCEED` on 2026-12-29 approved remediation; a second `APROVE PROCEED` instruction on 2026-12-29 approved proceeding through the commit, push, and pull-request review gate. AUD-2026-12-29-03 remains a separate human identity decision.

## 1. Intent

Remediate the 40 confirmed findings of the whole-project audit at the fixed
baseline, keeping the pipeline deterministic, contracts honored, and both
clients in parity. Affected users: operators, researchers, shell/agent users,
browser users, and maintainers.

AUD-2026-12-29-03 (future-dated model editions/registry/claims) is not included
in the code work because changing a frozen model identity needs a separate
human decision; it remains a stop-and-decide item.

## 2. Current state

- Audit baseline is clean `main` at `759156ef94aba2761606e4eb543ffd5110b984de`;
  the full gate passed at baseline.
- The audit records 18 Major, 22 Minor, 0 Critical findings, all `Open`.
- Remediation is being applied in the dedicated worktree on branch
  `docs/audit-whole-project-2026-12-29`; no source changes existed at baseline.
- `target/gate` contained a stale `qr-governance` binary; checks use a
  rebuilt or worktree-local binary.

## 3. Scope

Included:
- AUD-2026-12-29-01, -02, -04 through -40: minimal contract-correct fixes,
  tests/regression guards, and documentation updates per the audit's
  recommended options.
- Contract/doc consistency and governance checks affected by those changes.
- Changelog and audit finding status updates (`Open` -> `Fixed`) after
  verification.

Excluded:
- AUD-2026-12-29-03 identity re-freeze or policy exception (human decision).
- Runtime Docker/Compose/Postgres/RabbitMQ/MinIO/Swarm/HA/Playwright tiers
  unless a verification row requires one and the stack is available.
- Commit, push, PR, merge, deployment, and destructive Git operations (separate
  approvals per AGENTS.md section 9).
- Historical audits, reports, or work-item records beyond named current docs.

## 4. Assumptions and uncertainty

- The audit baseline remains the comparison base; unrelated changes are not
  mixed in.
- Some fixes are behavior changes (model reading, scoped event 81, signal
  artifact, exit lab, auth/store semantics); their regression tests and
  golden fixtures must be updated deliberately, with model/strategy changes
  receiving Quant Developer and Quant Validator review.
- Playwright/runtime rows may remain `Blocked` if no browser/stack is available;
  static/unit evidence must not be reported as runtime proof.
- AUD-2026-12-29-14 full-run digests cannot be regenerated without a current
  built stack; the plan keeps the formula fix and marks stale expectations
  historical/pending if no stack is available.

## 5. Decisions

| ID | Decision | Alternatives | Approval |
|---|---|---|---|
| D1 | Use recommended option from each audit finding | Other listed options | Approved by `APROVE PROCEED` |
| D2 | Split implementation across four non-overlapping write scopes + orchestrator | Single sequential pass | Approved execution approach |
| D3 | Keep AUD-03 out of edits pending human identity decision | Re-freeze now / policy exception | Pending human decision |
| D4 | Report implementation results as uncommitted worktree changes | Commit/PR | Git gate not yet requested |

## 6. Acceptance criteria

- Every finding in scope has a code/doc/test fix matching its audit evidence and
  recommended option, with a regression test or documented reason none is
  possible.
- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
  workspace tests, `cargo doc --no-deps` with `-D warnings`,
  `qr-governance check --all`, Bun/Svelte checks, and `tools/gate.sh` pass for
  the worktree.
- Documentation, registry/config, and changelog entries are consistent with the
  implementation; no stale or contradictory claims remain for fixed findings.
- AUD-03 is clearly reported as requiring a human decision, not silently fixed.

## 7. Work breakdown

| Phase | Findings | Owner / role | Paths | Depends on |
|---|---|---|---|---|
| WP-01 Core engines/model/backtest | 04, 05, 06, 07, 08, 09, 24, 27, 28, 30, 31 | Quant Developer + Implementer (delegated) | `crates/quantrule-model/**`, `crates/quantrule-app/src/signal/**`, `app/src/artifact/model_bundle/provenance.rs`, `crates/quantrule-backtest/**`, `crates/quantrule-simulation/src/exit.rs`, `crates/quantrule-simulation-service/src/bundle.rs`, `crates/quantrule-evidence-service/src/routes/runs/artifact_read.rs`, `docs/model/2027-01-02/price-core.md` | — |
| WP-02 Store/services/security/governance | 01, 02, 10, 11, 12, 13, 20, 21, 22, 23, 25, 26, 29 | Implementer + Security Reviewer (delegated) | `crates/quantrule-evidence-service/**` (except artifact_read), `crates/quantrule-gateway/**`, `deploy/src/validate/v2.rs`, `governance/src/checks/{port_parity,py_guard}.rs`, `deploy/postgres/bootstrap.sh`, simulation-service routes/store, `contracts/programme.json` | — |
| WP-03 Browser client and shell | 17, 18, 19, 32, 33, 34, 35 | Implementer (delegated) | `apps/web/**`, `crates/quantrule-shell/**` | — |
| WP-04 Docs, tooling, CI | 14, 15, 16, 36, 37, 38, 39, 40 | Implementer (delegated) | Living docs/config/release docs, `Makefile`, `tools/secrets.sh`, `tools/gate.sh`, CI workflow | — |
| WP-05 Model/strategy validation | model/strategy changes from WP-01/02 | Quant Validator (sequential, AI; disclosed) | Verification record in this plan/AI log | WP-01, WP-02 |
| WP-06 Identity date decision | 03 | Human; Planner records decision | New model edition / registry / identity contract | Human decision |
| WP-07 Integration verification | all | Orchestrator + Reviewer (sequential, AI; disclosed) | Worktree diff, gate, audit statuses | WP-01..04 |
| WP-08 Records/closure | all | Orchestrator | Audit finding status, changelog, AI log, plan verification table | WP-07 |

## 8. Verification

Commands run inside the worktree with a worktree-local `CARGO_TARGET_DIR` or
`tools/gate.sh`:
- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --workspace` and targeted crate tests
- `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"`
- `cargo run --quiet -p quantrule-governance -- check --all`
- `bun run check`, `bun test`, `bun run build` in `apps/web`
- `bash tools/test_verify.sh`, `bash -n tools/secrets.sh`, `tools/gate.sh`

Limitations: no Docker/Postgres/queue/Swarm/Playwright runtime tier is assumed;
if a row cannot be executed it stays `Blocked` with a reason. Model/strategy
changes need Quant Validator reproduction; sequential AI passes are disclosed,
not independent human review.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| WP-01 | Core fixes 04–09, 24, 27, 28, 30, 31 | Each finding has fix + regression test; targeted tests pass | Targeted `cargo test` for model/app/backtest/simulation/evidence; diff review | All targeted tests pass; output hashes preserved where required | Model 723 lib + integration suites, backtest 266, simulation 106+6, app/signal/provenance, evidence artifact_read, bundle tests all passed; full gate passed | Pass | OpenCode sequential (AI) | 2026-12-29 | Golden fixture/lock/digests changed deliberately for AUD-04/AUD-05 |
| WP-02 | Store/service/security fixes 01, 02, 10–13, 20–23, 25, 26, 29 | Each finding has fix + regression test; targeted tests pass | Targeted `cargo test`; bootstrap shell test; diff review | All targeted tests pass | Governance, deploy v2, gateway accounts/auth/report, evidence baseline/outbox/programme/research, simulation memory, shell tests passed; Postgres-only tests ignored opt-in; full gate passed | Pass | OpenCode sequential (AI) | 2026-12-29 | Postgres-only cases not executed |
| WP-03 | Client/shell fixes 17–19, 32–35 | Panels clear on scope loss; controls gate mutations; parser/labels fixed | `bun run check`, `bun test`, `bun run build`, targeted `cargo test -p quantrule-shell` | Checks pass; runtime browser tests pass or recorded Blocked | svelte-check 0/0; Bun 387 passed; build passed; shell 118+145 passed; targeted Chromium Playwright 8+47+44 passed; full gate passed. CI then exposed the simulation-chart fixture host not establishing connection state and a token-field timing race; fixed and verified with Chromium+Firefox `simulation-chart.e2e.ts`/`token.e2e.ts` (36 passed) | Pass | OpenCode sequential (AI) | 2026-12-29 | Runtime tiers other than CI browser suites not run |
| WP-04 | Docs/tooling fixes 14–16, 36–40 | Docs consistent; secrets safe; gates wired; governance passes | `qr-governance check --all`, `bash -n`, `bash tools/test_verify.sh`, diff review | Governance/check scripts pass | `governance check ok`; `tooling checks ok`; verify/secrets/release/project-sync self-tests passed; full gate passed | Pass | OpenCode sequential (AI) | 2026-12-29 | Current-edition full-run digests marked historical/Unverified pending live stack |
| WP-05 | Quant/model validation | Golden fixture and contract changes reviewed; no unintended model/strategy drift | Review diff + golden fixture regeneration rationale; sequential QV pass | No unintended drift; intentional changes documented | QV record created; 39-row fixture diff and digest changes reviewed as AUD-04/AUD-05 corrections; model/backtest/simulation tests passed | Pass | OpenCode sequential QV (AI) | 2026-12-29 | Not independent review; residual AUD-03 identity decision |
| WP-06 | AUD-03 identity chronology | Human decides re-freeze vs policy exception | Human instruction / decision record | Explicit decision recorded | No human identity decision yet; AUD-03 remains Open | Blocked | | 2026-12-29 | Blocked on human decision |
| WP-07 | Integration gate | Full gate green on worktree | `tools/gate.sh` with worktree-local target dir | `gate passed: full` | First run exposed only two intentional golden-digest expectations; after deliberate updates, `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--audit-whole-project-2026-12-29/target/gate` exit 0 | Pass | OpenCode sequential (AI) | 2026-12-29 | Includes fmt, clippy `-D warnings`, workspace tests, docs `-D warnings`, governance, Svelte/Bun/Vite, tooling checks |
| WP-08 | Records/closure | Audit statuses updated; changelog/AI log complete; worktree status reported | Diff review; `git status --short --branch` | Findings `Fixed`; records updated; no unapproved commit/PR | Audit: 39 `Fixed`, 1 `Open`; changelog, AI log, QV report updated; changes remain uncommitted in dedicated worktree | Pass | OpenCode sequential (AI) | 2026-12-29 | Commit/PR/merge await separate authorization |

## 10. Risks and recovery

- Changing model outputs or fixtures could silently alter strategy/backtest
  results; mitigation: invariant tests, deliberate golden regeneration, QV
  review, byte-identical checks where behavior is unchanged.
- Auth/gateway changes could alter account or email behavior; mitigation:
  contract tests and fail-closed tests.
- Client scope changes could break normal profile switching; mitigation:
  targeted component/unit tests and Playwright when available.
- Recovery: changes are uncommitted in a dedicated worktree; any failing phase
  can be corrected in place, and no published branch or data is modified.

## 11. Stop conditions

- AUD-03 needs a new model identity/registry freeze or an explicit future-date
  policy decision from the human.
- A fix requires a new dependency, schema migration beyond an explicit audit
  finding, architecture change, or scope expansion.
- A verification row fails and the correction changes approved scope.
- Runtime verification is required but no stack/browser is available; record
  `Blocked`, do not claim proof.
- Commit, push, PR, merge, deployment, or destructive Git action is requested
  without the separate approval required by AGENTS.md section 9.
