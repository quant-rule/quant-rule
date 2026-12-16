# RVOL Evaluator v2 Remediation Plan — AI Transparency Log

- Date: 2026-12-16 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/execution-plans/2026-12-16/rvol-evaluator-remediation.md`
- Claim type: Behaviour Claim; planning record, no model or edge claim

## Intent and boundary

At the human's direction, the agent acted as Planner for the read-only audit
`AUD-2026-12-16-01..09`. It verified the finding references against the audit,
grouped the findings into a dependency order, compared remediation options, and
wrote a `Proposed` execution plan with a verification table and traceability.
The audit document was moved to `Published` with findings `Triaged` and linked
to the plan. No code, tests, protocol, claims, registry, or research runs were
changed; implementation is not authorized until the plan and its P1 methodology
addendum are approved.

## Verification and evidence

| Item | Observed |
|---|---|
| Finding verification | Re-read the audit evidence, evaluator sources, tests, and recorded B-RANGE/preflight data from the audit work |
| Plan | Written with intent, current state, scope, assumptions, decisions D1-D10, acceptance criteria, work breakdown P1-P7, verification, verification table V01-V20, traceability, risks, and stop conditions |
| Audit status | `Draft` -> `Published`; all nine findings `Open` -> `Triaged` -> `Planned`; each row links the plan |
| Boundary | No implementation, no new dependency, no protocol/claim/baseline change; historical RVOL artifacts remain untouched |
| Checks | `qr-governance check --checker audit-backlog` and `qr-governance check --all` reported `governance check ok`; `git diff --check` passed |

## Learning

- The evaluator contract, not only the code, encodes the invalid randomization
  null, so the plan gates implementation on a separate P1 methodology addendum
  and Quant Validator review before any code change.
- Findings 03 and 07 interact: the pooled preflight can allow singleton strata
  to occur, and the cluster SE silently drops them. The plan fixes both fail-closed.
- The plan builds on the unmerged audit branch because the audit record is its
  source; branch stacking and cleanup must be handled after the audit record is
  accepted.

## Plan approval

On 2026-12-16 the human approved the plan. The plan status moved to `Approved`;
the audit findings moved from `Triaged` to `Planned` and remain linked to the
approved plan. No implementation, methodology addendum, or code change was
started by this approval-record update; P1 remains the next gate.

## P1 methodology addendum

At the human's direction, the agent started P1 and wrote
`docs/governance/2026-12-16/rvol-evaluator-v2-methodology.md` as a `Proposed`
addendum for human approval. It freezes v2 schema/versioning, the block wild
sign-flip null, HAC and moving-block scales, per-stratum preflight/power,
five-group monotonicity, pair-aware calendar-time handling, timestamp/gap and
cohort enforcement, fail-closed variance rules, and the retirement of the
separate chunk-shuffle gate. The plan moved to `In Progress`; V01 remains
`Pending` until human approval of the addendum. No v2 code, protocol, run,
claim, or data change was made.

The Quant Researcher pass was followed by a sequential same-agent Quant
Validator pass: all nine audit findings map to a rule in the addendum, v1 is
preserved, no rule resamples labelled blocks as a null, event/control times are
retained, and no post-result choice is allowed. This is disclosed as sequential,
not independent external review. Calibration tests under synthetic dependent
data remain a required pre-use gate. `qr-governance check --all` reported
`governance check ok` and `git diff --check` passed after the addendum update.

## P1 addendum approval

On 2026-12-16 the human approved the v2 methodology addendum. Its status moved
to `Approved`; plan verification row V01 closed as `Pass` with the sequential
Quant Validator review disclosed as non-independent. No v2 code or protocol was
started by this approval-record update; P2 is the next implementation phase
under the approved plan.

## P2 v2 protocol, extraction, and counting

At the human's direction, the agent implemented P2 in a new
`model_characterization/v2/` module without changing v1 behavior. Added v2
protocol/cohort/manifest validation, v2 observation and pair types, extraction
with all five A groups, separate event/control time identities, strict
timestamp/bar monotonicity and cadence checks with full-window validation, 15m
gap purging, and non-overlap counting in pair units. Added eight v2 unit tests.
Plan rows V03/V04/V05/V06/V07/V08 carry implementer observations; V04/V05 remain
partially observed pending P4/P3, and reviewer statuses remain Pending. No
protocol, candidate run, claim, registry, data, or frozen evidence changed.

Verification observed: `cargo fmt --all`; `cargo clippy -p
quantrule-governance --all-targets -- -D warnings` passed;
`cargo test -p quantrule-governance improvement::model_characterization`
passed 31 tests (23 v1 + 8 v2).

## P3 v2 inference primitives

At the human's direction, the agent added `v2/inference.rs` without changing v1:
calendar-grid group-centered influence series for reading, matched and C
contrasts; event and control observations placed at their own timestamp;
Bartlett HAC variance and LCB; circular moving-block bootstrap LCB; block wild
sign-flip randomization; `{H, 2H, 3H}` scale helpers; fail-closed singleton
stratum errors; and deterministic synthetic tests. Plan rows V05/V09/V10/V11
carry implementer observations and remain Pending reviewer closure. Full
synthetic calibration and all-offset result integration remain P5/P4. No
protocol, candidate run, claim, registry, data, or frozen evidence changed.

Verification observed: `cargo fmt --all -- --check`,
`cargo clippy -p quantrule-governance --all-targets -- -D warnings`, and
`cargo test -p quantrule-governance improvement::model_characterization`
passed with 36 tests (23 v1 + 13 v2); `qr-governance check --all` reported
`governance check ok`; `git diff --check` passed.

## P4 v2 gates and runner

At the human's direction, the agent implemented P4: required per-cell power
assumptions and per-stratum protocol minima; per-stratum count preflight and
design-correct MDE; five-group monotonicity reporting/gate for reading cells;
all three dependence/HAC/bootstrap/randomization scales; all fixed non-overlap
offsets; fail-closed `underpowered`/`inconclusive`/`fail`/`pass` verdicts; and a
separate `improvement model-characterization-v2` CLI that validates protocol,
cohort manifest and bundles before extraction and writes
`characterization-v2.json`. V1 CLI and output remain unchanged. Plan rows
V03/V04/V08/V10/V12/V13 carry implementer observations and remain Pending
reviewer closure; full synthetic coverage calibration, independent
Quant Validator record, advisory, and final gate remain P5/P6.

Verification observed: `cargo fmt --all -- --check`,
`cargo clippy -p quantrule-governance --all-targets -- -D warnings`, and
`cargo test -p quantrule-governance improvement::model_characterization`
passed with 41 tests (23 v1 + 18 v2); `qr-governance check --all` reported
`governance check ok`; `git diff --check` passed.

## P5 validation and full gate

At the human's direction, the agent added deterministic synthetic calibration
tests in `v2/calibration_tests.rs` and ran the full workspace gate. Final
calibration at 2,000-bar series length: null rejection 16/300 (iid labels) and
15/300 (block labels) at alpha 0.05; HAC and moving-block coverage 0.943 each
for nominal 95% bounds. An earlier exploratory 300-bar simulation (only 6-8
blocks, below the protocol's 20-block minimum) showed anti-conservative
rejection/coverage; it was not accepted as calibration evidence and the final
fixtures use realistic length. The validation record is
`docs/reports/2026-12-16/rvol-evaluator-v2-validation.md`; plan rows V03-V16
are marked Pass by a sequential same-agent Quant Validator/Test Engineer pass,
disclosed as not independent external review.

Verification observed: `cargo test -p quantrule-governance
improvement::model_characterization` passed 43 tests (23 v1 + 20 v2);
`tools/gate.sh` passed full (workspace fmt, clippy, tests, rustdoc, checkers,
Bun checks/tests/build; 335 web tests); `qr-governance check --all` reported
`governance check ok`; `git diff --check` passed. No v1 behavior, protocol,
run, claim, registry, data, or baseline changed.

## P6 advisory and docs

On 2026-12-17 the agent completed P6: added the append-only
`docs/reports/2026-12-17/rvol-characterization-methodology-advisory.md`
qualifying the historical `no_edge` closeout without upgrading claims or
changing the accepted baseline; linked it from the evidence-advisory registry
and programme record; added the separate v2 evaluator contract
`docs/config/2026-12-17/rvol-evaluator-v2.md`; and marked the v1 tooling contract
historical while leaving its content and artifacts intact. Plan rows V17/V18
closed as Pass by a sequential same-agent pass (not independent external
review); P7 review/PR/merge/verifier remains pending. No claim, baseline,
registry, data, or frozen evidence changed; no 2023 access or new research run
was started. `qr-governance check --all` reported `governance check ok` and
`git diff --check` passed.

## P7 delivery, verification, and closure

On 2026-12-17 the agent delivered the work under explicit human authorization:
PR #1701 merged the `ASSESS-2026-12-16-01` dossier and diagnosis at `f875fe1e`;
the remediation branch resolved the CHANGELOG conflict against that merge and
PR #1702 merged at `9492e944` after `plan_and_check`, `sync`, `rust`, and `Gate`
checks passed. On the merged closure tree the sequential same-agent Improvement
Verifier pass ran 43 targeted tests (23 v1 + 20 v2) and `qr-governance check
--all`; both passed and the frozen RVOL report/JSON/closeout, registry, and
protocol diff against `247bb42c` was empty. The audit findings were moved to
`Verified`, the execution plan to `Verified`, and V19/V20 recorded as Pass. This
was a sequential same-agent verifier pass, not independent external review.
The assessment, audit, remediation, and closure worktrees/branches were cleaned
after the closure PR merged; the main repository remains on `main`.
