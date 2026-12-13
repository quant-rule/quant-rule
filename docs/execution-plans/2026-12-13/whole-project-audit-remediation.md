# Whole-Project Audit Remediation — Program Plan

- Date: 2026-12-13 (UTC)
- Status: Verified
- Audit: [`docs/audits/2026-12-13/whole-project-audit.md`](../../audits/2026-12-13/whole-project-audit.md)
- Baseline: `75e7bfee` on `main`
- Claim type: Behaviour Claim
- Owner: Planner
- AI log: [`whole-project-audit.md`](../../ai-transparency-log/2026-12-13/whole-project-audit.md)
- Quant boundary: findings 11–13 are model behavior and are excluded from this plan; they are covered by [`whole-project-audit-model-remediation.md`](whole-project-audit-model-remediation.md).

## 1. Intent

Turn the published audit’s program, contract, evidence, documentation, and
security findings into an ordered remediation that can be reviewed and verified.
The audit found 5 Major, 13 Minor, and 1 Info finding. This plan covers the 16
program findings: AUD-2026-12-13-01 through 10 and 14 through 19. The three
model-behavior findings (11, 12, and 13) are planned separately because a change
to model values needs the Quant roles and must not be mixed with a program fix.

The outcome is a tree in which:

- a current model bundle can be qualified;
- `baseline show` and the committed improvement registry agree;
- the validation manifest cites tests that actually emit the events they claim;
- `help` works for every contract command and returns the declared JSON shape;
- `history --json` returns the declared view in both clients;
- the contract request bodies match the server types;
- browser defaults, labels, and usage text come from one generated contract;
- the client-parity gates check the real contracts, not a subset;
- the model-service staging directory is private and symlink-safe;
- the current status, count, and workflow documents agree with their sources.

## 2. Current state

- The audit is `Status: Draft`; all 19 findings are `Open`.
- The baseline gate is green: `cargo fmt`, clippy, the workspace tests, rustdoc,
  `qr-governance check --all`, and the browser type check and unit suite pass.
- The defects are contract and evidence drift, not a red build.
- No prior audit finding was used without independent reproduction.
- No code, test, issue, branch, or worktree has been changed for remediation.
- The current tree is `main` at `75e7bfee`, clean.

## 3. Scope

### Included

| Audit finding | Work package |
|---|---|
| AUD-2026-12-13-01 | WP1 — model artifact schema propagation |
| AUD-2026-12-13-02 | WP2 — baseline and invalidation registry reconciliation |
| AUD-2026-12-13-03 | WP3 — validation construct-test evidence |
| AUD-2026-12-13-04, 05, 15, 16, 17, 18 | WP4 — client contract and parity |
| AUD-2026-12-13-06, 07, 09, 10, 14, 19 | WP5 — status, workflow, and governance documents |
| AUD-2026-12-13-08 | WP6 — model-service staging security |

### Excluded

- AUD-2026-12-13-11, 12, and 13: model behavior and model-spec validation; they
  are covered by the separate model plan and require the Quant Researcher, Quant
  Developer, and Quant Validator.
- A strategy, portfolio, or edge claim; no backtest is implied by this plan.
- A release, tag, deployment, or board merge.
- New features or a redesign of the client surface.
- Any change to the frozen model contract, strategy blueprint, or partitions.

## 4. Assumptions and uncertainty

- The audit findings reproduce on the current tree; no finding is stale or a
  duplicate. This was checked by the Planner against the current code and
  documents before writing this plan.
- A forward migration is required for the seeded baselines; the append-only
  baseline table cannot be rewritten. The human must approve the reconciliation
  route before the migration is written.
- The qualification reader is currently unreachable from a shell command. The
  plan keeps the compatibility fix because the application-service API and the
  documented qualification contract are current. If the human decides the
  qualification capability is retired, WP1 is reduced to correcting the
  documents and the dead code.
- The client surface is generated from `contracts/client-surface.json`; the
  plan treats the contract as the authority and updates the clients/checkers to
  match it. A human decision is required if a client behavior is intentionally
  different.
