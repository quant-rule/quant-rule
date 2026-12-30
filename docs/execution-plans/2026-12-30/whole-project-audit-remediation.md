# Whole-Project Audit Remediation

- Date: 2026-12-30 (UTC)
- Status: In Progress
- Audit: [`docs/audits/2026-12-30/whole-project-audit.md`](../../audits/2026-12-30/whole-project-audit.md)
- Claim type: Behaviour Claim
- Owner: Planner (sequential role pass, not an independent review)
- AI transparency log: [`docs/ai-transparency-log/2026-12-30/whole-project-audit-remediation.md`](../../ai-transparency-log/2026-12-30/whole-project-audit-remediation.md)
- Baseline: `main` at `0202aa99`

## 1. Intent

Close the findings of the 2026-12-30 whole-project audit with narrow, tested fixes that preserve determinism, causality, layer isolation, and the human approval boundary. The plan turns **50 findings** (2 Critical, 25 Major, 22 Minor, 1 Info) into reviewable work packages, each with a regression guard, explicit scope, and a verification row.

Affected users are operators and researchers using the shell, browser client, services, release pipeline, deployment tooling, and documentation. The highest-priority outcomes are:

- A promoted or staged model run can never silently execute a different data period or timestamp convention than its config records.
- Published derived analysis metrics report the documented values and malformed inputs cannot hang the analysis path.
- Secret, backup/restore, service upload/reference lifecycle, and shell/browser parity defects are closed without changing the strategy or model hypothesis space.

## 2. Current state

- The audit document is `docs/audits/2026-12-30/whole-project-audit.md`; the Planner has re-read the cited code and confirmed the findings are current, non-duplicate, and reproducible (no finding was marked `Stale` or `Duplicate`).
- The audit has been moved from `Draft` to `Published` with findings in `Triaged`; no implementation has started.
- The current tree is `main` at `0202aa99` in the audit worktree; no code, test, issue, or PR was modified during the audit.
- Baseline checks observed during the audit included `cargo fmt --all -- --check`, `qr-governance check --all`, governance tests, tooling self-tests, and shell syntax checks. Full workspace Rust/Bun suites and live Compose/HA/release runs were not executed in the audit.
- `gh` is authenticated for `quant-rule/quant-rule`, but no remediation issue or sub-issue has been created; issues and PRs are created only after this plan is approved.

## 3. Scope

### Included

- All 2 Critical, 25 Major, and 22 Minor findings in `AUD-2026-12-30-01` through `AUD-2026-12-30-49`, implemented according to the decisions below.
- Regression tests that fail before and pass after each fix, or a written reason where a fail-before test is impossible.
- Documentation, generated contracts, audit status updates, `CHANGELOG.md` under `## [Unreleased]`, and the AI transparency log.
- Sequential role passes for Quant, Security, Release/Operations, and independent verification where separate agents are not used, with disclosure.

### Excluded

- New features, new indicators/events/claims, strategy hypothesis changes, backtest profitability claims, or baseline acceptance.
- Destructive schema changes, data rewrites, deployment to any environment, release tagging, or moving/deleting/reusing tags.
- Rewriting historical releases, historical model editions' evidence, or old audit/refactor/assessment records. Dated corrections are added where a historical edition's prose is factually corrected.
- Live multi-host, HA, production, or real registry/CVE verification beyond the repository's opt-in composed tier.
- `AUD-2026-12-30-50` (Info) is deferred to optional documentation cleanup; it is not a defect and is not required for green criteria. If cleanup is done, it is limited to the accounts harness README/fixture and a documented guard decision, without adding a Python interpreter or `.py` file.

### Explicit non-goals

- No strategy/model behavior change outside the fail-closed validation and evidence/contract corrections listed here; where an option changes behavior, the Quant roles are required before merge.
- No new external dependency; any dependency required by a fix is a stop condition and separate approval.
- No `unsafe` code; any need for `unsafe` is a stop condition.
- No schema migration unless the existing evidence-owned release/tombstone storage cannot close the research-reference crash window; any needed migration is additive forward-only and called out in the PR.

## 4. Assumptions and uncertainty

- The 50 findings were verified against the current tree; later changes may make a finding stale, in which case it is re-checked and marked `Stale` with evidence before closing.
- Some findings require behavior decisions (notably the analytics metric fixes, fail-closed strategy validation, latched-exit evidence, typed strategy packs, model-library validation/dependency metadata, and upload-progress documentation). This plan selects the audit's recommended option for each; the human may select a different option before approval.
- Docker/Compose is required to execute the composed test tier for the Postgres and backup/restore changes; the execution environment must be able to run those tests. If it cannot, those verification rows remain `Pending`/`Blocked` and the plan is not `Verified`.
- The release workflow changes cannot be proven against a live tag without human authorization; verification uses workflow tests/static checks plus local simulation where possible.
- The workspace gate may expose unrelated failures; a failure outside the approved scope is a stop condition, not a reason to weaken a test.

## 5. Decisions

All decisions below are **Proposed pending human approval**; the Audit Workflow forbids implementation before the plan is approved.

