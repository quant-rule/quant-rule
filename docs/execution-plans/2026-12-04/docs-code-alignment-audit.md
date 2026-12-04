# Execution Plan — 2026-12-04 Docs and Code Alignment Remediation

- Status: Verified
- Proposed: 2026-12-04 (UTC)
- Approved: 2026-12-04 (UTC); human approval of this plan
- In Progress: 2026-12-04 (UTC); fix issues #1425–#1428 started
- In Review: 2026-12-04 (UTC); the five PRs merged, the merged-tree gate
  passed, and the closure records were prepared. The residual create-gateway
  step is fixed by #1435/#1436 and the Linux Compose live check passed; the
  Windows PowerShell/WSL syntax is unexecuted.
- Verified: 2026-12-04 (UTC); the human accepted the Linux Compose live check as
  the equivalent for `AUD-01`; all ten findings are `Verified`, the merged-tree
  gate passed, and the cleanup is complete.
- Claim type: Behaviour Claim
- Owner: Human
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 2
  (Remediation Plan) + [Execution Plan](../../workflows/execution-plan.md)
- Records: `AUDIT-2026-12-04-docs-code-alignment`; findings
  `AUD-2026-12-04-01` to `-10`
- Audit: [`docs/audits/2026-12-04/docs-code-alignment-audit.md`](../../audits/2026-12-04/docs-code-alignment-audit.md)
- Baseline: `main` at `dc654fd54245aaf1ebc20e7f1d75e42df4e89bbe` (clean
  working tree)