- The model-service host is trusted today; WP6 is defense in depth, not a
  network-facing security claim.
- The plan does not assume a live Postgres, RabbitMQ, MinIO, or gateway stack.
  The baseline migration is verified with the existing test harness; the composed
  tier is required before release, not before this plan’s code review.

## 5. Decisions

| ID | Decision | Alternatives | Approval |
|---|---|---|---|
| D1 | Keep program remediation and model remediation in separate plans and branches. | One combined plan | Approved by AGENTS.md section 11 separation rule |
| D2 | Make the artifact readers accept both the current v2/v5 and the legacy v1/v4 schemas while writers emit only current versions. | Hard switch; revert the writers | Proposed; needs human approval |
| D3 | Reconcile baselines by marking the seeded pre-reset rows historical and filtering `baseline show` to the current model edition, then recording the human correction with a forward migration. | Delete rows; declare them current | Proposed; needs human approval |
| D4 | Use the generated contract as the single source for defaults, enum values, metric labels, and usage text. | Hand-maintained client tables | Proposed |
| D5 | Fix the `help` parser and the `--json` envelope to one declared help view, rather than removing `--json`. | Quote the command name; remove JSON help | Proposed |
| D6 | Normalize shell history output to `HistoryRow`/`HistoryActionResult`; keep the browser’s extra `allowed_actions` out of the contract unless a declared view is added. | Change the contract to the raw union; add a union view | Proposed |
| D7 | Treat the doc-length wording as “at most” and leave the checker boundary; a stricter rule is a separate methodology change. | Change the checker to `>=` | Proposed |
| D8 | Do not create fix issues or worktrees until this plan is approved. | Create them now | Approved by the execution-plan workflow |

## 6. Acceptance criteria

- Every included finding is either fixed with a regression guard or has a
  written reason why a fail-before test is impossible.
- A current model bundle with a model qualification criterion passes
  `AppService::qualify`.
- `baseline show model` on a fresh stack returns no current baseline or only a
  current accepted row; the seeded rows are documented as historical.
- Every validation construct test emits the event it claims; the reachability
  check fails on an unreachable citation.
- `help` succeeds for every contract command without quoting; `--json help`
  matches one declared help view for every topic.
- `history list --json` matches `HistoryRow`; archive/erase match
  `HistoryActionResult`; the browser uses the same normalized rows.
- The contract request bodies for `auth verify` and `config upload` are accepted
  by the server.
- Browser option defaults, min/max, enum values, and metric labels come from the
  generated contract; family usage lists every implemented leaf.
- The browser-route and command-parser checks cover the real contract, including
  double-quoted routes and commands without options.
- The model-service config staging directory is 0700, files are 0600, and a
  pre-created symlink is refused.
- The current status, count, and workflow documents agree with the registry,
  contract, changelog, package versions, manual, and workflow index.
- `cargo fmt`, `cargo clippy --all-targets`, `cargo test`, `cargo doc`,
  `qr-governance check --all`, and `bun run check`/`bun test` pass.
- `CHANGELOG.md` has the appropriate Unreleased entry or a recorded reason none
  is needed.
- The AI transparency log is updated; each pull request names its claim type,
  records, and verification.
- The audit findings move to `Fixed` only after the relevant merge; the
  Improvement Verifier moves them to `Verified` later.

## 7. Work breakdown

### WP1 — Model artifact schema propagation (AUD-01)

- **Goal:** the qualification reader, the strategy source record, and the
  artifact contract agree with the v2/v5 writers.
- **Files:** `crates/quantrule-app/src/stages/qualification/evidence.rs`,
  `crates/quantrule-app/src/stages/strategy/artifacts.rs`,
  `crates/quantrule-app/src/artifact/render_report/*`,
  `docs/config/2026-11-06/engine-artifacts.md`,
  `docs/config/2026-11-06/qualification-criteria.md`,
  `docs/architecture/identity-and-naming.md`.
- **Change:** accept v4 and v5 model-result schemas (and v1/v2 model provenance)
  for legacy bundles; write v5/v2; record the strategy source schema as v2;
  update the contract. Add a current-bundle qualification fixture and a legacy
  fixture.