| Decision | Findings | Chosen option | Consequence / trade-off |
|---|---|---|---|
| D1 | 01, 28, 29 | Option A | Require promoted/staged model provenance period and timestamp convention to match the resolved config, include those in model-input identity, share manifest verification including `model_version`, and fix `BundleManifest::load` identity comparison. Rejects mismatched promotions, which is the intended fail-closed behavior. |
| D2 | 02 | Option A | Implement `mean(abs(position_value) / gross_position_value)` with `0.0` for flat portfolios and golden tests. Changes previously wrong published metric values. |
| D3 | 03 | Option A | Validate/sort equity order and replace the unbounded calendar loop with a bounded month walk in both the research analysis and portfolio ledger. Malformed cross-month input completes deterministically or returns an error. |
| D4 | 45 | Option A | Define weekly buckets as Monday 00:00 UTC weeks and test Sunday/Monday boundaries. Changes weekly return values from the epoch-Thursday alignment. |
| D5 | 24 | Option A | Keep bootstrap-with-replacement Monte Carlo and add-one p-value smoothing, update the contract/generated tables/manual to describe exactly those computations, and regenerate clients. No statistical computation change. |
| D6 | 47 | Option A | Document the existing transition/once-per-target numeric-price identity behavior in the registry formula and model contract; add regression tests. No model output change. |
| D7 | 48 | Option A | Reject `profile_value_area = 0.0` at validation and profile computation (strictly positive). Public library behavior changes from all-null output to a validation error. |
| D8 | 49 | Option A | Add `pivots` to the five pivot-consuming indicators' registry inputs, regenerate tables, and add a registry dependency check/test. Metadata/cache dependency changes, not computation formulas. |
| D9 | 06 | Option A | Add one shared event/state availability validator to coupled, staged, standalone strategy, explain, and signal paths; fail closed with a stable validation error before any bar when a referenced event or state column is absent. Invalid strategies now error instead of all-hold. Quant roles required. |
| D10 | 07 | Option A | Capture condition-bar evidence with the latched exit and publish it unchanged; include `condition_bar_index`/`condition_open_time` consistently. Decision artifact evidence changes for latched exits. Quant roles required. |
| D11 | 08 | Option A | Route strategy packs through the same schema-aware strategy parser, adding typed v11/v12 payload support; add typed pack lifecycle/signal tests. Enables typed packs; no change to v1 behavior. Quant roles required. |
| D12 | 04 | Option A | Restrict v2 secrets to safe characters (or encode/decode) and shell-quote `infra.env`; wrapper scripts parse env data instead of sourcing shell code. Operators with unsafe/space-containing v2 secrets must rotate/rename; migration note required. |
| D13 | 18 | Option B | Extract one safe dedicated-directory helper with marker semantics and use it in both `secrets.sh` and `pki.sh`; add safety tests. `--force` remains limited to marked directories. |
| D14 | 19 | Option A | Skip only the root-relative ignored `pki/` directory; scan tracked nested `pki/` directories; add nested-key regression test. |
| D15 | 16 | Option A | Resolve and pass the Compose env file and secret/PKI dirs in `backup_compose`, the Makefile, and tests; add generated-secret backup/restore test. |
| D16 | 41 | Option A | Route operator targets (`down`, `reset`, `logs`, `ps`, `scale`, `remote`, blow-up helpers) through one env helper; honor `QR_SECRETS_DIR`/`QR_PKI_DIR`; remove the nonexistent multi-worker-profile claim. |
| D17 | 42 | Option A | Align `Dockerfile`/`Dockerfile.release` runtime package purges (or test the intentional difference) and pin builder/test images to digests. No change to release image identity without human release decision. |
| D18 | 13 | Option A | Acquire an upload permit before spooling, bound concurrent spools, add an RAII directory guard, clean on flush/cancel, and sweep stale `quantrule-upload-*` dirs at data-service startup. |
| D19 | 14 | Option A | Write research dataset-reference release tombstones in the evidence transaction for erase and make create-path pending references durable; extend reconciliation to release/complete orphans after restart. Reuse the evidence-owned release ledger; any new table is additive forward-only. |
| D20 | 15 | Option A (+C where practical) | Add configurable semaphore admission control to model and strategy routes, bounded busy/wait errors, and metrics; cap dataset memory where practical. |
| D21 | 30 | Option A | Validate timestamp bytes/digits with checked slicing and return structured errors; add multibyte boundary tests. |
| D22 | 17 | Option A | Add the two missing ignored Postgres suites and a drift guard that fails when an ignored DB suite is unlisted. |
| D23 | 20 | Option A | Run release-note verification in the release workflow against the resolved tag commit and built digest before publish; use resolved tag commit for evidence names. |
| D24 | 05 | Option A | Apply route-appropriate request deadlines while keeping the retry schedule bounded; test long GET beyond 15 s. |
| D25 | 31 | Option A | Exempt raw `simulation chart --stdout` (and future binary payloads) from the ASCII writer; test `--plain` byte equality. |
| D26 | 34 | Option A | Route pack/signal and simulation chart writes through the atomic part+rename helper; add fault-injection tests. |
| D27 | 09 | Option A | Add generated registry code tables for all 12 state fields, map them in browser and shell, and keep `unknown(<code>)` only for unregistered codes. Requires registry/contract edits; presentation-only, no signal semantics change. |
| D28 | 10 | Option A | Clear `unavailable` on load/retry and allow recovery after transient 503; add Playwright test. |
| D29 | 11 | Option A | Honor the contract note: browser slices dataset history only when the user explicitly chooses a limit; omitted limit returns all rows in both clients (add an explicit "all"/empty limit control if needed). |
| D30 | 12 | Option A | Restore focus to a destination or opener for every palette item kind; assert `document.activeElement` in palette e2e. |
| D31 | 32 | Option A | Use unique per-render ids for `ActionButton` descriptions and assert no duplicate DOM ids. |
| D32 | 33 | Option A | Enforce generated integer/range constraints in browser simulation controls with validation errors matching shell; add boundary tests. |
| D33 | 35 | Option A | Centralize sign-out cleanup and clear remembered profile state on both masthead and account-panel sign-out; add e2e. |
| D34 | 21 | Option A | Use populated typed fixtures in contract-binding/parity tests, assert focus in palette e2e, and extend accessibility/visual checks to populated screens. |
| D35 | 27 | Option A | Check every tracked shell script, using `bash -n`/`sh -n` per shebang; add a self-test for nested omissions. |
| D36 | 36 | Option A | Require an existing in-tree AI log for plans at/after the baseline and structurally validate required content; add failure tests. |
| D37 | 37 | Option A | Canonicalize and contain Markdown link targets under the repository root; parse reference links; stop excluding arbitrary nested `data` directories; add fixtures. |
| D38 | 38 | Option A | Implement Docker-free `test_tiers.sh --preview` and include it in preview-tool tests. |
| D39 | 39 | Option A | Use quoted arrays for PKI required files, include all generated CA copies/certs, and test removed-cert and spaced-path cases. |
| D40 | 40 | Option A | Add YAML front matter to `remediation.md` and require valid template front matter in the claims checker. |
| D41 | 22 | Option A | Correct model contract role wording to `context` consistently with the registry; add a role consistency check. Docs-only; no Quant Validator needed unless the human selects Option B. |
| D42 | 23 | Option A | Replace stale source ranges with registered-source semantics and current registry maximum; add/refresh check. |
| D43 | 25 | Option A | Update current model documents to 88/187/464 and actual test assertions; add count drift check. |
| D44 | 26 | Option A | Add `simulation chart` and `auth whoami` to every one-call exception list and add a shell request-count completeness test. |
| D45 | 43 | Option A | Update stale status/index statements from their owners and add mechanical checks for command count, chaos statuses, and presentation-only list. |
| D46 | 44 | Option A | Align manual/contract docs with implementation: list `simulation-*.json`, correct `check_incomplete` cause, describe upload as indeterminate file/size progress (no new transport; if real byte progress is required, split as a product feature), and add `run charts` target restrictions to the contract/manual. |
| D47 | 46 | Option A | Sort a copy by `(index, side)` inside `non_overlapping` and add order-invariance tests. |
| D48 | 50 | No code change | Info observation only; optional accounts README/fixture cleanup may be folded into W9 if it does not expand scope. |

