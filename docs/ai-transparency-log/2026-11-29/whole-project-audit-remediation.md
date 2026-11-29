# AI transparency log — 2026-11-29 audit remediation plan

- Date: 2026-11-29 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 2
  (Remediation Plan) + [Execution Plan](../../workflows/execution-plan.md).
  Claim type: Behaviour Claim.
- Intent: turn the 75 findings of `AUDIT-2026-11-29-whole-project` into one
  reviewable execution plan, order the Critical and Major fixes first, and stop
  at the human plan-approval gate. No implementation starts here.
- Boundary: the Planner pass is read-only against the code. The only file added
  is the plan and this log. No code, test, configuration, registry, issue, pull
  request, commit, push, merge, release, tag, deployment, or board item was
  changed.
- Plan:
  [`docs/execution-plans/2026-11-29/whole-project-audit-remediation.md`](../../execution-plans/2026-11-29/whole-project-audit-remediation.md)
- Audit:
  [`docs/audits/2026-11-29/whole-project-audit.md`](../../audits/2026-11-29/whole-project-audit.md)

## What was read

- The full audit document and its 75 findings, including the Critical CSV and
  research-reference paths, the retention cluster, the model/backtest/client
  clusters, and the release/audit records.
- `AGENTS.md` sections 3, 4, 5, 6, 8, 9, 11, 13, and 14; the Audit Workflow and
  Execution Plan Workflow; the audit and plan formats.
- The prior `2026-11-17` whole-project remediation plan as the structural
  precedent, without reusing its findings or statuses.
- The cited code paths for the two Critical findings, the retention references,
  the config-identity and manifest paths, the model ladder/progression/
  divergence/registry paths, and the client/app/deploy paths.

## Method and evidence

1. Mapped every finding `AUD-2026-11-29-01` to `-75` to exactly one work item.
   The plan's traceability table was checked with:
   `awk -F'|' '/^\| P[0-9]+\.[0-9]+ \|/ && $2 !~ /P0\.1/ {print $3}' ... |
   grep -oE '[0-9]{2}' | sort -n | uniq` → all 01–75, 75 unique IDs.
2. Grouped related findings into one work item where the fix is one seam
   (retention references, config identity, publish/finalize, model events,
   client parity). The audit's own finding IDs remain the traceability unit.
3. Wrote the verification table with a row for every work item and every
   closure step (V01–V43), all `Pending`; no row was pre-filled as `Pass`.
4. Ran `qr-governance check --checker execution-plans` against the plan; it
   printed `governance check ok`. Ran the link checker; it failed only because
   this log did not yet exist, then passed after the log was added.

## Decisions left to the human

- D1: sequential P0 → P1 → P2–P9 order versus parallel phases. Recommended
  sequential; parallel only with explicit authorization.
- D2: Quant Researcher/Developer/Validator for every model, strategy,
  accounting, or portfolio behavior change. Recommended yes.
- D3: one reference table plus stage/run citation checks and a leader/advisory
  lock, versus cross-service queries or documented independent expiry.
  Recommended the reference table.
- D4: preserve the catalog `config_hash` through the materialized workspace,
  versus canonicalizing parsed fields or renaming the artifact field.
  Recommended preservation.
- D5: correct the registry/docs to the implemented model predicates, versus
  changing the detectors and re-baselining. Recommended docs for the contract
  drift; a code semantic change is a separate human/Quant decision.
- D6: a dated correction naming the 53 `Fixed` and the verifier waiver, versus
  an Improvement Verifier pass. Recommended the dated correction now; the
  verifier pass before any future `Verified` claim.
- D7: update the release index to the unsigned ADR-PC-001 boundary. Recommended.
- D8: reconcile the browser to the shell/API contract. Recommended.
- D9: stream the publish path and stop copying the model bundle into every run.
  Recommended, with the memory preflight as an interim guard.
- D10: create one fix issue/sub-issue per work item after approval. Recommended;
  no board change before approval.

## Learning and rejected suggestions

- The audit's 75 findings are not 75 independent fixes. The plan groups them
  into 38 work items; the traceability table still names every finding once.
- The audit pass proposed the CSV and research-reference defects as Critical;
  the plan keeps them as P1 and does not start with the records/docs fixes.
- The model `structure.scale` finding (`AUD-40`) and the registry-formula
  finding (`AUD-39`) are contract choices, not unconditional code changes. The
  plan records D5 and requires the human/Quant decision before editing a
  published model formula.
- The audit/release finding (`AUD-11`) is not fixed by rewriting published
  release notes; the plan uses a dated addendum or the next release and makes
  the checker cross-check the named audit document.
- The retention cluster (`AUD-08`–`-10`) is one reference-graph design, not three
  independent patches; D3 is the decision point.
- The plan does not create issue numbers or branches. The Planner assigns them
  after approval, as `AGENTS.md` sections 11 and 13 require.

## What was not done

- No fix, test, migration, issue, sub-issue, PR, commit, push, merge, release,
  tag, deployment, or board change.
- No claim that the plan is approved or that any finding is `Verified`.
- No claim that the browser, composed, HA, Windows, or full-size performance
  tiers were exercised; the plan marks those rows `Blocked` if the tier is not
  available.

## Human approval (2026-11-29)

The human approved this plan on 2026-11-29. The plan status is `Approved`; the
10 decisions are approved as recorded, with D5 limited to the documentation/
evidence correction unless a separate Quant decision changes a detector. The
audit findings were moved from `Open` to `Triaged` and linked to this plan; no
finding is `Verified`.

No commit, push, issue, sub-issue, branch, worktree, fix, pull request, merge,
release, tag, deployment, or board change was made in the approval step. The
next gate is the commit of the approved plan; implementation starts with P1.1
after that and after the fix issue is created.