- **Roles:** Implementation, Test, Code Reviewer.
- **Dependencies:** none.

### WP2 — Baseline and invalidation registry reconciliation (AUD-02)

- **Goal:** the committed registry, the status index, and the evidence rows
  describe the same current baselines.
- **Files:** `crates/quantrule-evidence-service/migrations/` (new forward
  migration), `crates/quantrule-evidence-service/src/routes/research/mod.rs`,
  `crates/quantrule-evidence-service/tests/research_baselines.rs`,
  `docs/improvement/README.md`, `baselines.md`, `INVALIDATIONS.md`,
  `docs/workflows/run-contract.md`, `docs/architecture/README.md`.
- **Change:** mark the seeded pre-reset rows historical; filter the current
  baseline query to the current model edition; record the human correction in a
  forward migration; update the docs. Do not rewrite or delete append-only rows.
- **Roles:** Implementation, Test, Code Reviewer; human decision for the
  baseline reconciliation route.
- **Dependencies:** D3 approval.

### WP3 — Validation construct-test evidence (AUD-03)

- **Goal:** every construct claim names a test that can emit the event.
- **Files:** `docs/registry/validation.json`,
  `docs/model/2026-11-06/event-verification.md`,
  `crates/quantrule-model/tests/per_row_*`,
  `crates/quantrule-governance/src/checks/validation.rs`.
- **Change:** cite the correct row tests for the extended events; add a
  reachability check that proves the cited test constructs the event; add
  negative tests for an unreachable citation. Regenerate the matrices.
- **Roles:** Implementation, Test, Code Reviewer.
- **Dependencies:** none.

### WP4 — Client contract and parity (AUD-04, 05, 15, 16, 17, 18)

- **Goal:** both clients expose the declared command, request, response, and
  presentation shapes.
- **Files:** `contracts/client-surface.json`,
  `crates/quantrule-shell/src/command/parse/mod.rs`,
  `crates/quantrule-shell/src/command/help.rs`,
  `crates/quantrule-shell/src/command/dispatch/history.rs`,
  `crates/quantrule-governance/src/checks/browser_routes.rs`,
  `client_parity.rs`, `apps/web/src/lib/*`.
- **Change:** fix the help parser and JSON view; normalize history rows; add the
  request-body fields; read browser defaults/enums/labels/usage from the
  contract; make the parity checks scan all call forms and every contract
  command.
- **Roles:** Implementation, Test, Code Reviewer.
- **Dependencies:** none; the contract changes are additive.

### WP5 — Status, workflow, and governance documents (AUD-06, 07, 09, 10, 19)

- **Goal:** current documents agree with their sources.
- **Files:** `docs/architecture/README.md`, `docs/model/README.md`,
  `docs/model/2026-12-12/price-core.md`, `docs/registry/README.md`,
  `docs/model/2026-11-06/*`, `docs/manual/18-simulation.md`,
  `docs/workflows/README.md`, `docs/workflows/recordkeeping.md`,
  `docs/README.md`, `docs/releases/README.md`, `docs/config/README.md`,
  `docs/config/2026-11-22/*`, `docs/config/2026-11-23/*`, `AGENTS.md`,
  `crates/quantrule-model/src/timeframe.rs`, `crates/quantrule-model/src/report/flat.rs`,
  `crates/quantrule-governance/src/verification/docs.rs`,
  `crates/quantrule-governance/src/checks/client_docs.rs`,
  `crates/quantrule-governance/src/checks/verification_matrix.rs`.
- **Change:** correct the counts and versions; count active events in the
  generated matrix and checker; align the simulation statuses; fix the
  workflow/record vocabularies and ownership; add the missing workflows to the
  AGENTS list; correct the model rustdoc; change the doc-length wording to
  “at most”.
- **Roles:** Implementation, Code Reviewer; docs-only gate.
- **Dependencies:** none.

### WP6 — Model-service staging security (AUD-08)