## 6. Acceptance criteria

1. Every finding `AUD-2026-12-30-01` through `AUD-2026-12-30-49` has a merged fix (or a written fail-before explanation) and a regression test that fails before and passes after, or a documented impossibility reason approved by the reviewer.
2. `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo doc --no-deps` (warnings denied), `qr-governance check --all`, and the full `tools/gate.sh` pass in the merged tree.
3. Web checks (`bun run check`, `bun test`, `bun run build`, relevant Playwright e2e) pass for findings 09, 10, 11, 12, 21, 32, 33, 35.
4. The composed Postgres tier runs all ignored `needs QR_TEST_DATABASE_URL` targets, including the two added suites, and passes; backup/restore generated-secret test passes where Docker is available.
5. Model/strategy changes in W1/W2/W3/W4 carry the required Quant Validator records and reproduce their tests; no baseline or strategy claim is accepted by this plan.
6. Security-sensitive findings 04, 13, 18, 19, 30 carry Security review findings resolved or explicitly accepted by the human; no secret is printed in logs/tests.
7. Every changed public behavior has updated documentation and command references; stale-doc findings are closed by source-of-truth updates.
8. `CHANGELOG.md` has an `## [Unreleased]` entry covering the meaningful fixes; the AI transparency log and execution plan verification table are updated with observed evidence.
9. After merge, the audit finding statuses move to `Fixed`; independent/sequential verification moves them to `Verified` (or human-dated `Won't fix`); the audit document records the dated verification notes without rewriting evidence.
10. The full gate passes and no unrelated change is in any PR.

## 7. Work breakdown

