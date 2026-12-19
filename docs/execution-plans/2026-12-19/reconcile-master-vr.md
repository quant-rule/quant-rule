# Reconcile Master Plan VR Records — Execution Plan

- Date: 2026-12-19 (UTC)
- Status: Verified
- Post-merge: PR #1740 merged at `884e9a7d48b3d047d1b20035b89fb61e343ac046`; task worktree/branch cleaned; `VR-25` and `RC-07` moved to `Pass` in the post-merge records update
- Approved: Human instruction `aprove proceed` (2026-12-19 UTC), approving the four-item reconciliation checklist recorded in the final-closure follow-up
- Claim type: ADR (Architecture Decision)
- Workflow: Execution Plan + Recordkeeping + Expert Assessment
- Plan and AI log: `docs/execution-plans/2026-12-19/reconcile-master-vr.md`, `docs/ai-transparency-log/2026-12-19/reconcile-master-vr.md`

## 1. Intent

Reconcile the merged master plan and closure records with the human-approved
master execution plan checklist. Restore the authoritative `VR-01..VR-25`
criteria (the merged plan had a reconstructed table with different meanings),
record the human's review/acceptance of the draft dossier `ASSESS-2026-12-18-01`,
resolve the `VR-07` implementation wording honestly, and record the accepted
verification limitations without fabricating evidence, expert diagnosis, or a
new release/claim/baseline decision.

## 2. Current state

- Merged `main` is clean at `2acc490a`; PRs #1737–#1739 closed WP5, WP6, and
  the final dossier package.
- `docs/execution-plans/2026-12-18/close-all-remaining-gaps.md` records baseline
  `f4fe2c96`, snapshot `fc0f4233`, `WP6-V1 = Pass`, but its
  `Final closure reconciliation — VR-01..VR-25` table is a reconstruction with
  different row meanings than the human-approved plan text.
- The dossier build is complete (816 files; 12M Markdown / 95M PDF, 8,500
  pages), assessments/governance checks pass, and the fresh-context no-gap audit
  returned `Approve`. The manifest remains `draft`; no send or diagnosis exists.
- Two 2026-12-18 execution plans (`research-condition-gates.md`,
  `wp5-remaining-waves.md`) still say `Status: In Progress` even though every
  verification row is `Pass` and the work is merged.

## 3. Scope

Included:

1. Create the dedicated worktree, plan, and AI transparency log.
2. Replace the reconstructed `VR-01..VR-25` table in the master plan with the
   authoritative human-approved criteria, evidence, observed results, and
   honest qualifications; record the approved `VR-07` scope clarification and
   the stale `V01–V40` reference.
3. Add a dated human-decision addendum recording the `aprove proceed` approval
   of: the VR reconciliation, the `VR-07` implementation interpretation, the
   review/tier/rollback limitations, and human review/acceptance of the draft
   dossier while keeping manifest status `draft` (not sent; no expert diagnosis).
4. Update the assessment index and diagnosis README to reflect human review of
   the draft dossier without changing the frozen manifest/briefing/Markdown/PDF
   or fabricating a diagnosis.
5. Reconcile stale record statuses (`research-condition-gates`,
   `wp5-remaining-waves`), add dated reconciliation links to the prior
   final-dossier record if useful, and update `CHANGELOG.md`.
6. Run a fresh-context review subagent over the reconciliation, record its
   report, remediate findings, run fmt/governance/full gate, open PR, wait for
   CI, merge, and clean the worktree/branches.

Excluded:

- Changing the frozen dossier snapshot `fc0f4233`, manifest status, briefing,
  Markdown, or PDF; sending the dossier to an expert; fabricating a diagnosis.
- Changing `model:price-core@2026-12-13`, `MODEL-2026-12-15-01`, claims,
  baselines, validation evidence, code, migrations, deployment, release tags,
  or confirmation partition access.
- Implementing per-model RabbitMQ stage jobs, per-model leases, or a new
  explicit fan-out semaphore (the approved resolution is the documented
  implementation interpretation and recorded residual risk).

## 4. Decisions and assumptions

- The human-approved master plan text pasted into the review is authoritative
  for `VR-01..VR-25`; the merged reconstructed table is superseded by a dated
  addendum in the master plan.
- `VR-07` is closed as `Accepted risk` with the human's `aprove proceed`
  approving the documented implemented design: one reference-only RabbitMQ run
  message, in-worker concurrent reference-only model-service bundle fan-out,
  deterministic fan-in, required-model failure blocking, whole-run
  lease/retry/cancellation/idempotency, and queue payload guard. There are no
  per-model RabbitMQ stage jobs or per-model leases; selected models are bounded
  by the 15 executable domain lines.
- At the time of this 2026-12-19 reconciliation no separate `V01–V40`
  verification table had been located in the tree; the later final-closure
  reconciliation records the table at
  `docs/execution-plans/2026-12-19/multi-model-gap-closure.md:135`, while
  `WP0-V1..WP6-V1` plus `VR-01..VR-25` remain the authoritative rows.
- The dossier stays `draft` per the Expert Assessment status vocabulary:
  `draft` is not replaced by `closed`/`answered` without an expert diagnosis, and
  `sent` would falsely claim a send. Human review/acceptance is recorded as a
  governance/index fact instead.

## 5. Work breakdown