- **Goal:** the config staging directory is private and symlink-safe.
- **Files:** `crates/quantrule-model-service/src/model/config.rs`,
  `crates/quantrule-runtime/src/temp.rs` (reuse), tests.
- **Change:** use `private_directory` and `private_file`; write each file with
  `create_new`; add a symlink-refusal test and mode assertions.
- **Roles:** Implementation, Test, Security and Privacy Reviewer.
- **Dependencies:** none.

### Delivery order

1. WP6 (small, isolated security hardening).
2. WP1 (qualification/schema).
3. WP2 (baseline migration).
4. WP3 (validation evidence).
5. WP4 (client contract; largest; split into help/history, request bodies,
   browser defaults/labels, and parity checkers if review size requires it).
6. WP5 (docs/status; can proceed in parallel with WP3 after WP1/WP2 decisions).
7. Final full gate, changelog, AI log, audit status updates.

Each work package lands as its own branch/worktree and pull request. The
branch/worktree naming uses a descriptive slug because no issue number exists
yet; the Planner creates the issues after this plan is approved.

## 8. Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --no-fail-fast`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `qr-governance check --all`
- `cd apps/web && bun run check && bun test`
- Targeted tests for each work package, including the qualification fixture,
  baseline reconciliation, validation reachability, help parser/JSON, history
  view, request bodies, browser option/label parity, and staging symlink refusal.
- `tools/gate.sh` on the final tree; the full gate for engine/shared changes and
  the docs/web scopes for the documentation packages.
- A manual `baseline show model` check against the test harness/database; the
  composed tier is required before release.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V-01 | PLAN-01 Audit status | Audit is `Status: Published`; findings are `Triaged` | Read audit header and table | Published/Triaged | Published; 16 program findings are `Fixed`; model findings 11–13 remain `Triaged` in the model plan | Pass | Agent | 2026-12-13 | Audit published |