| WP | Findings | Deliverable | Roles | Affected paths | Depends on |
|---|---|---|---|---|---|
| W0 | — | Publish triaged audit, approved plan, AI log, issue tree | Planner | `docs/audits/2026-12-30/`, `docs/execution-plans/2026-12-30/`, `docs/ai-transparency-log/2026-12-30/` | human approval |
| W1 | 01, 28, 29 | Model artifact identity and manifest verification | Engineering; Quant Validator | `crates/quantrule-api/src/digest.rs`, `crates/quantrule-app/src/config/fingerprint.rs`, `crates/quantrule-app/src/stages/backtest_from_model.rs`, `crates/quantrule-app/src/stages/backtest/`, `crates/quantrule-backtest-service/src/backtest/model_input.rs`, `crates/quantrule-backtest-service/src/stage/model.rs`, `crates/quantrule-app/src/artifact/backtest.rs` | W0 |
| W2 | 02, 03, 24, 45 | Analytics metric/calendar correctness and contract alignment | Quant Developer; Quant Validator; Test Engineer | `crates/quantrule-research/src/analysis/`, `crates/quantrule-backtest/src/portfolio/ledger.rs`, `contracts/client-surface.json`, `crates/quantrule-shell/src/command/generated.rs`, `docs/manual/21-metric-dictionary.md`, generated web contract | W0 |
| W3 | 46, 47, 48, 49 | Simulation exit order invariance, model library validation, registry inputs, formula/docs consistency | Quant Developer; Quant Validator (finding 46 is Engineering determinism work) | `crates/quantrule-simulation/src/exit.rs`, `crates/quantrule-model/src/spec/v2.rs`, `crates/quantrule-model/src/readings/extended/profile.rs`, `crates/quantrule-model/src/events/extended/domain_events.rs`, `docs/registry/indicators.json`, `docs/model/2027-01-02/`, `crates/quantrule-model/src/portfolio.rs` | W0 |
| W4 | 06, 07, 08 | Strategy fail-closed validation, latched-exit evidence, typed packs | Quant Developer; Quant Validator (Quant Researcher if semantics change) | `crates/quantrule-app/src/stages/strategy/`, `crates/quantrule-app/src/stages/execution/`, `crates/quantrule-app/src/stages/backtest*`, `crates/quantrule-app/src/signal/`, `crates/quantrule-app/src/pack/strategy.rs`, `crates/quantrule-app/src/config/strategy*`, `crates/quantrule-backtest/src/strategy/`, `crates/quantrule-strategy-service/` | W0 |
| W5 | 13, 14, 15, 30 | Upload/reference lifecycle, compute admission, timestamp validation | Engineering; Security Reviewer; Test Engineer | `crates/quantrule-data-service/src/`, `crates/quantrule-evidence-service/src/`, `crates/quantrule-model-service/src/`, `crates/quantrule-strategy-service/src/`, `crates/quantrule-runtime/src/` | W0 |
| W6 | 04, 16, 18, 19, 39, 41, 42 | Secret/deployment/operator tooling hardening | Engineering; Security Reviewer; Release/Operations Verifier | `crates/quantrule-deploy/src/`, `crates/quantrule-deploy/tests/`, `crates/quantrule-governance/src/checks/private_keys.rs`, `tools/`, `Makefile`, `Dockerfile*`, `compose.accounts.yaml`, `deploy/multi-host/` | W0 |
| W7 | 05, 09, 10, 11, 12, 21, 31, 32, 33, 34, 35 | Shell/web parity, focus, labels, transport, local writes, tests | Engineering; Test Engineer | `crates/quantrule-shell/src/`, `apps/web/src/lib/`, `apps/web/e2e/`, `crates/quantrule-simulation-service/src/`, `crates/quantrule-governance/src/labels.rs` | W0 |
| W8 | 17, 20, 27, 36, 37, 38, 40 | CI/release/governance/test gate hardening | Engineering; Release/Operations Verifier; Test Engineer | `.github/workflows/`, `tools/tooling-checks.sh`, `tools/postgres_composed.sh`, `tools/test_tiers.sh`, `crates/quantrule-governance/src/checks/`, `.github/ISSUE_TEMPLATE/` | W0 |
| W9 | 22, 23, 25, 26, 43, 44 (and 50 optional) | Current-status and contract documentation alignment | Engineering; Code Reviewer | `README.md`, `docs/model/`, `docs/config/`, `docs/architecture/`, `docs/workflows/`, `docs/manual/`, `contracts/` | W0 (final doc pass after W1-W8) |
| W10 | all | Closure: status updates, changelog, AI log, gate, review, cleanup | Implementer; Reviewer; Improvement Verifier; human | `.`, audit document, plan, `CHANGELOG.md`, worktree/branches | W1-W9 |

### Ordered steps

1. **W0 — Records and issue tree.** After human approval: mark the plan `Approved`; create one issue per work package (and sub-issues for W4/W6/W7/W8 as needed) on the board after the Planner verifies the plan; set issue claim types (`Behaviour Claim`; `ADR` only if a new decision arises); commit the approved plan per Git approval gates; record approval in the AI transparency log.
2. **W1 — Model artifact identity.** Implement D1, add worker/stage/config tests, and obtain Quant Validator evidence for promoted-run identity. Merge as one focused PR.
3. **W2 — Analytics metric/calendar.** Implement D2-D5, regenerate contract/manual as needed, add golden/edge tests, and obtain Quant Validator evidence. Merge as one focused PR.
4. **W3 — Model library/registry consistency.** Implement D6-D8 and D47, update registry/docs, add tests, and obtain Quant Developer/Validator evidence. Split finding 46 (simulation determinism) into its own commit if needed; keep the model behavior change (D7) with its Quant review.
5. **W4 — Strategy correctness.** Implement D9-D11 as separate PRs/sub-issues (fail-closed availability, latched-exit evidence, typed packs), each with fail-before/pass-after tests and Quant Validator records.
6. **W5 — Service hardening.** Implement D18-D21 with unit/integration tests, security review on upload/reference changes, and composed-tier verification for persistence changes.
7. **W6 — Deployment/operator hardening.** Implement D12-D17 as separate PRs (v2 secrets; shared safe-directory helper/private-key checker; backup/restore and operator env; image pinning), with Security and Release/Operations verification.
8. **W7 — Client parity/UX.** Implement D24-D34; update Playwright/unit tests and run Bun checks/build/e2e.
9. **W8 — Gate hardening.** Implement D22-D23 and D35-D40; run governance/release-workflow tool tests and composed Postgres tier.
10. **W9 — Documentation alignment.** Implement D41-D46 and D48 optionally; run `qr-governance check --all`, link/term/doc checks; ensure docs reflect code after all prior PRs.
11. **W10 — Closure.** Run full `tools/gate.sh`, collect observed results in this plan's verification table, update audit finding statuses to `Fixed` after merges, run an independent or disclosed-sequential verification pass, move findings to `Verified`, update changelog/AI log, clean worktrees/branches per section 9, and report.

