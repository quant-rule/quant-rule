# Whole-Project Independent Audit Remediation

- Date: 2026-12-30 (UTC)
- Status: In Review
- Workflow: [Execution Plan](../../workflows/execution-plan.md), fed by the Audit Workflow and Model Change
- Audit: [`docs/audits/2026-12-30/whole-project-independent-audit.md`](../../audits/2026-12-30/whole-project-independent-audit.md)
- AI log: [`docs/ai-transparency-log/2026-12-30/whole-project-independent-audit-remediation.md`](../../ai-transparency-log/2026-12-30/whole-project-independent-audit-remediation.md)
- Quant validation: [`docs/reports/2026-12-30/whole-project-independent-audit-model-validation.md`](../../reports/2026-12-30/whole-project-independent-audit-model-validation.md)
- Freeze approval: [`docs/governance/2026-12-30/whole-project-independent-audit-model-freeze-approval.md`](../../governance/2026-12-30/whole-project-independent-audit-model-freeze-approval.md)
- Baseline: `main` at `e1040655`; worktree `quant-rule--audit-whole-project-2026-12-30-independent`
- Pull request: [#1863](https://github.com/quant-rule/quant-rule/pull/1863)
- Approval: Human, 2026-12-30, instruction `APROVE PROCEED` after reviewing the audit; then instruction `do it now everytyhing even uf exception` authorizing the Phase 3 model-event fixes and their future-dated model-edition/registry exception.
- Claim type: Behaviour Claim

## Intent

Remediate all six findings in the independent audit without weakening tests or claiming unverified
model behavior: align the three living contracts, harden operator secret writes, correct the two
model-event boundary defects, and freeze the corrected model behavior as a new edition with the
required registry revision, exception record, tests, and validation evidence.

## Current state

- The workspace gate passed on the baseline (`tools/gate.sh`: 5,296 Rust tests passed, 70 ignored,
  0 failed; governance, web, and tooling checks green).
- AUD-2026-12-30-80 and AUD-2026-12-30-81 are model-event behavior defects in
  `crates/quantrule-model/src/events/extended/`. Fixing them changes published event records for
  exact-equality/zero inputs; they are now frozen as `model:price-core@2027-01-03` / registry
  `2027-01-02.1` under the human-approved future-date exception.
- AUD-2026-12-30-82, -83, and -84 are living-document contract drift with no model-code change.
- AUD-2026-12-30-85 is an operator-tooling symlink/atomic-write defect in `tools/token.sh` and the
  same file-write pattern in `tools/secrets.sh`.
- All six fixes are implemented in the worktree; the full gate passes with 5,298 Rust tests passed,
  0 failed, and 70 ignored. Changes are uncommitted pending the separate Git approval gate.

## Scope

Included:
1. Update `docs/model/2026-12-17/model-constructs.md` to distinguish the current range-aware
   `volume_profile` allocation from the historical typical-price allocation, within the dated
   `2027-01-03` model contract.
2. Update the domain artifact column inventory in `docs/model/2026-12-17/multi-model-contracts.md`
   for the `volume` and `structure` lines, including `balance_price` bindings for `volume`.
3. Align the profile-header exception table in `docs/architecture/http-api-extensions.md` with the
   public auth routes documented in `http-api.md` and implemented by the gateway.
4. Harden `tools/token.sh --out` and `tools/secrets.sh` file writes against symlink following and
   non-atomic replacement; add regression coverage to `tools/test_secrets.sh`.
5. Implement AUD-2026-12-30-80/-81: strict `level.vwap_cross` crossing, neutral direction `0` on
   exact-zero transitions of `signal.vwap_slope`, `signal.obv_slope`, and `signal.profile_skew`;
   freeze `model:price-core@2027-01-03` / registry `2027-01-02.1` with updated implementation
   revisions, registry/verification artifacts, golden lock, model-service oracle, current-edition
   references, tests, and Quant validation record.

Excluded:
- No claim acceptance, strategy eligibility, baseline acceptance, or edge claim is created.
- No database schema, migration, dependency, or runtime algorithm beyond the two named model
  predicates is changed.
- No archive of the repository, commit, push, pull request, merge, release, or board mutation is
  performed without the separate Git approval gate.

## Assumptions and uncertainty

- The human instruction `do it now everytyhing even uf exception` authorizes the audit-recommended
  model fix and the future-dated exception; `2027-01-03` and `2027-01-02.1` are the next free
  identity date/revision because every earlier date from 2026-12-29 through 2027-01-02 is occupied.
- The model corrections are localized to strict crossing and zero-direction semantics; the
  regenerated event fixtures proved byte-identical on the existing 260-bar fixture, while the
  model-service oracle changes only because the object embeds the new model/registry identity.
- No composed, multi-host, HA, live-browser, Mailpit, or cross-CPU host verification is available
  in this worktree; the 70 ignored database tests remain unrun.

## Decisions

| ID | Decision | Options considered | Approval state |
|---|---|---|---|
| D1 | Use the audit-recommended options A for AUD-2026-12-30-82/-84 and B for -83 (update table now; prefer generated drift check as follow-up). | A update docs; B generate/check table; C delete/replace. | Approved by human instruction |
| D2 | Use the audit-recommended option A for AUD-2026-12-30-85: atomic temp+sibling rename with symlink/regular-file checks in both helpers. | A atomic checked write; B refuse existing path; C symlink check only. | Approved by human instruction |
| D3 | Freeze the model-event boundary corrections as a separate edition under same premise rather than changing the frozen `model:price-core@2027-01-02` identity. | A edit under current edition (rejected: breaks frozen identity/contract); B new edition with exception (chosen); C leave open. | Approved by human instruction on 2026-12-30; recorded in `docs/governance/2026-12-30/whole-project-independent-audit-model-freeze-approval.md` |
| D4 | Select the next free identity date `2027-01-03` and registry revision `2027-01-02.1`. | Earlier dates 2026-12-29..2027-01-02 are occupied by immutable editions and registry revisions; same-day reuse is forbidden. | Approved with D3; exception record updated `approved_on` 2026-12-30 |

## Acceptance criteria

- The living model/HTTP documents no longer contradict the current implementation or registry; the
  link and governance checks pass.
- `tools/token.sh --out` refuses a symlink target with non-zero status and leaves the target
  unchanged; a normal write creates a mode-600 regular file with no leftover temporary; the same
  symlink refusal covers per-file secret writes in `tools/secrets.sh`.
- `tools/test_secrets.sh`, `tools/tooling-checks.sh`, and `tools/gate.sh` pass.
- `level.vwap_cross` emits nothing on `close == VWAP` and emits the crossed-into direction on strict
  crossings; `signal.vwap_slope`, `signal.obv_slope`, and `signal.profile_skew` publish direction
  `0` on a transition to exact zero; focused regression tests and full gate pass.
- `model:price-core@2027-01-03` / registry `2027-01-02.1` is recorded in dated contracts, registry,
  golden lock, exception record, current references, and tests; the Quant Validator record exists;
  all claims remain unchanged and no baseline or edge is accepted.

## Work breakdown

| Phase | Steps | Owner | Paths |
|---|---|---|---|
| P1 Documentation alignment | Update model construct allocation wording, multi-model column rows, and HTTP profile-header exceptions; verify links. | Engineering (docs) | `docs/model/2026-12-17/model-constructs.md`; `docs/model/2026-12-17/multi-model-contracts.md`; `docs/architecture/http-api-extensions.md` |
| P2 Tooling hardening | Replace direct redirects with checked atomic writes in token/secrets helpers; add symlink regression tests; run tooling checks. | Engineering / Security reviewer | `tools/token.sh`; `tools/secrets.sh`; `tools/test_secrets.sh` |
| P3 Model-event corrections and freeze | Correct strict VWAP cross and zero-neutral direction handling; add equality and zero-transition regressions; freeze `model:price-core@2027-01-03` / registry `2027-01-02.1`; update dated contracts, registry revisions, generated artifacts, golden lock, oracle, current references, and Quant record. | Quant Researcher + Quant Developer + Quant Validator + Engineering | `crates/quantrule-model/src/events/extended/vwap.rs`, `flow.rs`, `profile.rs`, `tests/audit.rs`; `docs/model/2027-01-03/**`; `docs/registry/**`; `docs/reports/2026-12-30/**` |
| Closure | Fill verification evidence; leave audit findings honest (`In progress` until human review/merge); keep changes uncommitted pending separate Git approval. | Orchestrator | This plan, audit record, AI logs, reporting |

## Verification

Commands and expected evidence:

- `cargo test -p quantrule-model --lib 'events::extended::tests::audit'` → new equality and
  zero-direction regressions pass.
- `cargo test -p quantrule-model --test event_validation -- --ignored regenerate_event_fixtures` →
  deliberate fixture regeneration yields no diff (fixtures unchanged).
- `cargo test -p quantrule-model-service --test model --test bundle` → oracle updated and both
  suites pass.
- `cargo test -p quantrule-simulation-service --test simulation_identity --test concurrency --test retention_sweep`
  → current model/registry identity accepted; fast tests pass (Postgres tests ignored).
- `cargo run --quiet -p quantrule-governance -- check --all` → `governance check ok`.
- `bash tools/test_secrets.sh` and `bash tools/tooling-checks.sh` → `secrets self-test ok` and
  `tooling checks ok`.
- `tools/gate.sh` → `gate passed: full` with 5,298 Rust tests passed, 0 failed, 70 ignored.
- Quant validation record at
  [`docs/reports/2026-12-30/whole-project-independent-audit-model-validation.md`](../../reports/2026-12-30/whole-project-independent-audit-model-validation.md).

Limitations: the full gate does not run composed/HA/live-browser/Mailpit tiers; the 70 ignored
database-backed tests require a disposable Postgres URL. The Quant Validator pass is a sequential
same-session/same-model-family pass, not independent.

## Traceability

| Finding | Work item | Plan phase | Verification | Status |
|---|---|---|---|---|
| AUD-2026-12-30-82 | No GitHub issue assigned in this pass | P1 | Document diff + `check --all` | In review |
| AUD-2026-12-30-83 | No GitHub issue assigned in this pass | P1 | Document diff + `check --all` | In review |
| AUD-2026-12-30-84 | No GitHub issue assigned in this pass | P1 | Document diff + `check --all` | In review |
| AUD-2026-12-30-85 | No GitHub issue assigned in this pass | P2 | `tools/test_secrets.sh`; `tools/tooling-checks.sh`; `tools/gate.sh` | In review |
| AUD-2026-12-30-80 | No GitHub issue assigned in this pass | P3 | Equality regression + registry/identity checks + Quant record | In review |
| AUD-2026-12-30-81 | No GitHub issue assigned in this pass | P3 | Zero-transition regressions + registry/identity checks + Quant record | In review |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | P1 model-constructs allocation wording | Current range-aware allocation is stated; historical typical-price allocation is clearly historical and linked | Document review against `docs/model/2027-01-03/volume-profile-fibonacci.md`; `check --all` | No contradiction; link check passes | `docs/model/2026-12-17/model-constructs.md` now links the current `2027-01-03` contract and distinguishes historical typical-price allocation; `check --all` reports `governance check ok` | Pass | Sequential same-agent check (not independent) | 2026-12-30 | |
| V2 | P1 multi-model column inventory | `volume` and `structure` rows list all current artifact columns and volume bindings include `balance_price` | Compare rows to `portfolio.rs` `VOLUME_COLUMNS`/`STRUCTURE_COLUMNS` and registry outputs; `check --all` | Rows match implementation and registry | Rows updated and cross-checked against `portfolio.rs:445-498,593-629`; `check --all` ok | Pass | Sequential same-agent check (not independent) | 2026-12-30 | |
| V3 | P1 HTTP profile-header exception list | Public auth routes are listed as anonymous exceptions consistently with `http-api.md` and gateway `OPEN_PATHS` | Document review; `check --all` | Same exception set in all three places | Line updated to include `/auth/status`, `/auth/request`, `/auth/verify`; `check --all` ok | Pass | Sequential same-agent check (not independent) | 2026-12-30 | |
| V4 | P2 token/secrets symlink refusal and atomic write | Symlink target is refused with target unchanged; normal write is mode 600 with no temp leftover; secrets per-file symlink refused | `bash tools/test_secrets.sh`; `bash tools/tooling-checks.sh`; manual `/tmp/opencode` reproduction | Self-tests pass, reproduction exits non-zero and target unchanged | `secrets self-test ok`; `tooling checks ok`; manual reproduction refused and target remained `keep` | Pass | Sequential same-agent check (not independent) | 2026-12-30 | |
| V5 | Full gate | Workspace gate passes with all changes | `tools/gate.sh` | `gate passed: full` | `gate passed: full`; 5,298 Rust tests passed, 0 failed, 70 ignored; governance/web/tooling checks pass | Pass | Sequential same-agent check (not independent) | 2026-12-30 | Initial gate exposed formatting only in two touched files; `cargo fmt --all` applied and gate reran green |
| V6 | P3 model event corrections | `level.vwap_cross` emits nothing on equality and strict-cross direction; three sign-change events emit neutral `0` on exact-zero transition | `cargo test -p quantrule-model --lib 'events::extended::tests::audit'`; fixture regeneration diff; `cargo test -p quantrule-model-service --test model --test bundle` | New regressions pass; existing golden behavior unchanged; oracle updated to new identity | 13 audit tests passed; fixture regeneration diff empty; model-service 5+8 passed with oracle `sha256:12e4a979…` at 67,624 bytes; simulation identity tests passed | Pass | Sequential same-agent check (not independent) | 2026-12-30 | Changes are stateless and causal; no new event/parameter/claim |
| V7 | P3 model edition, registry, and Quant record | `model:price-core@2027-01-03` / registry `2027-01-02.1` is consistent across dated contracts, registry revisions, generated artifacts, lock, exception decision, current references, and validation record | `cargo run --quiet -p quantrule-governance -- check --all`; `verification build`; file review | Governance passes; all current references and generated files use the new identity; Quant record exists | Governance check ok; registry 88 indicators/187 events regenerated; `model-freeze-exceptions.json` and governance decision record the approved exception; validation record written at `docs/reports/2026-12-30/whole-project-independent-audit-model-validation.md` | Pass | Sequential same-agent check (not independent) | 2026-12-30 | Quant Validator pass is sequential same-agent, not independent |
| V8 | Closure | Changed files limited to approved scope; audit/plan/AI logs honest; Git operations limited to authorization | `git status --short`; diff review; final `check --all` | Only scoped docs/code/tooling/model-edition files plus required CI baseline refresh; commit/push/PR authorized; no merge; audit findings remain `In progress` until merge | All changes scoped; committed as `996283d4`, pushed branch, PR #1863 opened; pre-existing main web-e2e snapshot refreshed for the new `StageInput` rows; no merge or board mutation; `governance check ok` and formatting clean after record updates | Pass | Sequential same-agent check (not independent) | 2026-12-30 | Human review and merge remain pending; post-merge Fixed/Verified transitions and cleanup remain |

## Risks and recovery

- Risk: a doc edit accidentally states a stale output list; recovery: compare against `portfolio.rs`
  constants and registry outputs before commit.
- Risk: atomic helper changes alter normal secret file formatting; recovery: `test_secrets.sh`
  exercises round-trip parsing and idempotent reruns; revert only with human approval if a regression
  appears.
- Risk: the new model edition is immutable once published; rollback before merge is a working-tree
  revert of the scoped files only with human approval; no historical edition, claim, or baseline is
  rewritten.
- Risk: future-dated edition/revision `2027-01-03` / `2027-01-02.1` depends on the recorded human
  exception; if unpublished, the gate still requires the approval record to remain present.
- Rollback for P1/P2 and the model correction is a normal working-tree revert; no schema or
  migration change is involved.

## Stop conditions

- Stop before any commit, push, pull request, merge, release, or board update unless separately
  authorized; the worktree state is reviewed uncommitted.
- Stop if a governance checker requires a different documentation format or a non-approved identity.
- Stop if the model fix requires a formula, event, parameter, claim, or dependency outside the two
  approved audit corrections.
- Stop if the security fix would require changing the operator-facing `--out` contract beyond
  symlink/atomic safety.
