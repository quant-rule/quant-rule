# Fresh Audit Model-Change Remediation

- Status: In Progress
- Date: 2026-12-30 (UTC)
- Issue: none (fresh audit work item; no issue number invented)
- Claim type: Behaviour Claim
- Owner: Quant Researcher / Quant Developer / Quant Validator (sequential passes)
- Workflow: [Model Change](../../workflows/model-change.md)
- Approval: Human, 2026-12-30 (UTC), instruction `APPROVE PROCEED` authorizing the
  model behavior change, future-dated identity `model:price-core@2027-01-04`, and
  registry `2027-01-03.1`
- Audit: [`docs/audits/2026-12-30/fresh-whole-project-audit.md`](../../audits/2026-12-30/fresh-whole-project-audit.md)
- AI log: [`docs/ai-transparency-log/2026-12-30/fresh-whole-project-model.md`](../../ai-transparency-log/2026-12-30/fresh-whole-project-model.md)
- Validation record: [`docs/reports/2026-12-30/fresh-whole-project-audit-model-validation.md`](../../reports/2026-12-30/fresh-whole-project-audit-model-validation.md)

## Intent

Resolve the two model-behavior findings from the fresh 2026-12-30 audit without mixing
them into program remediation: `AUD-2026-12-30-86` (`signal.cmf_cross` uses candle-body
sign instead of cross direction) and `AUD-2026-12-30-87` (measured-move state is
pivot-pair-keyed while `model:price-core@2027-01-03` states numeric-target identity).
Both change published model event/readings output and therefore require a new frozen
model edition, registry revision, golden fixtures/lock, model-service oracle, and a
Quant Validator record.

## Current state

The audit baseline is `9dd82ce413effdd15f3f209cd4ac6184ab0c8359`. The prior program
plan covers findings `AUD-2026-12-30-88`..`-118` in the same worktree; this plan
covers only `-86`/`-87`. The human authorized model remediation on 2026-12-30 after
the program gate passed.

## Scope

Included:
- Confirm the intended event direction and measured-move identity with the Quant
  Researcher; implement the approved corrections as Quant Developer.
- Freeze the new `price-core` edition `model:price-core@2027-01-04` with registry
  `2027-01-03.1` under the declared future-dated exception and dated human approval
  record, with updated contract docs, registry revisions, golden fixtures/lock,
  model-service oracle, simulation criteria identity, config examples/defaults, and
  model README/architecture status.
- Add red-bar/green-bar/doji CMF cross tests and two-pivots-same-target measured-move
  tests; regenerate only affected golden fixtures deliberately.
- Quant Validator record (sequential same-session passes disclosed as not independent
  if separate agents are unavailable).

Excluded:
- Program fixes `AUD-2026-12-30-88`..`-118` (separate approved program plan).
- Strategy, execution, portfolio, baseline, or live-trading changes.
- Commits, pushes, PRs, releases, or board mutations without separate authorization.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Emit `+1`/`-1` from the CMF cross direction, not candle-body sign | Cross-up on red and cross-down on green now report the cross side | Human `APPROVE PROCEED` 2026-12-30 |
| D2 | Key measured-move state and hit suppression by numeric target price | Sticky state survives pivot-pair changes; one hit per numeric target | Human `APPROVE PROCEED` 2026-12-30 |
| D3 | Freeze as `model:price-core@2027-01-04` / registry `2027-01-03.1` | New immutable edition and registry revision; prior editions remain historical | Human `APPROVE PROCEED` 2026-12-30 |
| D4 | Do not commit/push/PR in this run | Git approval gates preserved | Human gate |

## Human gates

1. Model behavior and future-dated identity approved 2026-12-30 (`APPROVE PROCEED`);
   recorded in `docs/governance/2026-12-30/fresh-whole-project-audit-model-freeze-approval.md`
   and `docs/registry/model-freeze-exceptions.json`.
2. Human review/acceptance of the Quant Validator record and merge remain pending.

## Work breakdown

1. Quant Researcher: confirm contract direction and numeric-target identity.
2. Quant Developer: patch `flow.rs`, `domain_extra.rs`, `domain_events.rs`; add
   regression tests; regenerate the affected event fixture deliberately.
3. Quant Developer: create the 2027-01-04 contracts, registry revision, golden lock,
   identity constants, config/test fixtures, and model-service oracle.
4. Quant Validator (sequential same-session pass): reproduce focused tests, model
   service oracle, governance check, and full gate; record residual limits.
5. Orchestrator: update audit/plan/AI/changelog records; stop at human review gate.

## Verification