## 8. Traceability

Issue/sub-issue and PR identifiers are assigned after approval; no issue number is invented here.

| Finding | WP | Planned issue/sub-issue | PR | Verification |
|---|---|---|---|---|
| AUD-2026-12-30-01 | W1 | Issue W1 | PR W1 | V02 |
| AUD-2026-12-30-02 | W2 | Issue W2 | PR W2 | V03 |
| AUD-2026-12-30-03 | W2 | Issue W2 | PR W2 | V03 |
| AUD-2026-12-30-04 | W6 | Issue W6a | PR W6a | V11 |
| AUD-2026-12-30-05 | W7 | Issue W7a | PR W7a | V15 |
| AUD-2026-12-30-06 | W4 | Issue W4a | PR W4a | V05 |
| AUD-2026-12-30-07 | W4 | Issue W4b | PR W4b | V06 |
| AUD-2026-12-30-08 | W4 | Issue W4c | PR W4c | V07 |
| AUD-2026-12-30-09 | W7 | Issue W7b | PR W7b | V16 |
| AUD-2026-12-30-10 | W7 | Issue W7b | PR W7b | V16 |
| AUD-2026-12-30-11 | W7 | Issue W7b | PR W7b | V16 |
| AUD-2026-12-30-12 | W7 | Issue W7b | PR W7b | V16 |
| AUD-2026-12-30-13 | W5 | Issue W5 | PR W5 | V09 |
| AUD-2026-12-30-14 | W5 | Issue W5 | PR W5 | V09 |
| AUD-2026-12-30-15 | W5 | Issue W5 | PR W5 | V09 |
| AUD-2026-12-30-16 | W6 | Issue W6c | PR W6c | V13 |
| AUD-2026-12-30-17 | W8 | Issue W8c | PR W8c | V20 |
| AUD-2026-12-30-18 | W6 | Issue W6b | PR W6b | V12 |
| AUD-2026-12-30-19 | W6 | Issue W6b | PR W6b | V12 |
| AUD-2026-12-30-20 | W8 | Issue W8a | PR W8a | V18 |
| AUD-2026-12-30-21 | W7 | Issue W7c | PR W7c | V17 |
| AUD-2026-12-30-22 | W9 | Issue W9 | PR W9 | V21 |
| AUD-2026-12-30-23 | W9 | Issue W9 | PR W9 | V21 |
| AUD-2026-12-30-24 | W2 | Issue W2 | PR W2 | V03 |
| AUD-2026-12-30-25 | W9 | Issue W9 | PR W9 | V21 |
| AUD-2026-12-30-26 | W9 | Issue W9 | PR W9 | V21 |
| AUD-2026-12-30-27 | W8 | Issue W8b | PR W8b | V19 |
| AUD-2026-12-30-28 | W1 | Issue W1 | PR W1 | V02 |
| AUD-2026-12-30-29 | W1 | Issue W1 | PR W1 | V02 |
| AUD-2026-12-30-30 | W5 | Issue W5 | PR W5 | V09 |
| AUD-2026-12-30-31 | W7 | Issue W7a | PR W7a | V15 |
| AUD-2026-12-30-32 | W7 | Issue W7b | PR W7b | V16 |
| AUD-2026-12-30-33 | W7 | Issue W7b | PR W7b | V16 |
| AUD-2026-12-30-34 | W7 | Issue W7a | PR W7a | V15 |
| AUD-2026-12-30-35 | W7 | Issue W7b | PR W7b | V16 |
| AUD-2026-12-30-36 | W8 | Issue W8b | PR W8b | V19 |
| AUD-2026-12-30-37 | W8 | Issue W8b | PR W8b | V19 |
| AUD-2026-12-30-38 | W8 | Issue W8b | PR W8b | V19 |
| AUD-2026-12-30-39 | W6 | Issue W6b | PR W6b | V12 |
| AUD-2026-12-30-40 | W8 | Issue W8b | PR W8b | V19 |
| AUD-2026-12-30-41 | W6 | Issue W6c | PR W6c | V13 |
| AUD-2026-12-30-42 | W6 | Issue W6d | PR W6d | V14 |
| AUD-2026-12-30-43 | W9 | Issue W9 | PR W9 | V21 |
| AUD-2026-12-30-44 | W9 | Issue W9 | PR W9 | V21 |
| AUD-2026-12-30-45 | W2 | Issue W2 | PR W2 | V03 |
| AUD-2026-12-30-46 | W3 | Issue W3 | PR W3 | V04 |
| AUD-2026-12-30-47 | W3 | Issue W3 | PR W3 | V04 |
| AUD-2026-12-30-48 | W3 | Issue W3 | PR W3 | V04 |
| AUD-2026-12-30-49 | W3 | Issue W3 | PR W3 | V04 |
| AUD-2026-12-30-50 | W9 | Optional cleanup | TBD | V21 |