- Audit worktree: the audit, plan, and AI log are on `main` from
  [#1429](https://github.com/quant-rule/quant-rule/pull/1429). The closure
  records are prepared in `docs/audit-closure-docs-code-alignment` in
  `../quant-rule--audit-closure-docs-code-alignment`.
- Fix worktrees: `fix/1426-docs-code-alignment-w1-operator-docs`,
  `fix/1425-docs-code-alignment-w2-reference`,
  `fix/1427-docs-code-alignment-w3-shell-help`, and
  `fix/1428-docs-code-alignment-w4-status-history`, each in its own sibling
  worktree.
- Fix issues: [#1426](https://github.com/quant-rule/quant-rule/issues/1426)
  (W1), [#1425](https://github.com/quant-rule/quant-rule/issues/1425) (W2),
  [#1427](https://github.com/quant-rule/quant-rule/issues/1427) (W3), and
  [#1428](https://github.com/quant-rule/quant-rule/issues/1428) (W4).
- Pull requests: [#1429](https://github.com/quant-rule/quant-rule/pull/1429)
  (records), [#1431](https://github.com/quant-rule/quant-rule/pull/1431)
  (W1), [#1432](https://github.com/quant-rule/quant-rule/pull/1432) (W2),
  [#1430](https://github.com/quant-rule/quant-rule/pull/1430) (W3), and
  [#1433](https://github.com/quant-rule/quant-rule/pull/1433) (W4). No PR is
  merged.
- AI log: [`docs/ai-transparency-log/2026-12-04/docs-code-alignment-audit.md`](../../ai-transparency-log/2026-12-04/docs-code-alignment-audit.md)
- Changelog: the docs-only fixes need no entry. The shell-help and contract
  summary changes reach user-visible output, so one `Changed` entry under
  `## [Unreleased]` records them. The audit and plan are records.

## 1. Intent

The 2026-12-04 docs and code alignment audit found ten living-documentation
defects at `dc654fd5`: two Major and eight Minor. The machine-checked surfaces
are already aligned — 82 commands, 107 views, 37 errors, 49 indicators,
150 active events, 199 validation claims, seven services, and the documented
Compose shape. The defects are the claims the checkers do not assert:

- the Windows quick start omits the host PKI and the image digest, so the
  documented stack cannot start;
- the client-access chapter presents an off-host CLI as the normal supported
  topology, contradicting the programme boundary, and claims the CLI stores a
  token and URL that the shell never writes;
- the README repository table omits five workspace crates, the HTTP API table
  omits a public run route, the simulation endpoint count does not reproduce,
  and the shell `help` omits two supported environment variables;
- the living docs still use release-relative wording from before v1.8.0, cite
  a historical analytics path as current, and call `/operations` a startup
  snapshot although the service rewrites it hourly.

This plan turns every finding into a bounded, reviewable fix, orders the two
Major operator defects first, and keeps the change documentation-only except
for the shell help text, the contract summary, and a code comment. It makes no
model, strategy, execution, portfolio, edge, profitability, or release claim.

## 2. Current state

- The audit is `Published` at
  `docs/audits/2026-12-04/docs-code-alignment-audit.md`; all ten findings are
  `Verified`; none is `Open`, `Stale`, or `Duplicate` of a prior audit. The
  Planner re-read each finding against `dc654fd5` and confirmed the evidence.
- The plan is `Verified`; PRs #1429–#1433 and the residual #1436 are merged,
  and the merged-tree gate passed. The human accepted the Linux Compose live
  check as the equivalent for `AUD-01` on 2026-12-04. All five task worktrees
  and their local and remote branches are removed; only `main` remains.
- The baseline checks passed: `qr-governance check --all` printed
  `governance check ok`; `qr-governance contract check` printed
  `contract ok: 82 commands, 107 views, 37 errors`; the README and manual
  command tables each have 82 rows; the model registry has 49 indicators,
  150 active events, and 199 validation claims.
- The Windows finding is static: it was proven from the `pki-init` and Compose
  dependency paths, not from a live Windows run. The verification table marks
  that row `Pending` until a clean Windows/WSL host confirms it.
- The prior audits `AUDIT-2026-11-29-whole-project` and
  `AUDIT-2026-11-30-whole-project` contain related fixes in the same files
  (manual chapter structure, client-conformance view count, PKI key check,
  AGENTS improvement-run format). None is the same defect; the Planner records
  them as related, not duplicate.

## 3. Scope

Included:

- Every finding `AUD-2026-12-04-01` to `-10`, in four work items:
  - **W1 Operator docs** — `AUD-01`, `AUD-02`, `AUD-03`: the Windows quick
    start, the off-host CLI claim, and the CLI storage claim.
  - **W2 Reference surfaces** — `AUD-04`, `AUD-05`, `AUD-06`, `AUD-10`: the
    README repository table, the HTTP API compare route, the simulation
    endpoint count, and the `/operations` summary.
  - **W3 Shell help** — `AUD-07`: the two missing environment variables and
    the token fallback line.
  - **W4 Status and history** — `AUD-08`, `AUD-09`: the release-relative
    wording and the historical analytics pointer.
- The targeted docs, help text, contract summary, code comment, tests, and
  generated artifacts those fixes require.
- The Planner's traceability, the independent verification, the audit status
  update to `Fixed` then `Verified`, the AI-log update, the changelog entry,
  and the worktree/branch cleanup.

Explicit non-goals:

- No new feature, command, report, indicator, event, strategy, execution,
  portfolio, analytics, service, schema, migration, dependency, or
  architecture decision.
- No change to the programme boundary, the support matrix, the model or
  strategy contract, the profile model, the auth/token behavior, or the
  meaning of an existing command.
- No new governance checker in this plan. The fixes use the existing contract,
  links, terms, command, manual, and client checks; a durable route-inventory
  or crate-table checker is a separate proposal if the human wants one.
- No fix issue, branch, commit, push, PR, tag, or board move before the human
  approves this plan.

## 4. Assumptions and uncertainty

- A clean Windows/WSL host with Docker Desktop is available for the `AUD-01`
  verification. If it is not, that row is `Blocked`; the doc may still be
  corrected to the full sequence, but the finding cannot be `Fixed` without
  the run or a dated human exception.
- The simulation "eleven endpoints" count intended the distinct route paths.
  The plan chooses "ten research routes" and leaves the operation-level list
  to `http-api.md`. If the human prefers the operation count, the same edit
  says "twelve operations"; the count must name its unit.
- The manual's off-host CLI text may have been intended for the v3 lab. The
  plan does not delete the generic URL feature; it labels the remote path as
  lab/reference-only and states the supported client runs on the gateway host.
- The current research contract is the v3 run record in
  `docs/workflows/run-contract.md` and the `quantrule-research` crate. If the
  human names a different current research-output document, `AUD-09` points
  there instead.
- The `AUD-10` summary change is a client-contract text change. The plan is
  the approval vehicle; if the human rejects it, `AUD-10` becomes a dated
  human `Won't fix` or `Accepted risk`, not an implementation choice.

## 5. Decisions

| # | Decision | Options | Choice | Consequence |
|---|---|---|---|---|
| D1 | Grouping | One PR for all ten / four work items / ten PRs | Four work items | Keeps the code help change separate from the docs, and keeps the operator defects reviewable together. |
| D2 | Windows fix | Full sequence in the doc / remove the snippet / add a script | Full sequence in the doc | No new script or dependency; the doc states the three prerequisites and is testable on a clean host. |
| D3 | Off-host CLI | Rewrite as same-host / delete the URL example / add a boundary exception | Rewrite as same-host, label remote lab-only | Preserves the generic URL feature without claiming a second-machine client. |
| D4 | Endpoint count | Ten routes / twelve operations / remove the count | Ten routes | Matches the router a maintainer edits; `http-api.md` remains the operation list. |
| D5 | `/operations` summary | Last cleanup / cleanup snapshot / leave it | Last cleanup | Names the field the route returns and matches the hourly sweep. |
| D6 | New checker | Add a route/crate checker / use existing checks | Existing checks | Keeps the plan small; a durable checker is a separate requirements decision. |

Approval state: approved by the human on 2026-12-04; implementation started
under #1425–#1428.

## 6. Acceptance criteria

- All ten findings are `Fixed` after merge and `Verified` by the Improvement
  Verifier, or the human records a dated `Won't fix`/`Accepted risk`.
- The Windows quick start in `docs/architecture/deployment.md` names the
  secret, PKI, build, digest, and start sequence; a clean Windows/WSL run
  reaches a healthy stack and accepts a fixture submission, or the row is
  `Blocked` with the named reason.
- The client-access chapter and the agent runbook state the same-host client
  boundary; the remote URL example is labelled lab/reference-only.
- The manual says the shell stores only the default profile; the URL and token
  come from the environment or flags.
- The README repository table covers every workspace member, or states the
  narrower scope it covers.
- `http-api.md` names `GET /runs/{id}/compare`; the simulation count matches
  the route set; the shell `help` names `QUANTRULE_TOKEN_FILE` and
  `QUANTRULE_CA_CERT`; the `/operations` summary says the last cleanup.
- Living docs no longer say "unsupported in the next release" or present
  v0.9.0 as the current distributed status; AGENTS points to the current
  research contract.
- `qr-governance check --all`, `qr-governance contract check`, the README and
  manual command checks, and the full workspace gate pass on the merged tree.
- The audit is `Fixed`/`Verified` with no `Open` finding; the AI log and the
  changelog entry are updated; the fix worktrees and branches are removed and
  the board items remain.

## 7. Work breakdown

### P0 — Planner records (this pass)

- **P0.1** Publish the audit, mark all ten findings `Triaged`, and link the
  proposed plan. (Done in this pass; the audit and plan are uncommitted.)
- **P0.2** Re-verify each finding against `dc654fd5`, mark `Stale`/`Duplicate`
  where needed, and record the result in the audit. (Done: none stale or
  duplicate.)
- **P0.3** Created fix issues
  [#1426](https://github.com/quant-rule/quant-rule/issues/1426),
  [#1425](https://github.com/quant-rule/quant-rule/issues/1425),
  [#1427](https://github.com/quant-rule/quant-rule/issues/1427), and
  [#1428](https://github.com/quant-rule/quant-rule/issues/1428) and created
  one branch/worktree per work item. The board transitions follow the issue
  lifecycle as each branch starts.
- **P0.4** The audit, plan, and AI log were committed as `15e0951e`; the fix
  branches were `e0970087` (W1), `f12c193b` (W2), `1d698d9b` (W3), and
  `a765f99f` (W4). The intended order was the plan commit before the first fix
  branch; commit authorization arrived after implementation, so the plan commit
  followed the fixes. PRs #1429–#1433 merged; the task worktrees and branches
  are removed.

### P1 — W1 operator docs (findings 01–03)

Paths: `docs/architecture/deployment.md`,
`docs/manual/13-client-access.md`, `docs/manual/agent-runbook.md`, and the
README Windows note if the sequence needs one consistent home.

- **P1.1** `AUD-01`: replace the Windows snippet with the full secrets, PKI,
  build, digest, and `up -d --wait` sequence; keep `make up` as the Linux
  default; state that a direct Compose start must create the secret files and
  PKI and set the digest.
- **P1.2** `AUD-02`: rewrite the CLI section and the agent-runbook line to the
  same-host boundary; label the remote URL example lab/reference-only and point
  to ADR-PC-001.
- **P1.3** `AUD-03`: correct the storage sentence to the default profile only,
  with the URL and token from the environment or flags.
- **P1.4** Re-read the chapter and the deployment contract together; the
  same-host statements must not conflict.

### P2 — W2 reference surfaces (findings 04–06 and 10)

Paths: `README.md`, `docs/architecture/http-api.md`,
`docs/architecture/module-map.md`,
`crates/quantrule-simulation-service/src/routes/mod.rs` and `src/main.rs`
(module comments), `crates/quantrule-api/src/operations.rs` and
`crates/quantrule-shell/src/output/operations.rs` (doc comments),
`contracts/client-surface.json`, and the generated shell/docs artifacts.

- **P2.1** `AUD-04`: add the five missing workspace rows to the README
  repository table, including `quantrule-strategy-service`, or state the
  table's narrower scope.
- **P2.2** `AUD-05`: add `GET /runs/{id}/compare` to the HTTP API run endpoint
  group, with the baseline query and the candidate/baseline metric response.
- **P2.3** `AUD-06`: change "eleven endpoints" to "ten research routes" in the
  module map and the service module and binary comments, or the unit the human
  chooses.
- **P2.4** `AUD-10`: change the `operations` contract summary and the matching
  API and shell doc comments to the last cleanup; run
  `qr-governance contract generate --write`; confirm the README, manual, and
  shell table regenerate consistently.
- **P2.5** Keep the contract text change in its own commit so the diff is
  reviewable; no route or command behavior changes.

### P3 — W3 shell help (finding 07)

Paths: `crates/quantrule-shell/src/command/help.rs`, the shell test that
asserts the printed help, and any generated help fixture.

- **P3.1** Add `QUANTRULE_TOKEN_FILE` and `QUANTRULE_CA_CERT` to the help
  environment block.
- **P3.2** Change the token line to name the resolver precedence: explicit
  `--token`, then `QUANTRULE_TOKEN`, then `QUANTRULE_TOKEN_FILE`.
- **P3.3** Add or update a shell output test that fails before the change and
  passes after it.
- **P3.4** This is the only work item that changes executable code; it carries
  a changelog entry and the full gate.

### P4 — W4 status and history (findings 08–09)

Paths: `README.md`, `AGENTS.md`, `docs/architecture/user-journey.md`.

- **P4.1** `AUD-08`: replace "unsupported in the next release" with the
  current v1.8.0 statement, and update the AGENTS distributed-platform status
  to name v1.8.0 as current while keeping v0.9.0 as the first release.
- **P4.2** `AUD-09`: point the AGENTS research-contract sentence to
  `docs/workflows/run-contract.md` and `quantrule-research`; keep
  `docs/analytics/` labelled as history.
- **P4.3** Re-read the support table, release index, and boundary ADR; the
  three must agree.

### P5 — Verification and closure

- **P5.1** Run the full gate on the merged tree: `tools/gate.sh` (target
  directory inside the worktree). The shell-help change makes the change scope
  full; do not rely on the docs-only skip.
- **P5.2** Run `qr-governance check --all` and `qr-governance contract check`;
  run the links and terms checks; confirm the README, manual, and registry
  counts.
- **P5.3** Have the Improvement Verifier re-read the diff, the regression
  guard, the gate, and the audit evidence; move each finding to `Fixed` after
  merge and to `Verified` only on the independent pass.
- **P5.4** Update the AI log, add the changelog entry for the help/contract
  output, and record the traceability rows.
- **P5.5** Remove each fix worktree and its local/remote branch after merge;
  keep the board items. The audit worktree is cleaned only after the audit is
  `Verified` and the human accepts closure.

## 8. Verification

Commands and expected evidence:

| Surface | Command | Expected |
|---|---|---|
| Full gate | `tools/gate.sh` in the fix worktree | `gate passed: full` |
| Governance | `qr-governance check --all` | `governance check ok` |
| Contract | `qr-governance contract check` | `contract ok: 82 commands, 107 views, 37 errors` |
| Commands | README and manual generated table row count | 82 each |
| Registry | `jq` over `docs/registry/indicators.json` and `validation.json` | 49 indicators, 150 active events, 199 claims |
| Windows quick start | Clean Windows/WSL host follows `deployment.md` | `pki-init` completes; ten long-running containers healthy; fixture submission accepted |
| Client boundary | `rg` over the living manual | No off-host claim; remote example labelled lab-only |
| Storage | `rg` and a `QUANTRULE_HOME` inspection | Profile file only; no token or URL |
| README crates | `comm` over `Cargo.toml` members and the README table | Every member covered or scope stated |
| Compare route | `rg` in `http-api.md`; route inventory | `GET /runs/{id}/compare` present |
| Simulation count | `rg`/`jq` over the router and contract | Count unit matches the doc |
| Shell help | `quantrule help` and the shell test | Both variables present; token precedence correct |
| `/operations` | `rg` in the contract and generated docs | "last cleanup" |
| Status/history | `rg` over living docs | No "next release"; AGENTS current; analytics historical |
| Audit closure | `qr-governance check --all` after status update | Published audit with no Open Critical/Major |

Limitations: the Windows row requires a clean host and Docker Desktop; the
other rows are static or shell-level. The browser suite, composed tier, and HA
lab are not required for this docs/help change unless the full gate selects
them; if it does, they must run. No model or strategy behavior is exercised.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0 audit publication | The audit is `Published`; no finding is `Open` | `grep '^- Status:' docs/audits/2026-12-04/docs-code-alignment-audit.md`; `qr-governance check --all` | Published; 9 Verified, 1 In progress; checker ok | Audit published; 9 Verified, 1 In progress; `governance check ok` | Pass | Planner (self-check) | 2026-12-04 | Link to the plan present |
| V02 | P1 `AUD-01` Windows quick start | The snippet creates secrets/PKI, creates the gateway, sets the digest, and starts the stack | Read `deployment.md`; clean isolated Compose run; `docker compose ps`; `tools/verify.sh` | Healthy stack; submission accepted | Linux Compose live check: `create gateway` → digest `e9446c23…`; 10 healthy; one-shot jobs exited; `/health` and `/version`; `tools/verify.sh` canonical digest `d15bc64f…`; Windows PowerShell/WSL syntax unexecuted; human accepted the Linux equivalent 2026-12-04 | Pass | Implementer (self-check) | 2026-12-04 | Residual #1435, PR #1436; accepted Linux Compose evidence |
| V03 | P1 `AUD-02`/`AUD-03` operator docs | Same-host boundary and profile-only storage are stated | `rg` in manual 13 and the agent runbook; `QUANTRULE_HOME` inspection | No off-host claim; no token/URL stored | Manual 13 and the runbook state the same-host boundary; storage sentence corrected; `rg` finds no off-host claim | Pass | Implementer (self-check) | 2026-12-04 | ADR-PC-001 is the authority |
| V04 | P2 `AUD-04` README crates | Every workspace member is covered or the scope is stated | `comm` over `Cargo.toml` members and the README table | No missing member | 19 crate rows; `comm` reports no missing workspace member | Pass | Implementer (self-check) | 2026-12-04 | Includes the seventh service |
| V05 | P2 `AUD-05` compare route | `GET /runs/{id}/compare` is in the HTTP API table | `rg`; route inventory | Route present | Row present at `docs/architecture/http-api.md:47` | Pass | Implementer (self-check) | 2026-12-04 | Candidate/baseline metrics |
| V06 | P2 `AUD-06` simulation count | The count names its unit and matches the router | `rg`/`jq` over the route file and contract | Ten routes or twelve operations | Ten research routes; router count is 10 | Pass | Implementer (self-check) | 2026-12-04 | Unit is distinct paths |
| V07 | P3 `AUD-07` shell help | `help` names both variables and the token precedence | `quantrule help`; shell output test | Both present; precedence correct | `the_help_names_the_token_file_and_private_ca` passes; baseline has 0 occurrences | Pass | Implementer (self-check) | 2026-12-04 | Only code change |
| V08 | P2 `AUD-10` operations summary | The summary says the last cleanup | `rg` in the contract, generated docs, and code doc comments; `contract check` | "last cleanup" | Contract, README, manual, and the operations/simulation code docs say last cleanup or ten routes; `contract check` ok | Pass | Implementer (self-check) | 2026-12-04 | Artifacts regenerated |
| V09 | P4 `AUD-08`/`AUD-09` status/history | No stale release-relative wording; current research contract cited | `rg` over README, AGENTS, user-journey | Clean | No "next release"; AGENTS names v1.8.0 current and the run contract current | Pass | Implementer (self-check) | 2026-12-04 | `docs/analytics/` remains history |
| V10 | P5 full gate | The full workspace gate passes | `tools/gate.sh` | `gate passed: full` | `gate passed: full with CARGO_TARGET_DIR=<W3>/target/gate`; `governance check ok`; docs generated | Pass | Implementer (self-check) | 2026-12-04 | W3 branch; merged-tree rerun is V15 |
| V11 | P5 docs checks | Governance, contract, links, terms, command counts pass | `qr-governance check --all`; `contract check`; row counts | All pass | `check --all` passes on W1/W2/W3/W4; `contract check` ok | Pass | Implementer (self-check) | 2026-12-04 | No test weakening |
| V12 | P5 audit closure | Every finding is `Fixed` then independently `Verified` | Audit status and the Verifier record | 10 Verified or dated human exceptions | 10 Verified; the human accepted the Linux Compose live check as the equivalent for `AUD-01` on 2026-12-04 | Pass | Improvement Verifier (sequential; disclosed) | 2026-12-04 | Human acceptance recorded; Windows syntax unexecuted |
| V13 | P5 changelog and AI log | The help/contract output has one entry; the log records the work | `rg` in `CHANGELOG.md`; AI log review | Entry present; log current | `CHANGELOG.md` Changed entry added; the AI log records the Planner and execution passes | Pass | Implementer (self-check) | 2026-12-04 | Docs-only items need no entry |
| V14 | P5 cleanup | Fix worktrees and branches are removed; board items stay | `git worktree list`; `git branch -a`; board read | Clean; Done items remain | Only the `main` worktree remains; local and remote task branches are deleted; the board issues and PRs are `Done` | Pass | Implementer (self-check) | 2026-12-04 | Board is append-only |
| V15 | P5 merged-tree gate | The full gate passes on the merged tree | `tools/gate.sh` after merge | `gate passed: full` | `gate passed: full` on `main` at `1d227d0d`; `governance check ok` | Pass | Improvement Verifier (sequential; disclosed) | 2026-12-04 | Merged after #1433 |

## 10. Traceability

| Finding | Severity | Work item | Fix issue | PR | Verification |
|---|---|---|---|---|---|
| `AUD-2026-12-04-01` | Major | W1 + residual | [#1426](https://github.com/quant-rule/quant-rule/issues/1426); [#1435](https://github.com/quant-rule/quant-rule/issues/1435) | [#1431](https://github.com/quant-rule/quant-rule/pull/1431); [#1436](https://github.com/quant-rule/quant-rule/pull/1436) | V02 |
| `AUD-2026-12-04-02` | Major | W1 operator docs | [#1426](https://github.com/quant-rule/quant-rule/issues/1426) | [#1431](https://github.com/quant-rule/quant-rule/pull/1431) | V03 |
| `AUD-2026-12-04-03` | Minor | W1 operator docs | [#1426](https://github.com/quant-rule/quant-rule/issues/1426) | [#1431](https://github.com/quant-rule/quant-rule/pull/1431) | V03 |
| `AUD-2026-12-04-04` | Minor | W2 reference surfaces | [#1425](https://github.com/quant-rule/quant-rule/issues/1425) | [#1432](https://github.com/quant-rule/quant-rule/pull/1432) | V04 |
| `AUD-2026-12-04-05` | Minor | W2 reference surfaces | [#1425](https://github.com/quant-rule/quant-rule/issues/1425) | [#1432](https://github.com/quant-rule/quant-rule/pull/1432) | V05 |
| `AUD-2026-12-04-06` | Minor | W2 reference surfaces | [#1425](https://github.com/quant-rule/quant-rule/issues/1425) | [#1432](https://github.com/quant-rule/quant-rule/pull/1432) | V06 |
| `AUD-2026-12-04-07` | Minor | W3 shell help | [#1427](https://github.com/quant-rule/quant-rule/issues/1427) | [#1430](https://github.com/quant-rule/quant-rule/pull/1430) | V07 |
| `AUD-2026-12-04-08` | Minor | W4 status and history | [#1428](https://github.com/quant-rule/quant-rule/issues/1428) | [#1433](https://github.com/quant-rule/quant-rule/pull/1433) | V09 |
| `AUD-2026-12-04-09` | Minor | W4 status and history | [#1428](https://github.com/quant-rule/quant-rule/issues/1428) | [#1433](https://github.com/quant-rule/quant-rule/pull/1433) | V09 |
| `AUD-2026-12-04-10` | Minor | W2 reference surfaces | [#1425](https://github.com/quant-rule/quant-rule/issues/1425) | [#1432](https://github.com/quant-rule/quant-rule/pull/1432) | V08 |

## Merged

| Work item | Issue | PR | Merge commit |
|---|---|---|---|
| Records | — | [#1429](https://github.com/quant-rule/quant-rule/pull/1429) | `6b313226` |
| W1 operator docs | [#1426](https://github.com/quant-rule/quant-rule/issues/1426) | [#1431](https://github.com/quant-rule/quant-rule/pull/1431) | `9235871c` |
| W2 reference surfaces | [#1425](https://github.com/quant-rule/quant-rule/issues/1425) | [#1432](https://github.com/quant-rule/quant-rule/pull/1432) | `cb24947b` |
| W3 shell help | [#1427](https://github.com/quant-rule/quant-rule/issues/1427) | [#1430](https://github.com/quant-rule/quant-rule/pull/1430) | `3ae925d0` |
| W4 status and history | [#1428](https://github.com/quant-rule/quant-rule/issues/1428) | [#1433](https://github.com/quant-rule/quant-rule/pull/1433) | `1d227d0d` |
| Residual create gateway | [#1435](https://github.com/quant-rule/quant-rule/issues/1435) | [#1436](https://github.com/quant-rule/quant-rule/pull/1436) | `a5c54e66` |

The merged tree at `1d227d0d` passed `tools/gate.sh` with `gate passed: full`
and `governance check ok`; the residual merge `a5c54e66` also passed the full
gate. The residual worktree and branch are removed. All ten findings are
`Verified`; the human accepted the Linux Compose live check as the equivalent
for `AUD-01` on 2026-12-04. Only the `main` worktree remains; the board items
remain `Done`.

## 11. Risks and recovery

| Risk | Mitigation | Recovery |
|---|---|---|
| The Windows PowerShell/WSL syntax is unexecuted | The Linux Compose live check covers the platform-independent sequence; the human accepted the equivalent on 2026-12-04 | Recorded human acceptance; no Windows run claim |
| The off-host rewrite accidentally promises remote support | Re-read against ADR-PC-001 and the services table | Revert the wording and return to the review gate |
| The contract summary change drifts generated files | Run `contract generate --write` and `contract check` in one commit | Regenerate; do not hand-edit generated files |
| The shell help change breaks a snapshot test | Update the test with the printed output; do not weaken it | Restore the prior line and fix the test expectation |
| A finding no longer reproduces | Mark it `Stale` with a dated note; remove it from the fix scope | Planner updates the plan and traceability |
| A fix needs a new checker or a behavior change | Stop; the plan excludes it | New requirements/design issue and human approval |
| The full gate selects the browser/composed/HA tiers | Run what the gate selects; do not skip a needed job | Record the actual result; a skip is not a pass |

## 12. Stop conditions

Stop and request human direction when:

- a fix changes a command's meaning, a schema, an auth or token behavior, a
  dependency, or the support boundary;
- the Windows verification cannot run and the human does not accept a
  static-only completion;
- the contract summary change is rejected or the generated artifacts cannot be
  regenerated cleanly;
- a finding is stale or a duplicate and the plan's traceability must change;
- a verification row fails and the correction expands the approved scope;
- a fix would need a new governance checker or a new test-tier policy;
- a worktree or branch cannot be cleaned safely, or a board item would need to
  be removed or reopened.

## 13. Quant, security, and review roles

- Quant Researcher, Quant Developer, Quant Validator: not required. The plan
  changes documentation, help text, a contract summary, and a code comment; it
  does not change model, strategy, execution, portfolio, or analytics behavior.
- Security and Privacy Reviewer: not required for behavior, but the `AUD-03`
  wording is reviewed against the token and profile code so the docs do not
  imply a secret is stored. If the review discovers a real storage change is
  needed, stop: that is a new security decision.
- Test Engineer: required for the shell help output test and the docs checks.
- Code Reviewer: required for the full diff, especially the contract summary
  and the shell help text.
- Improvement Verifier: required to move the findings from `Fixed` to
  `Verified` after merge.
- Human: approves this plan, the contract summary change, the Windows
  verification evidence, and the final acceptance.

## 14. Related records

- [Audit Workflow](../../workflows/audit-workflow.md)
- [Execution Plan Workflow](../../workflows/execution-plan.md)
- [Audit record](../../audits/2026-12-04/docs-code-alignment-audit.md)
- [AI transparency log](../../ai-transparency-log/2026-12-04/docs-code-alignment-audit.md)
- [Programme boundary ADR](../../adr/2026-11-29/1230-programme-boundary.md)
- [`AGENTS.md`](../../../AGENTS.md) sections 2, 6, 8, 9, 11, 13, 14