| V-02 | PLAN-02 Issues | One fix issue per work package with one claim type | GitHub Project | Issues exist | Issues #1663 (WP6), #1665 (WP1), #1667 (WP2), #1669 (WP3), #1671 (WP4), and #1673 (WP5) created | Pass | Agent | 2026-12-13 | All work-package issues exist |
| V-03 | WP1-01 schema | Current v5 bundle qualifies; legacy v4 still reads | `cargo test`; qualification fixture | Pass | Reader accepts v5 and v4; v3 refused; promoted run copies `model/result.json`; worker path test passes | Pass | Human | 2026-12-13 | PR #1666 merged |
| V-04 | WP1-02 docs | Artifact contract names v2/v5 | `grep`; `qr-governance check --all` | Match | `engine-artifacts.md` names v2 provenance and v5 result; governance passes | Pass | Human | 2026-12-13 | PR #1666 merged |
| V-05 | WP2-01 baseline | `baseline show model` returns no pre-reset current row | Evidence test; migration contract; `qr-governance check --all` | Not found or current only | Seeded `baseline show model` and compare return not-found; `baseline list` returns the three rows; migration 0035 is pinned; full gate passes | Pass | Human | 2026-12-13 | PR #1668 merged |
| V-06 | WP2-02 docs | Registry, run contract, status index agree | Read the four documents; `qr-governance check --all` | Agree | Baselines, invalidations, improvement index, and run contract name the 2026-12-12 cutoff, the seeded history, and `RESET-2026-12-12`; governance passes | Pass | Human | 2026-12-13 | PR #1668 merged |
| V-07 | WP3-01 evidence | Every construct test emits its event | Validation reachability check | Pass | The pre-fix manifest produced 85 reachability diagnostics; the updated manifest passes; 252 governance tests pass; full gate passes | Pass | Human | 2026-12-13 | PR #1670 merged |
| V-08 | WP3-02 negative | An unreachable citation fails the check | Negative fixture | Fail as expected | The negative fixture reports `do not construct event`; the positive fixture passes | Pass | Human | 2026-12-13 | PR #1670 merged |
| V-09 | WP4-01 help | Every contract command is displayable; `--json` shape matches | Parser test; `--json help all` | Exit 0; declared view | All 101 commands parse through `help`; `help all` and one-command JSON are `CommandHelp` arrays with notes; 335 Bun tests and the full gate pass | Pass | Human | 2026-12-13 | PR #1672 merged |
| V-10 | WP4-02 history | Shell JSON matches `HistoryRow`/`HistoryActionResult` | View parity test | Pass | Run list, archive, and erase JSON match the declared views; text output is unchanged | Pass | Human | 2026-12-13 | PR #1672 merged |
| V-11 | WP4-03 bodies | `auth verify` and `config upload` contract bodies are accepted | Contract test | Pass | The contract declares token/code/email/client and files; a shell test asserts the verify body; config upload already asserts files; contract check passes | Pass | Human | 2026-12-13 | PR #1672 merged |
| V-12 | WP4-04 browser | Defaults, min/max, enums, labels, usage agree | Browser parity test | Pass | `run trades` reads 100..1000, `run analysis` includes robustness, `research create` leaves analytics unset, metric labels come from the contract, and family usage is generated | Pass | Human | 2026-12-13 | PR #1672 merged |
| V-13 | WP4-05 parity | Double-quoted routes and empty-option commands are covered | Negative checker tests | Fail as expected | Browser routes scan quoted and template forms with methods; client parity validates the real contract; every contract command parses; the shell-only `auth whoami` and `simulation chart` reads are declared; negative fixtures fail as expected | Pass | Human | 2026-12-13 | PR #1672 merged |
| V-14 | WP5-01 counts | Registry counts match every current document | `jq`/`grep`; verification matrix | Match | 52 indicators, 154 active events, 206 claims, 114 parameters, 154 event rows, 25 signal subtypes; the generator now counts active events and the matrix total is 154 | Pass | Agent | 2026-12-13 | PR #1674 merged |
| V-15 | WP5-02 status | Release, product, chapter, command, and tag claims agree | `grep`; `git tag`; contract count | Match | Release index 2.0.7, product 2.0.7, 22 chapters, 101 commands, and no current `v1.5.10` reference | Pass | Agent | 2026-12-13 | PR #1674 merged |
| V-16 | WP5-03 workflow | Index, record map, and AGENTS list agree | `qr-governance check --all`; read | Agree | The architecture index is the single status index; the release status set and simulation statuses agree; AGENTS lists Simulation Research and Execution Plan | Pass | Agent | 2026-12-13 | PR #1674 merged |
| V-17 | WP5-04 simulation | Manual and record map match the enum | Read; enum test | Agree | `simulation create` documents `sim_id` only; the manual and record map use `draft`, `marking`, `reviewed`, `checked`, `decided` | Pass | Agent | 2026-12-13 | PR #1674 merged |
| V-18 | WP5-05 doc-length | Written cap and checker agree | `wc -l`; doc-length check | Agree | AGENTS says 170/330/110/200 at most; the doc-length checker passes | Pass | Agent | 2026-12-13 | PR #1674 merged |
| V-19 | WP6-01 staging | 0700 directory, 0600 files, symlink refused | Security test | Pass | 5 runtime temp tests and 4 config tests pass; clippy clean; `private_directory`/`private_file` adopted; parent-path and symlink-refusal tests | Pass | Human | 2026-12-13 | PR #1664 merged |
| V-20 | CL-01 full gate | Format, lint, tests, docs, governance, web | `tools/gate.sh`; `bun run check`/`bun test` | Pass | `tools/gate.sh` full pass: fmt, clippy, workspace tests, rustdoc, governance, Bun check/test/build | Pass | CI + Human | 2026-12-13 | PR #1674 merged |
| V-21 | CL-02 changelog | Unreleased entry added or reason recorded | Read `CHANGELOG.md` | Entry/reason | WP4 and WP5 entries added under `Fixed` | Pass | Agent | 2026-12-13 | PR #1674 merged |
| V-22 | CL-03 AI log | Work package usage recorded | Read the AI log | Recorded | WP4 and WP5 implementation, verification, and learning recorded | Pass | Agent | 2026-12-13 | PR #1674 merged |
| V-23 | CL-04 audit closure | Findings move to `Fixed` after merge | Audit table | Fixed | All 16 program findings are `Fixed`; PR #1674 merged | Pass | Agent | 2026-12-13 | Improvement Verifier moves to Verified |
| V-24 | CL-05 cleanup | Worktrees and branches removed after merge | `git worktree list`; `git branch -a` | Removed | WP5 worktree removed; local and remote branch deleted; `main` clean at `52993592` | Pass | Agent | 2026-12-13 | Done items stay |