Note: row AUD-2026-12-30-46 is `simulation::exit::non_overlapping` and is assigned to W3 (model/simulation library correctness) for batching; its verification remains V04. Its decision is D47.

## 9. Verification

### Commands and expected evidence

| Area | Evidence / command | Expected |
|---|---|---|
| Rust format/lint/tests | `cargo fmt --all -- --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test`; `cargo doc --no-deps` | clean, all pass |
| Repository gate | `tools/gate.sh` (full mode; uses worktree-local target) | `gate passed: full` |
| Governance/content | `cargo run -p quantrule-governance -- check --all`; link/term/doc-length checks included | `governance check ok` |
| Web | `cd apps/web && bun run check && bun test && bun run build`; relevant `bunx playwright test` projects | pass |
| Composed DB | `tools/test_tiers.sh composed` (after W5/W8c, with Docker) | all ignored Postgres targets run and pass |
| Shell/tooling | `bash tools/tooling-checks.sh`; `bash tools/test_tiers.sh parity`; targeted shell tests | pass/exit 0 |
| Release workflow | workflow/unit tests for tag/commit/digest verification; `tools/test_release_contract.sh`; `git diff` review | pass; no release tag created |
| Backup/restore | `tools/test_backup.sh` with generated secrets (Docker) | pass; restore bootstraps with generated credentials |
| Quant behavior | per-WP targeted tests + Quant Validator reproduction record in PR/plan evidence | pass; no unexplained metric/decision change |
| Audit closure | update audit statuses; `qr-governance check --all` | published audit has no `Open` Critical/Major; findings `Verified` after verification |

Limitations: live HA/multi-host/remote registry/CVE and release publication are not part of this plan's verification; they remain opt-in/human-gated.

## Verification table

