# Model Audit Remediation — AUD-2026-12-30-58 and -60

- Status: In Progress
- Date: 2026-12-31 (UTC)
- Issue: none (audit remediation work item; no issue number invented)
- Claim type: Behaviour Claim
- Owner: Quant Researcher / Quant Developer / Quant Validator (sequential passes)
- Workflow: [Model Change](../../workflows/model-change.md), [Audit Workflow](../../workflows/audit-workflow.md)
- Approval: Human, 2026-12-31 (UTC), instruction `APROVE PROCEED` authorizing
  the model behavior corrections, future-dated identity `model:price-core@2027-01-05`,
  and registry `2027-01-04.1`
- Audit: [`docs/audits/2026-12-30/audit-follow-up.md`](../../audits/2026-12-30/audit-follow-up.md)
- AI log: [`docs/ai-transparency-log/2026-12-31/model-audit-58-60.md`](../../ai-transparency-log/2026-12-31/model-audit-58-60.md)
- Validation record: [`docs/reports/2026-12-31/model-audit-58-60-validation.md`](../../reports/2026-12-31/model-audit-58-60-validation.md)

## Intent

Resolve the two remaining model-behavior findings from the 2026-12-30 audit
follow-up without mixing them into program or research work:
`AUD-2026-12-30-58` (`level.profile_va_reentry` emits on full value-area jumps)
and `AUD-2026-12-30-60` (Ichimoku/Bollinger events swap primary and reference
values). Both change published model event fields and therefore require a new
frozen model edition, registry revision, golden fixture and lock update, and a
Quant Validator record.

## Current state

Baseline `main` is `77f06461` (`model:price-core@2027-01-04` / registry
`2027-01-03.1`). The follow-up audit deferred `AUD-58` and `AUD-60` to a separate
model-edition change; `AUD-59` was already corrected by the 2027-01-03 edition.
The model-edition date `2027-01-05` is the next free date in the `price-core`
line and registry `2027-01-04.1` is the next revision.

## Scope

Included:
- `level.profile_va_reentry`: require the current close to be inside `[VAL, VAH]`
  as well as the prior close outside on the opposite side; a jump from above VAH
  to below VAL (or its mirror) emits no event.
- `signal.ichimoku_cloud_break` and `signal.bollinger_breakout`: publish the
  crossed boundary/band as `primary_value` and the close as `reference_value`.
- Freeze `model:price-core@2027-01-05` with registry `2027-01-04.1` under the
  recorded future-dated exception; update contracts, registry revisions,
  golden fixtures/lock, model-service oracle, simulation criteria, current config
  and living-document references, and add regression tests.
- Quant Validator record, audit status updates, changelog, and AI log.

Excluded:
- New indicators, events, parameters, or claims; strategy, execution, portfolio,
  baseline, or live-trading changes.
- Any research programme or validation partition access.
- Commits, pushes, PRs, merges, releases, or board mutations without separate
  authorization.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Require `VAL <= close <= VAH` for re-entry after an outside close | Gap-throughs no longer emit a wrong-side re-entry; inside re-entries unchanged | Human `APROVE PROCEED` 2026-12-31 |
| D2 | Ichimoku and Bollinger events publish boundary/band primary and close reference | Event fields match the contract semantics | Human `APROVE PROCEED` 2026-12-31 |
| D3 | Freeze `model:price-core@2027-01-05` / registry `2027-01-04.1` | New immutable edition; prior editions and baselines remain historical | Human `APROVE PROCEED` 2026-12-31 |
| D4 | Do not commit/push/PR in this run | Git approval gates preserved | Human gate |

## Human gates

1. Model behavior and future-dated identity approved 2026-12-31
   (`APROVE PROCEED`); recorded in
   [`docs/governance/2026-12-31/model-audit-58-60-freeze-approval.md`](../../governance/2026-12-31/model-audit-58-60-freeze-approval.md)
   and `docs/registry/model-freeze-exceptions.json`.
2. Human review/acceptance of the validation record and merge remain pending.

## Work breakdown

1. Quant Developer: fix `profile.rs` and `trend_volatility.rs`; add audit
   regression tests; update existing event assertions.
2. Quant Developer: regenerate affected golden fixtures deliberately and verify
   the diff contains only the expected fields/events.
3. Quant Developer: create the 2027-01-05 contracts, registry revision, contract
   triggers, golden lock, identity constants, fixtures, and service oracle.
4. Quant Validator (sequential same-session pass): reproduce focused tests,
   model-service oracle, governance checks, and the full gate; record limits.
5. Orchestrator: update audit statuses, plan, AI log, validation report, and
   changelog; stop at the human review gate.

## Verification

| Check | Command | Expected |
|---|---|---|
| Format | `cargo fmt --all -- --check` | clean |
| Focused audit regressions | `cargo test -p quantrule-model --lib 'events::extended::tests::audit'` | pass |
| Model crate | `cargo test -p quantrule-model --no-fail-fast` | pass |
| Model service | `cargo test -q -p quantrule-model-service --test model --test bundle` | pass |
| Simulation/app identities | `cargo test -q -p quantrule-app --lib config::tests`; simulation identity tests | pass |
| Registry/governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full` |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| MV1 | Contract and identity | Human approves the two corrections and edition identity | approval record; freeze exceptions; new model contracts | approval recorded before implementation | Approval record, freeze-exception entries, and `2027-01-05` contracts added with `2027-01-04.1` registry; `model:price-core@2027-01-05` is the current edition | Pass | Sequential same-agent pass (not independent) | 2026-12-31 | Human instruction `APROVE PROCEED` |
| MV2 | Engine fixes and regressions | Re-entry interval membership and primary/reference order corrected | focused audit tests; model suite | focused and full model tests pass | 18 focused audit regressions passed; full model crate passed; `extended_events_golden.csv` changed 26 rows only (20 code-159 and 6 code-160 swaps), no event 34 row changed | Pass | Sequential same-agent pass (not independent) | 2026-12-31 | |
| MV3 | Edition/registry/fixtures | New edition, registry revision, fixtures, lock, service oracle, simulation criteria agree | governance check; service/app/simulation tests | checker and focused suites pass | `governance check ok`; model-service 5 + 8 passed with oracle `sha256:4849a65d…ae87` at 67,624 bytes; app 41 passed; simulation 6 + 6 passed; registry/write and verification build updated | Pass | Sequential same-agent pass (not independent) | 2026-12-31 | |
| MV4 | Validation record | Quant Validator record covers behavior change and limitations; full gate passes | validation report; `tools/gate.sh` | report present; full gate passes | Validation report written; `tools/gate.sh` returned `gate passed: full` | Pass | Sequential same-agent pass (not independent) | 2026-12-31 | |
| MV5 | Records and cleanup | Audit findings 58/60 set Fixed; no commit/push/PR/merge | audit diff; `git status --short --branch` | only intended uncommitted changes | Findings 58/59/60 updated to Fixed in the audit table; audit/plan/AI/changelog/validation records updated; changes remain uncommitted on the task branch | Pass | Sequential same-agent pass (not independent) | 2026-12-31 | Human acceptance remains pending |

## Risks and recovery

- The only output changes are the two audited event corrections; the fixture and
  test diffs must confirm no other event or reading value changed.
- Historical editions, contracts, claims, and baselines remain unchanged.
- If human review rejects the change, revert the model/registry/docs edits
  together; do not rewrite a published identity.

## Stop conditions

- Human rejects the behavior change or future-dated identity.
- A check reveals a model output change outside the two audited defects.
- A test must be weakened or an unrelated fixture regenerated to pass.
- Commit, push, PR, merge, release, or board mutation would be required.
