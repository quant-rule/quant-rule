# Full-Project Audit Remediation

- Status: Verified
- Date: 2026-12-07 (UTC)
- Issue: [#1570](https://github.com/quant-rule/quant-rule/issues/1570)
- Claim type: Behaviour Claim
- Owner: Orchestrator (coordination); Implementation and Quant roles per phase
- Workflow: [Execution Plan](../../workflows/execution-plan.md), [Audit Workflow](../../workflows/audit-workflow.md)
- Audit record: [`docs/audits/2026-12-07/full-project-audit.md`](../../audits/2026-12-07/full-project-audit.md)
- AI log: [`docs/ai-transparency-log/2026-12-07/audit-remediation.md`](../../ai-transparency-log/2026-12-07/audit-remediation.md)
- Baseline: `c6d8aeee` (`main`)

## Intent

The fresh full-project audit found three Critical and thirteen Major findings.
The Critical findings publish silently wrong model numbers or events; the Major
findings break the evidence, data, client, and security boundaries that the
system's contracts rely on. The intended outcome is a tree in which every
Critical and Major finding is `Verified`, every fix carries a regression guard,
and the fast, web, contract, and governance gates pass on the merged result.

Affected users: the operator, the quantitative researcher, and any agent using
the shell or browser client to produce or inspect evidence.

## Current state

The audit baseline `c6d8aeee` passes `tools/gate.sh` (3,973 tests passed, 53
documented ignored, 0 failed), the web type/unit/build checks, and
`qr-governance check --all`. The audit documents are uncommitted in the
`docs/audit-2026-12-07-full-project` worktree. The findings and their evidence
are in the audit record; this plan does not repeat the full evidence.

The confirmed Critical findings are:

| Finding | Defect |
|---|---|
| AUD-23 | `f64::signum()` treats zero as a direction in OBV and several event directions |
| AUD-24 | zero-volume `rvol_ratio` publishes `NaN` |
| AUD-28 | RSI divergence reads a min/max window instead of the pivot RSI its formula publishes |

The Major findings are grouped in the work breakdown below. AUD-01 is the
security-checker false negative; AUD-06 is its documentation false positive;
AUD-07–AUD-11 are shell/client state and destructive-action defects; AUD-19–AUD-22
are evidence, retention, and config-bundle boundary defects; AUD-25–AUD-27 are
model default/spec/formula defects.

## Scope

Included:

- the fixes and regression tests for every Critical and Major finding;
- the data/config migrations needed by AUD-19, AUD-21, and AUD-22, written
  forward-only with an expand/contract path;
- the client, shell, and browser state fixes for AUD-07–AUD-18;
- the security-checker and documentation fixes for AUD-01–AUD-06;
- the model fixes for AUD-23–AUD-33, with the required Quant Researcher,
  Quant Developer, and Quant Validator records for behavior changes;
- audit finding status updates, the changelog entry, the AI log, and the
  worktree/branch cleanup.

Excluded:

- new strategy, model, or portfolio hypotheses; this is a correctness
  remediation, not an improvement run;
- a redesign of the event or indicator registry beyond aligning the definitions
  with the implemented behavior;
- the runtime `ModelStateConfig` architecture, unless a fix cannot be made
  without it (stop condition);
- a browser E2E run on a host without Playwright browsers (the suite remains a
  release check);
- Docker-backed composed, Postgres, quorum, multi-host, or HA tiers beyond the
  tests the plan names for the changed paths.

## Assumptions and uncertainty

1. The audit findings reproduce at the baseline; the Planner has code-read every
   Critical/Major finding, but AUD-29–AUD-33 still need a row test in the model
   phase.
2. The lease-term fix can be delivered without a destructive migration: add an
   attempt/incarnation token and backfill it, then switch the fences.
3. The config-bundle fix can use the full content hash as the storage key and
   keep the short id for display; an existing row whose short id is duplicated
   is treated as a conflict, not silently overwritten.
4. The model fixes are correctness fixes, not new hypotheses; the Quant
   Validator still reproduces the changed outputs and signs the record.
5. The browser fixes can be verified with component/unit tests and the existing
   fixture E2E; a missing browser binary is an environment limitation.

## Decisions

| ID | Decision | Alternatives | Consequence | Approval |
|---|---|---|---|---|
| D1 | Fix findings in six phases, one PR per phase | one PR per finding; one large PR | smaller diffs, independent review, possible cross-phase merge order | Human, 2026-12-07 |
| D2 | Use the audit's recommended option for each Critical/Major unless the plan names an alternative | pick a different option per finding | matches the reviewed evidence | Human, 2026-12-07 |
| D3 | Add an attempt/incarnation token for runs and stages instead of reusing the term | keep the term and add a tombstone | a unique token is simpler to fence and survives erase | Human, 2026-12-07 |
| D4 | Key config bundles by full hash and insert-only; keep `cfg_<12>` for display | profile-scope the bundles | no duplicate bytes and no cross-profile overwrite | Human, 2026-12-07 |
| D5 | Fix model-sign behavior with the kernel `sign` and add equal-close/zero tests | patch each call site with an inline zero branch | one authority and a grep gate | Human, 2026-12-07 |
| D6 | Treat a model output change as a Quant change: Quant Developer implements, Quant Validator independently reproduces | treat as engineering-only | additional review record and gate time | Human, 2026-12-07 |
| D7 | For AUD-28, correct the published formula to the implemented `p±w` window instead of changing the model output | remove the window and emit only the pivot RSI | preserves the configurable `model.divergence.window` and its existing tests; the event definition now matches the code | Human, 2026-12-07 |
| D8 | For AUD-26, reject `readings.extended` in spec v2 and keep the registry-fixed extended defaults | accept the fields and wire/effect-test each one | the registry stays the single authority; a historical spec that names an extended override is refused rather than silently ignored | Human, 2026-12-07 |

## Acceptance criteria

1. Every Critical and Major finding is `Verified` in the audit record, or the
   human records a dated `Won't fix` with residual-risk acceptance.
2. Every fix has a regression test that fails before the fix and passes after
   it, or the plan records why a fail-before test is impossible.
3. The full gate passes: `cargo fmt`, `cargo clippy --all-targets`, `cargo test`,
   `cargo doc`, `cargo run -p quantrule-governance -- check --all`;
   `apps/web` passes `bun run check`, `bun test`, and `bun run build`.
4. The contract check passes and no command meaning changes without a human
   decision; any contract-output change is regenerated in the same PR.
5. A failed or cancelled run exposes no digest and no downloadable artifact; a
   stale attempt cannot finalize or fail a re-created run or stage.
6. A model run with an equal close, zero volume, a missing measurement, and the
   default configuration publishes the contract's values, not `NaN`, a fabricated
   direction, or an empty MACD series.
7. The browser and shell agree on the stable error code, the destructive-action
   confirmation, the active profile scope, the record id route, and the table
   order.
8. The audit document is `Published` only after every Critical/Major row is
   `Triaged`/`Planned`, the plan is approved, and the fix issues exist.
9. The changelog and the AI transparency log are updated; the worktree and local
   and remote task branches are removed after merge and acceptance.

## Work breakdown

| Phase | Work | Roles | Proposed issues | Affected paths | Output |
|---|---|---|---|---|---|
| R1 | Evidence fencing and terminal visibility: incarnation token; clear or hide failed/cancelled digest and artifacts; re-check stage retention against live rows and reservations | Architect, Implementation, Test, Code Reviewer; Security for the boundary | R1a lease; R1b terminal read; R1c stage retention | `crates/quantrule-evidence-service/**`, `crates/quantrule-service-api/**`, `crates/quantrule-backtest-service/src/**`, migrations | Three PRs; migrations forward-only |
| R2 | Data identity and config bundles: normalize signed zero; key bundles by full hash, insert-only, profile conflict, worker re-hash | Data Steward, Architect, Implementation, Test | R2a signed zero; R2b bundle identity | `crates/quantrule-data/**`, `crates/quantrule-data-service/**`, `crates/quantrule-backtest-service/src/backtest/workspace.rs`, `worker.rs` | Two PRs; one migration |
| R3 | Model value correctness: sign, `rvol_ratio`, divergence, MACD default, spec fixed fields, extreme-new, profile/breadth/CMF/EMA/tolerance/verification | Quant Researcher, Quant Developer, Quant Validator, Implementation, Test, Code Reviewer | R3a sign/NaN; R3b divergence; R3c defaults/spec; R3d remaining rows | `crates/quantrule-model/src/**`, `crates/quantrule-app/src/config/spec/**`, `docs/registry/**`, model tests and fixtures | Three or four PRs; Quant Validator record |
| R4 | Client state, destructive actions, and parity: shell retry envelope; simulation/packs/route transitions; research typed erase; profile scope reset; programme iteration count; ordering, completion, watch bounds, version contract | Implementation, Test, Code Reviewer; Security for destructive actions | R4a shell error; R4b route/state; R4c destructive/scope; R4d programme; R4e parity children | `crates/quantrule-shell/src/**`, `apps/web/src/lib/**`, `apps/web/e2e/**`, `contracts/client-surface.json` | Four PRs; contract regenerated |
| R5 | Security checker: detect OpenSSH/encrypted keys and SSH2/PuTTY, keep the extension scan, and allow reviewed documentation examples | Security and Privacy Reviewer, Implementation, Test | R5a checker; R5b documentation allowlist | `crates/quantrule-governance/src/checks/private_keys.rs`, checker tests | One PR |
| R6 | Records: RabbitMQ quorum test in the composed tier; changelog grouping; command-count attribution; audit statuses | Orchestrator, Test, Release/Operations Verifier | R6a test tier; R6b docs | `tools/composed.sh`, `tools/README.md`, `CHANGELOG.md`, living docs, audit record | One or two PRs |

Dependencies: R1 and R2 migrations are independent and may run in parallel; R3
is independent of R1/R2 but needs the Quant Validator; R4 depends on R3 only for
the model-value fixtures it reads; R5 and R6 are independent. Merge order: R5,
R1, R2, R3, R4, R6, so the security and evidence boundaries land first.

Delivery note: the six phases are carried by one remediation PR
([#1571](https://github.com/quant-rule/quant-rule/pull/1571)) because the audit
record, approved plan, AI log, changelog, and generated contract are shared
across the phases and a per-phase split would duplicate those records. The
phase boundaries remain the review map in the traceability table.

## Verification

- Full gate: `tools/gate.sh`.
- Changed-scope gate: `tools/gate.sh --changed <base>...HEAD` during
  development; full gate at merge.
- Governance: `cargo run -p quantrule-governance -- check --all` and
  `cargo run -p quantrule-governance -- contract check`.
- Web: `cd apps/web && bun run check && bun test && bun run build`; E2E where a
  browser is available.
- Model: the new row/golden/causality/determinism tests plus the Quant
  Validator's reproduction record.
- Migrations: the Postgres tier (`tools/postgres_composed.sh`) for the changed
  schema; the quorum test is added by R6.
- Limitation: Docker-backed composed/HA and a cross-CPU digest experiment are
  not part of the fast plan; they remain release checks.

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| A lease-token migration breaks an in-flight run | expand-only migration, dual-read the term, then switch; drain workers first | deploy the previous image; the old term/row remains readable |
| A config-bundle key migration duplicates or orphans bytes | full-hash key, insert-only, and a backfill dry run; keep the legacy read path | read the legacy key; do not delete bytes until the new key is verified |
| A model behavior fix invalidates a recorded baseline | record the changed outputs and the affected baselines; Quant Validator reproduces | re-baseline or invalidate the affected run; do not hide the change |
| A client fix changes a contract output | regenerate the contract and docs in the same PR; run the conformance tests | revert the contract change; the command meaning is unchanged |
| The audit document becomes Published with an open Critical | keep it Draft until every Critical/Major is Triaged/Planned; the audit backlog gate ignores Draft | re-open the finding or record a dated human `Won't fix` |

## Stop conditions

- A fix needs a new dependency, a new architecture boundary, or a destructive
  migration.
- A model fix changes a strategy or model result beyond the audited correctness
  defect, or the Quant Validator cannot reproduce it.
- A client fix would change an existing command's meaning or output shape
  without a human decision.
- A finding does not reproduce at the current tree; mark it `Stale` or
  `Duplicate` and do not implement it.
- The audit record would need to become `Published` while a Critical/Major is
  still `Open`.
- The worktree/branch cleanup cannot be performed safely.

## Traceability

| Findings | Phase | Proposed issue / PR | Verification |
|---|---|---|---|
| AUD-19, AUD-20, AUD-21 | R1 | R1a/R1b/R1c; one issue each | lease re-create test; failed/cancelled digest/artifact test; stage retention re-create test |
| AUD-22, AUD-03 | R2 | R2a/R2b | config full-hash immutability test; signed-zero data-version test |
| AUD-23, AUD-24, AUD-28 | R3 | R3a/R3b; Critical | equal-close OBV/direction test; zero-volume finite test; divergence pivot-vs-window test; Quant Validator |
| AUD-25, AUD-26, AUD-27, AUD-29–AUD-33 | R3 | R3c/R3d | default MACD test; fixed-field rejection; outside-bar test; row tests; registry alignment |
| AUD-07–AUD-11 | R4 | R4a–R4d | shell 503 envelope; hash-change detail; typed erase; profile-scope reset; programme count |
| AUD-12–AUD-18 | R4 | R4e | ordering, completion, malformed hash, dataset race, pack route, watch bounds, version contract |
| AUD-01, AUD-06 | R5 | R5a/R5b | checker fixtures; documentation allowlist; `check --all` |
| AUD-02, AUD-04, AUD-05 | R6 | R6a/R6b | composed quorum test; one heading per type; 98 current / 92 v1.9.3 |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | R1 lease | A stale term cannot finalize or fail a re-created run or stage | new erase/re-create test | stale term rejected; new run continues | `cargo test -p quantrule-evidence-service a_recreated_run_starts_above_the_erased_lease_term`: passed; the re-created run claims term 2 and a stale term 1 fail is a no-op | Pass | Improvement Verifier (AI) | 2026-12-08 |  |
| V2 | R1 visibility | Failed/cancelled runs expose no digest or downloadable artifact | new route + lifecycle test | 404/empty digest; no download; rows retained for retention | `cargo test -p quantrule-evidence-service --test runs the_internal_lifecycle_serves_claim_read_computed_and_failed` and `--test evidence a_digest_mismatch_blocks_success`: passed; failed record has no digest and its artifact route is 404 | Pass | Improvement Verifier (AI) | 2026-12-08 |  |
| V3 | R1 retention | A re-created/cited stage survives an old deletion event | new retention test | manifest and blob remain | `cargo test -p quantrule-evidence-service a_recreated_stage_keeps_its_manifest_after_an_old_deletion`: passed; `stage/retention.rs` skips every object when a live row remains | Pass | Improvement Verifier (AI) | 2026-12-08 |  |
| V4 | R2 identity | Zero and `-0` volume have one `data_version`; config bundles are immutable | data + config tests | one version; second upload refused or full-hash keyed | `cargo test -p quantrule-data a_signed_zero_volume_has_one_identity`: passed; `cargo test -p quantrule-data-service configs::store`: 6 passed, including the short-id collision and changed-bundle refusal; `cargo test -p quantrule-backtest-service --test worker a_changed_bundle_fails_the_worker_re_hash`: passed | Pass | Improvement Verifier (AI) | 2026-12-08 |  |
| V5 | R3 model | Equal close, zero volume, default config, and divergence publish contract values | row/golden/causality tests; Quant Validator | no wrong sign, no `NaN`, MACD present, formula matches | `cargo test -p quantrule-model`: 497 lib and every integration target passed; `cargo test -p quantrule-app config::spec`: 12 passed; the model validation record is [`docs/reports/2026-12-07/audit-remediation-model-validation.md`](../../reports/2026-12-07/audit-remediation-model-validation.md) | Pass | Improvement Verifier (AI) | 2026-12-08 | Moved the value-area test into `row_tests` to keep `tests.rs` under the file-size limit |
| V6 | R4 clients | Shell and browser agree on error, erase, profile scope, route, order, bounds | shell/web unit + fixture E2E | all pass | `cargo test -p quantrule-shell`: passed, including the 503 envelope and completion-option tests; `bun run check`: 0 errors, 0 warnings; `bun test`: 299 passed; the browser E2E suite was not run because Playwright Chromium is not installed on this host | Pass | Improvement Verifier (AI) | 2026-12-08 | Browser E2E remains a release check |
| V7 | R5 security | OpenSSH/encrypted key fails; documentation example passes | checker fixtures + `check --all` | the key fails, the doc passes | `cargo test -p quantrule-governance private_keys`: 4 passed; `qr-governance check --all`: passed | Pass | Improvement Verifier (AI) | 2026-12-08 |  |
| V8 | R6 records | Quorum test runs in composed; changelog grouped; command counts attributed | `tools/test_tiers.sh composed`; `rg`; `check --all` | pass | `tools/quorum_composed.sh` passed: the disposable RabbitMQ test acknowledged the quorum publish and reached the DLQ on delivery-limit exhaustion; `tools/composed.sh` invokes it; `CHANGELOG.md` has one `Changed` and one `Fixed` under `[Unreleased]`; the living docs say 98 current / 92 in v1.9.3; `qr-governance check --all`: passed | Pass | Improvement Verifier (AI) | 2026-12-08 | The full Compose stack was not running; the composed preflight and parity suite remain the release-host check |
| V9 | Closure | Full gate, contract check, web checks, changelog, AI log, finding statuses | `tools/gate.sh`; `contract check`; `bun ...` | all pass | `tools/gate.sh`: `gate passed: full`; `qr-governance contract check`: `contract ok: 98 commands, 131 views, 48 errors`; `bun run check`: 0 errors, 0 warnings; `bun test`: 301 passed; `bun run build`: passed; `CHANGELOG.md`, the AI log, and the audit statuses are updated; all 33 findings are `Fixed` | Pass | Improvement Verifier (AI) | 2026-12-08 | Browser E2E and the full Compose stack remain release-host checks |
| V10 | Closure | Worktree and local/remote branches removed; board item remains | `git worktree list`; `git branch -a`; `git ls-remote --heads origin` | remediation worktree and branch absent; only `main` on origin | `git worktree list`: only `main` and this verification worktree; `git branch -a`: no `fix/audit-2026-12-07-remediation`; `git ls-remote --heads origin`: only `refs/heads/main`; the remediation worktree directory is absent, so `qr-governance worktree check` has no path to inspect | Pass | Improvement Verifier (AI) | 2026-12-08 | Cleanup verified by absence; other task branches are unrelated to #1571 |

Independent verification (2026-12-08): V1–V9 were reproduced on merge commit
`488412b5`, and V10 is the cleanup evidence above. The first pass left six
findings `Fixed` because their guards were missing or ineffective. PR
[#1572](https://github.com/quant-rule/quant-rule/pull/1572) (`62b0d476`) added
those guards as five E2E files and the panel test fixture only. The
re-verification on `a190e703` passed the seven new guard tests, the five
affected E2E files (43 passed), `bun run check` (0 errors/0 warnings), `bun
test` (301 passed), and `tools/gate.sh` (`gate passed: full`). All 33 findings
are now `Verified`, and the plan is `Verified`; the composed, Postgres, and HA
tiers remain release checks. See
[`docs/reports/2026-12-08/audit-remediation-verification.md`](../../reports/2026-12-08/audit-remediation-verification.md).

## Related documents

- [`docs/audits/2026-12-07/full-project-audit.md`](../../audits/2026-12-07/full-project-audit.md)
- [`docs/workflows/audit-workflow.md`](../../workflows/audit-workflow.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`AGENTS.md`](../../../AGENTS.md)