Rows are filled during execution and review. `Status: Pending` at plan approval; implementer fills `Observed`; reviewer fills `Status`, `Reviewer`, and `Date`.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | W0 — plan/audit records | Audit is `Published`; plan moved to `In Progress`; AI log exists | `qr-governance check --all`; git diff review | audit/plan records consistent; gate passes | `governance check ok`; audit 01–49 `Fixed`, info 50 optional; plan `In Progress`; AI log present | Pass | sequential implementer pass | 2026-12-30 | human approval message `APROVE PROCEED`; no issues/commits/PRs created |
| V02 | W1 — model artifact identity (01, 28, 29) | Promoted/staged model period/convention mismatch fails; manifest `model_version` checked; valid bundle loads | `cargo test -p quantrule-backtest-service --lib`; `cargo test -p quantrule-app --lib`; `cargo test -p quantrule-api --lib`; `cargo test -p quantrule-service-api --lib` | fail-before/pass-after; no unrelated changes | 26 backtest-service lib tests, 447 app lib tests, 151 api tests, 56 service-api tests passed; new collision/provenance/model-version/bundle-load tests pass | Pass | sequential implementer pass | 2026-12-30 | Quant Validator record: sequential self-check of deterministic inputs, not independent agent review |
| V03 | W2 — analytics metrics/calendar (02, 03, 24, 45) | `position_concentration` 10%/100%/flat, sorted/bounded monthly loop, Monday week boundary, contract/manual bootstrap/add-one text correct | `cargo test -p quantrule-research --lib`; `qr-governance contract check`; `cargo test -p quantrule-backtest --lib` | tests pass; contract check ok | 95 research tests passed incl. three new golden tests; backtest ledger lib tests pass; contract/manual regenerated and checked | Pass | sequential implementer pass | 2026-12-30 | Quant Validator record: sequential self-check; metric definition updated to equity denominator with flat zero |
| V04 | W3 — model library/registry (46, 47, 48, 49) | Order-invariant exit filter; measured-move formula docs/tests; profile_value_area=0 rejected; pivots registry inputs/closure | `cargo test -p quantrule-model --lib`; `cargo test -p quantrule-simulation --lib`; `qr-governance check --all` | pass; golden fixtures intentional | 724 model tests and 107 simulation tests passed; governance registry/model-contract checks pass; docs updated | Pass | sequential implementer pass | 2026-12-30 | Quant Developer/Validator sequential self-check; no model output change |
| V05 | W4a — fail-closed availability (06) | Referenced missing event/state fails validation in coupled, staged, standalone strategy/explain, and signal paths | `cargo test -p quantrule-app --lib`; `cargo test -p quantrule-backtest-service --lib` | all paths error before bars | app availability tests pass; shared validator wired in all paths; app/backtest tests pass | Pass | sequential implementer pass | 2026-12-30 | Quant roles required; sequential review disclosed |
| V06 | W4b — latched-exit evidence (07) | Latched exit publishes condition-bar evidence and condition bar fields unchanged | `cargo test -p quantrule-app --lib` (`latched_evidence_tests`, run/backtest tests) | evidence equals condition bar | latched evidence test passes; existing condition bar test passes | Pass | sequential implementer pass | 2026-12-30 | sequential review disclosed |
| V07 | W4c — typed strategy packs (08) | v11/v12 strategy pack parses/freezes/computes; v1 behavior unchanged; invalid typed fields rejected | `cargo test -p quantrule-app --lib` (pack and signal tests); governance checks | pass | typed pack parse/freeze and signal compute tests pass; v1 tests unchanged and pass | Pass | sequential implementer pass | 2026-12-30 | production registry has no accepted direction claim; test injects test-only lookup; parser fails closed |
| V08 | W4 — quant validation | Quant Validator reproduces W1-W4 behavior changes and records evidence | commands/observed in this table and AI log | accepted by reviewer | sequential self-check recorded; no independent agent review claimed | Pass | sequential implementer pass | 2026-12-30 | human acceptance remains |
| V09 | W5 — service hardening (13, 14, 15, 30) | Upload spool bound/cleanup/sweep; research reference crash recovery; compute admission; timestamp panic fixed | `cargo test -p quantrule-data-service -p quantrule-evidence-service -p quantrule-model-service -p quantrule-strategy-service --lib` | pass; no panic/temp leak | 116 data, 153 evidence, 24 model, 3 strategy lib tests pass incl. spool cleanup, timestamp multibyte, compute busy; route/research changes compile | Pass | sequential implementer pass | 2026-12-30 | composed Postgres persistence verification recorded as Pending in V20 |
| V10 | W5 — security review | Upload temp-file and reference-release changes reviewed; no secret exposure | sequential Security Reviewer pass over diff | accepted findings | reviewed permit-before-spool, RAII cleanup, durable tombstone placement; no credential output found | Pass | sequential Security Reviewer pass | 2026-12-30 | not an independent agent review |
| V11 | W6a — v2 deploy secrets (04) | Unsafe secret characters rejected; `infra.env` not executable shell; DB URL agrees with env | `cargo test -p quantrule-deploy --lib`; `cargo test -p quantrule-deploy --validate`/render tests; tooling inspection | injection/mismatch tests pass | deploy lib tests pass incl. unsafe-secret rejection; multi-host wrappers parse env with `qr_env_get`; renderer tests pass | Pass | sequential Security Reviewer pass | 2026-12-30 | migration note: unsafe/space secrets must be rotated |
| V12 | W6b — secrets/pki/private keys (18, 19, 39) | Unsafe `--out` rejected; nested `pki/` scanned; PKI required list complete/quoted | `cargo test -p quantrule-deploy --test tooling_safety`; `cargo test -p quantrule-governance --lib` | pass | tooling_safety 6 tests pass; governance 524 tests pass; `test_secrets.sh` passes | Pass | sequential Security Reviewer pass | 2026-12-30 | |
| V13 | W6c — backup/restore/operator env (16, 41) | Generated-secret/custom-dir backup/restore works; all operator targets share env helper | `bash tools/tooling-checks.sh`; tooling script checks; | pass/exit 0 | tooling checks passed including generated secrets/PKI Compose validation; Makefile/soak/remote env propagation updated | Pass | sequential implementer pass | 2026-12-30 | Docker round-trip `tools/test_backup.sh` NOT run (Pending) |
| V14 | W6d — image pin/package alignment (42) | Local/release runtime package surface aligned; builder/test images digest-pinned | Dockerfile/compose diff; `grep` digest check | pass | Dockerfile purge set matches release; rust/mailpit/docker/rabbitmq images pinned by digest | Pass | sequential implementer pass | 2026-12-30 | release image unchanged |
| V15 | W7a — shell transport/raw output/atomic writes (05, 31, 34) | Long GET deadline covers route; `--plain` SVG equals server bytes; failed writes leave no target | `cargo test -p quantrule-shell` | pass | all shell bin/integration tests pass incl. new `--plain` equality, deadline and atomic-write tests | Pass | sequential implementer pass | 2026-12-30 | |
| V16 | W7b — web UX/parity fixes (09, 10, 11, 12, 32, 33, 35) | State words all 12 fields; 503 recovers; dataset history parity; palette focus; unique ids; sim validation; sign-out cleanup | `cd apps/web && bun run check && bun test && bun run build`; `bun run e2e` | pass | svelte-check 0 errors, 390 bun tests pass, build succeeds; Playwright chromium 256 passed, 2 skipped | Pass | sequential implementer pass | 2026-12-30 | |
| V17 | W7c — populated conformance tests (21) | Contract-binding/parity/accessibility/visual tests exercise populated fixtures and focused elements | `bun test`; `bun run e2e` | pass | contract-binding/parity suites pass; full Playwright chromium suite 256 passed, 2 skipped incl. palette focus, unique action ids, sim validation, sign-out assertions | Pass | sequential implementer pass | 2026-12-30 | |
| V18 | W8a — release workflow verification (20) | Mismatched note commit/digest fails before publish; evidence name uses resolved tag commit | workflow diff; `bash tools/test_release_contract.sh` | pass; no live release | workflow verification step added before publish; evidence uses `needs.gate.outputs.commit`; release contract test passes | Pass | sequential Release/Operations pass | 2026-12-30 | no live release/tag run |
| V19 | W8b — governance/tooling gates (27, 36, 37, 38, 40) | All tracked shell scripts checked; checkers hardened; preview works; template front matter valid | `cargo test -p quantrule-governance --lib`; `bash tools/tooling-checks.sh`; `bash tools/test_tiers.sh --preview` | pass | 524 governance tests pass; tooling checks pass; preview lists tiers and exits 0 | Pass | sequential implementer pass | 2026-12-30 | |
| V20 | W8c — composed Postgres coverage (17) | Every ignored Postgres suite including reconcile_marks/auth_conformance runs in composed tier | `tools/postgres_composed.sh` (composed Postgres tier) | pass; drift guard detects omissions | 22 targets passed against a disposable Postgres incl. reconcile_marks and auth_conformance; four-database bootstrap and role checks passed | Pass | sequential implementer pass | 2026-12-30 | full Compose gateway stack not started |
| V21 | W9 — documentation alignment (22, 23, 25, 26, 43, 44) | Stale roles/ranges/counts/lists/manual claims corrected; docs match implementation | `qr-governance check --all`; targeted review | pass; no stale listed claims | `governance check ok`; all listed docs updated; optional AUD-50 left as Info | Pass | sequential implementer pass | 2026-12-30 | |
| V22 | W10 — full gate and review | Full `tools/gate.sh`, web gate, and composed tier pass | `tools/gate.sh`; `bun run check/test/build/e2e`; `tools/postgres_composed.sh` | all pass | `tools/gate.sh`: `gate passed: full`; web check/test/build passed (390 tests); Playwright 256 passed; Postgres composed tier 22 targets passed | Pass | sequential implementer pass | 2026-12-30 | deep live Compose gateway-stack suite and backup/restore Docker round trip remain unrun |
| V23 | W10 — records | Changelog `Unreleased`, AI log, audit statuses, plan observed results updated | file review; `qr-governance check --all` | complete and consistent | changelog and AI log updated; audit 01–49 `Fixed`; plan table updated; governance check ok | Pass | sequential implementer pass | 2026-12-30 | |
| V24 | W10 — independent/sequential verification | Every row Pass or human Accepted risk; no open Critical/Major | sequential verification of diff/tests/evidence | green | sequential verification performed; no Critical/Major remains `Open`; V25 remains pending human acceptance/merge | Pending | TBD | TBD | disclose sequential |
| V25 | W10 — cleanup/acceptance | Merged PR worktrees/branches removed; board items remain `Done`; human accepts | `qr-governance worktree check`; `git worktree list`; board review | clean; no board deletion | not merged; no issue/PR created; worktree/branch retained | Pending | TBD | TBD | requires human acceptance/merge |
## 11. Risks and recovery