## 10. Traceability

| Finding | Work package | Issue | PR | Verification |
|---|---|---|---|---|
| AUD-2026-12-13-01 | WP1 | #1665 | #1666 | V-03, V-04 |
| AUD-2026-12-13-02 | WP2 | #1667 | #1668 | V-05, V-06 |
| AUD-2026-12-13-03 | WP3 | #1669 | #1670 | V-07, V-08 |
| AUD-2026-12-13-04 | WP4 | #1671 | #1672 | V-09 |
| AUD-2026-12-13-05 | WP4 | #1671 | #1672 | V-10 |
| AUD-2026-12-13-06 | WP5 | #1673 | #1674 | V-14 |
| AUD-2026-12-13-07 | WP5 | #1673 | #1674 | V-17 |
| AUD-2026-12-13-08 | WP6 | #1663 | #1664 | V-19, V-20 |
| AUD-2026-12-13-09 | WP5 | #1673 | #1674 | V-15 |
| AUD-2026-12-13-10 | WP5 | #1673 | #1674 | V-16 |
| AUD-2026-12-13-14 | WP5 | #1673 | #1674 | V-20 |
| AUD-2026-12-13-15 | WP4 | #1671 | #1672 | V-11 |
| AUD-2026-12-13-16 | WP4 | #1671 | #1672 | V-12 |
| AUD-2026-12-13-17 | WP4 | #1671 | #1672 | V-13 |
| AUD-2026-12-13-18 | WP4 | #1671 | #1672 | V-12 |
| AUD-2026-12-13-19 | WP5 | #1673 | #1674 | V-18 |

Model findings 11–13 are traced in the separate model plan.

## 11. Risks and recovery

- **Schema compatibility:** accepting both v4/v5 and v1/v2 could hide a malformed
  bundle. A reader must validate the fields it needs, and a negative fixture
  must prove the other schema is refused when the contract says so. Recovery:
  revert the reader change; the writer is unchanged.
- **Baseline migration:** the baseline table is append-only. A forward migration
  and a human correction are required; a failed migration must be recovered from
  the migration ledger and backup, not by editing rows. Recovery: restore the
  database from the last backup; the rows are history, not live computation.
- **Client contract changes:** a contract change can break the browser or the
  shell. Recovery: the contract generator and the client tests are the gate;
  revert the contract/client pair.
- **Help/history behavior:** both are user-visible. Recovery: keep the old
  human-readable output until the new view is proven; the JSON shape is additive
  in the same release.
- **Docs-only changes:** low risk; the link, term, doc-length, and command-surface
  checkers catch most drift.
- **Staging security:** the host is trusted today; a test-only change cannot
  break a network path. Recovery: revert the helper adoption.

## 12. Stop conditions

Stop and request human direction when:

- the D2/D3/D5/D6/D7 decisions need a different route;
- a fix would change model or strategy behavior (route to the model plan and the
  Quant roles);
- a schema change would break a published artifact or a frozen baseline;
- the baseline correction needs to rewrite or delete an append-only row;
- a dependency, schema, or release decision appears that the plan does not
  cover;
- the full gate or a required checker fails for a reason outside the plan.

## 13. Records

- Audit: [`docs/audits/2026-12-13/whole-project-audit.md`](../../audits/2026-12-13/whole-project-audit.md)
- Model plan: [`whole-project-audit-model-remediation.md`](whole-project-audit-model-remediation.md)
- AI transparency log: `docs/ai-transparency-log/2026-12-13/whole-project-audit.md`
- Changelog: `CHANGELOG.md` Unreleased section.
- Issues and pull requests: created after plan approval.