| Step | Work | Roles | Paths |
|---|---|---|---|
| RC1 | Worktree, plan, AI log | Orchestrator | this plan/log |
| RC2 | Master plan VR reconciliation and addendum | Orchestrator, Human decision owner | master plan, governance addendum |
| RC3 | Dossier review record and index updates | Orchestrator | assessments README/diagnosis README |
| RC4 | Stale plan statuses, prior-record note, changelog | Orchestrator | 2026-12-18 plans, `CHANGELOG.md` |
| RC5 | Fresh-context review subagent and remediation | Orchestrator, fresh-context reviewer | report under `docs/reports/2026-12-19/` |
| RC6 | Gates, PR CI, merge, cleanup | Orchestrator, sequential verifier | git, PR, worktree check |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| RC-01 | RC1 worktree and records | Dedicated worktree/branch, plan, and AI log exist before edits | `git worktree list`; files present | Present | Worktree `quant-rule--reconcile-master-vr` on `docs/reconcile-master-vr`; plan and AI log created before edits | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| RC-02 | RC2 master plan | Authoritative `VR-01..VR-25` criteria restored with evidence, qualifications, `VR-07` accepted-risk clarification, and `V01–V40` note | master plan review; decision addendum | Consistent with approved plan | Authoritative checklist restored; `VR-07` recorded `Accepted risk` with scope/residual risk; `V01–V40` stale reference documented; review confirmed content; initial premature `VR-25 Pass` corrected to `Pending` with honest pre-merge text | Pass | Sequential same-agent verifier | 2026-12-19 | No fabricated evidence |
| RC-03 | RC3 dossier review | Human review/acceptance recorded; manifest remains `draft`; no diagnosis fabricated; index/diagnosis note updated | governance addendum; index row; assessment checker | Recorded; draft preserved | `docs/governance/2026-12-19/final-closure-decision-addendum.md` records human review/acceptance from `aprove proceed`; assessment index/diagnosis README updated; manifest stays `draft`; snapshot/briefing/MD/PDF unchanged and no diagnosis file created; assessment checker passes | Pass | Sequential same-agent verifier | 2026-12-19 | No send/diagnosis claim |
| RC-04 | RC4 record hygiene | Stale plan statuses reconciled; prior-record addendum links present; changelog updated | plan headers; diff review; changelog | Consistent | `research-condition-gates.md` and `wp5-remaining-waves.md` headers set `Verified` with all rows `Pass`; dated addenda added to final-dossier plan/AI log; `CHANGELOG.md` `[Unreleased]`/`Changed` updated | Pass | Sequential same-agent verifier | 2026-12-19 | No behavior change |
| RC-05 | RC5 fresh-context review | Fresh-context subagent reviews reconciliation; report recorded; findings addressed | reports `docs/reports/2026-12-19/reconcile-master-vr-review.md`, `docs/reports/2026-12-19/reconcile-master-vr-re-review.md` | Approve/no blocking finding | Initial fresh-context review returned Request changes (Major premature `VR-25 Pass`, Minor plan/AI placeholders); both remediated (`VR-25` now `Pending`, plan/AI completed); fresh-context re-review returned Approve, confirming pre-merge records are truthful and post-merge `VR-25`/`RC-07` `Pass` updates remain honestly pending | Pass | Fresh-context subagent | 2026-12-19 | Not external human audit |
| RC-06 | RC6 gates | `cargo fmt --all -- --check`, `qr-governance check --all`, `git diff --check`, full `tools/gate.sh` pass | commands observed | Pass | `cargo fmt --all -- --check`, `qr-governance check --all`, `check --checker assessments`, and `git diff --check` passed; full `tools/gate.sh` passed with worktree-local target (335 web tests) | Pass | Sequential same-agent verifier | 2026-12-19 | Worktree-local target |
| RC-07 | RC6 PR/merge/cleanup | PR checks green, merged, worktree and local/remote branch removed, main clean | PR CI; `git worktree list`; `qr-governance worktree check` | Complete | PR #1740 checks (`plan_and_check`, `sync`, `Gate`) passed; merged at `884e9a7d48b3d047d1b20035b89fb61e343ac046`; `quant-rule--reconcile-master-vr` worktree and `docs/reconcile-master-vr` local/remote branch removed with `qr-governance worktree check` clean; post-merge records update moves master `VR-25` and this row to `Pass` | Pass | Sequential same-agent verifier | 2026-12-19 | Post-merge records update |

## Post-merge records update (2026-12-19)

PR #1740 passed CI (`plan_and_check`, `sync`, `Gate`) and merged at
`884e9a7d48b3d047d1b20035b89fb61e343ac046`. The
`quant-rule--reconcile-master-vr` worktree and `docs/reconcile-master-vr`
local/remote branch were removed after `qr-governance worktree check` reported
clean; master `VR-25` and `RC-07` are updated to `Pass`. This post-merge records
update changes only plan/AI-log/master-plan status text and no code, config,
registry, dossier snapshot, claim, baseline, release, or migration state.

## Risks and recovery

- Record edits could contradict the frozen dossier snapshot; changes stay outside
  the snapshot and manifest/briefing/MD/PDF remain untouched.
- Human review is recorded only from the explicit instruction `aprove proceed`;
  no claim of expert send/diagnosis is made. Rollback is a revert of the
  docs-only PR; no data, code, or migration state changes.

## Stop conditions

Stop and request human direction if the reconciliation would require changing
the frozen dossier snapshot, accepting a claim/baseline, changing `price-core`,
claiming an expert diagnosis/send, implementing queue architecture changes, or
passing a gate/test that fails without an in-scope fix.

## Addendum — 2026-12-19 bounded fan-out clarification

The `VR-07` spot check and decisions above describe the tree before the merged
gap-closure PR #1745 (`c18abf09`). That later merged change added an explicit
in-worker fan-out semaphore (limit 4) and two-attempt per-model retry, with
per-model idempotency and deterministic sorted fold; the gap-closure 2 work
keeps and tests that implementation. Separate per-model RabbitMQ stage jobs and
per-model leases remain the documented boundary. This addendum corrects the
stale "no explicit fan-out semaphore" wording without rewriting the original
reconciliation record.