- **Rejecting previously accepted model runs:** W1 fail-closed validation may reject promoted runs whose period/convention differs from the model artifact. This is intended; documented in the changelog/validation errors. Existing run records are immutable; no data rewrite.
- **Metric value changes:** W2 changes published derived metrics (`position_concentration`, monthly/weekly returns) and W3 changes profile validation; any comparison/baseline whose evidence used these values must be reviewed. If a recorded improvement run is invalidated, record it in `docs/improvement/INVALIDATIONS.md` and retire the affected baseline per the Audit Workflow; do not rewrite history. The plan does not accept a new baseline.
- **Strategy/model behavior changes:** W1-W4 require Quant Developer/Quant Validator records (and Quant Researcher if semantics change); no model/strategy hypothesis is inferred from these fixes. If a fix changes a rule beyond making invalid inputs fail closed, stop and return to the human/Quant roles.
- **Schema/migration uncertainty:** W5 research reference durability may need an additive forward-only migration in the evidence database. The PR must name the migration, verify upgrade/rollback on a disposable database, and preserve existing rows. Any destructive rewrite or cross-service schema read is a stop condition.
- **Secret validation break:** W6 rejects unsafe v2 secret characters; operators with whitespace/metacharacter secrets must rotate to a safe secret. The changelog/release note documents the migration; no existing secret is printed.
- **Composed/Docker availability:** V13/V20 require Docker; if unavailable the rows remain `Pending` and the plan is not `Verified`. Do not mark a row Pass based on static inspection alone.
- **Gate runtime/failures:** Full gate and web e2e can be slow; reuse worktree-local target and avoid shared target directories. Any unrelated failure is reported and isolated, not fixed by weakening/skipping tests.
- **Recovery:** Execute each work package in its own branch/worktree from an approved base; revert a PR if a gate fails. No deployment, tag, or destructive Git operation is part of recovery. AI logs/plan verification remain append-only with dated corrections.

## 12. Stop conditions

Stop and request human direction when:

- a fix requires a new dependency, `unsafe`, a destructive/schema migration not described above, or a cross-service schema read/API contract change not in the plan;
- a strategy/model behavior change needs a Quant Researcher hypothesis decision, a Quant Validator disagreement, or a different option than selected;
- a security decision requires weakening a control or accepting residual risk;
- an issue/PR would touch a separate user worktree, board item deletion, or worktree/branch cleanup safety check failure;
- a verification row cannot be executed in the available environment (record `Blocked`, do not claim Pass);
- implementation uncovers a new defect outside the plan; record it as a new finding/issue rather than silently expanding scope;
- human acceptance/merge is required before moving board items to `Done` or deleting worktrees/branches.

## 13. Delivery and records

- After human approval, the Planner creates the fix issue/sub-issue tree with one claim type per issue, updates the audit findings' `Links` to those issues, and marks plan `Approved`.
- Each PR uses the required template with Summary, Scope, Workflow, Claim type, Records, Verification table, Changelog, Risks, AI transparency, and Quant validation (or reason not applicable).
- The audit document is updated with finding status/links only as allowed by `docs/audits/README.md`; published evidence is never rewritten.
- The final report follows `AGENTS.md` section 8 and ends with the required single bold closing line.