| Check | Command | Expected |
|---|---|---|
| Format | `cargo fmt --all -- --check` | clean |
| Focused regressions | `cargo test -p quantrule-model --lib 'events::extended::tests::audit'` | 15 passed |
| Model crate | `cargo test -p quantrule-model --no-fail-fast` | all pass |
| Model service | `cargo test -q -p quantrule-model-service --test model --test bundle` | 5 + 8 passed |
| Simulation/app identities | `cargo test -q -p quantrule-app --lib config::tests`; simulation identity tests | pass; Postgres tests ignored with reason |
| Registry/governance | `qr-governance registry --write`; `verification build --root .`; `qr-governance check --all` | generated docs current; `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full` |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| MV1 | Model behavior contract | Human approves CMF direction, measured-move numeric-target behavior, and edition identity | `docs/governance/2026-12-30/fresh-whole-project-audit-model-freeze-approval.md`; `docs/registry/model-freeze-exceptions.json`; `docs/model/2027-01-04/price-core.md` | approval recorded before implementation | Approval record and exception entries added with approved_on 2026-12-30; contracts created for `model:price-core@2027-01-04` / registry `2027-01-03.1` | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Human instruction `APPROVE PROCEED` |
| MV2 | Engine fixes and tests | CMF cross direction follows cross (+1/-1) on red, green, doji bars; measured-move state and hit identity are numeric-target-keyed; regression tests added | `cargo test -p quantrule-model --lib 'events::extended::tests::audit'`; `cargo test -p quantrule-model --no-fail-fast` | focused 15 passed; model crate passes | 15 passed; model crate 729 lib + integration tests pass, 0 failed; test asserts one hit and one level test at bar 21 for a shared numeric target | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Extended events fixture regenerated deliberately: 9 CMF direction cells changed |
| MV3 | Model edition/registry/fixtures | New edition, registry revision, golden lock/fixtures, model-service oracle, criteria/config references agree | `qr-governance check --all`; `cargo test -q -p quantrule-model-service --test model --test bundle`; app/simulation tests | checker ok; service/app/simulation tests pass | `governance check ok`; model-service 5 + 8 passed, oracle `sha256:a13df83c7a0e6d9fcd832e87fdaca7b05553a73feab1fac1aaf0181df164280c` at 67,624 bytes; app 41 passed; simulation 6 + 6 passed, Postgres ignored | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Registry bumps cmf/measured_move_targets and 3 events; all current references advanced |
| MV4 | Validation/verification record | Quant Validator record covers behavior change and residual risk; verification evidence cites new tests | `docs/reports/2026-12-30/fresh-whole-project-audit-model-validation.md`; `docs/registry/verification.json`; `tools/gate.sh` | record present; governance ok; full gate passes | Report written; verification manifest cites both audit tests; full gate result recorded in report | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Same-session Quant Validator disclosed as not independent |
| MV5 | Records/cleanup | Audit findings `-86`/`-87` set to Fixed after implementation; separate from program plan; no commit/push/PR/merge | audit doc, plan diff, `git status --short --branch` | status traceable; only intended uncommitted changes | Findings `-86`/`-87` set Fixed; separate model plan and AI log updated; uncommitted only, no Git gate actions | Pass | Sequential same-agent pass (not independent) | 2026-12-30 | Verification/acceptance remains human-owned |

## Risks and recovery

- Model output changed only in the two audited cases; full fixture diff confirms only
  9 CMF direction cells changed and the measured-move regression is isolated to the
  new test.
- Historical editions and accepted baselines (including `MODEL-2026-12-25-01`) are
  unchanged; prior registry records remain preserved.
- If human review rejects the behavior change, revert the listed model/registry/docs
  edits together; do not rewrite a published identity.

## Stop conditions

- Human rejects behavior change or future-dated identity.
- A check reveals a new model output change outside the two audited defects.
- A test must be weakened or an unrelated fixture regenerated to pass.
- Commit, push, PR, merge, release, or board mutation would be required.

## Related documents

- [`docs/workflows/model-change.md`](../../workflows/model-change.md)
- [`docs/audits/2026-12-30/fresh-whole-project-audit.md`](../../audits/2026-12-30/fresh-whole-project-audit.md)
- [`docs/execution-plans/2026-12-30/fresh-whole-project-audit.md`](fresh-whole-project-audit.md)
- [`docs/governance/2026-12-30/fresh-whole-project-audit-model-freeze-approval.md`](../../governance/2026-12-30/fresh-whole-project-audit-model-freeze-approval.md)
- [`AGENTS.md`](../../../AGENTS.md)
