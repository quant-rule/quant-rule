# AI Transparency Log — Whole-Project Audit Remediation

- Date: 2026-12-12 (UTC)
- Work item: whole-project audit remediation plan
- Tool: DeepSeek V4.1 Flash via OpenCode
- Plan: [`docs/execution-plans/2026-12-12/whole-project-audit-remediation.md`](../../execution-plans/2026-12-12/whole-project-audit-remediation.md)
- Boundary: The agent re-read the ten findings against the baseline, wrote the
  execution plan, and updated the audit statuses from Draft/Open to
  Published/Triaged. The human approved the plan on 2026-12-12; the plan is now
  `Approved`, the findings are `Planned`, and implementation proceeds under the
  approved scope. No commit, push, pull request, or merge has been made.
- Intent: turn the audit findings into a reviewable, ordered remediation plan
  with a verification table, without implementing a proposed plan.

## Verification and evidence

- The baseline is unchanged since the audit: `main` at
  `0b47a2b1ed6c5c60255444153c8429b02a938b90`.
- Every finding was re-read at the cited file and line. None is stale or a
  duplicate.
- `cd apps/web && bun test` remains red on the stale label counts (329 pass, 1
  fail); this is the observable evidence for AUD-01 and the reason AUD-09 is
  needed.
- The audit’s event counts were rechecked: 25 core events (`source_code < 19`)
  and 133 extended events; the risk fixture still has zero records for 156–158.
- `qr-governance check --checker execution-plans`, `doc-length`, `links`, and
  `check --all` are run after the plan and audit status updates.

## Implementation (2026-12-12)

The approved plan was executed in the task worktree on branch
`fix/whole-project-audit-remediation`.

- W1: the web label test now asserts the price-core labels instead of copying
  registry counts.
- W2: `tools/gate.sh` full mode runs the Bun check, unit suite, and build;
  `docs/workflows/change-scope.md` records the new full-mode requirement.
- W3: `FlatEventSeries` carries `extended_total`, `extended_by_type`, and
  `extended_by_source`; `summary.txt` labels the legacy count `core` and adds
  the extended column; `report.json` adds `core_total` and the extended block.
- W4: the price-core events 151–158 have a causal/deterministic test and an exact
  record test; the verification manifest and matrix cite them.
- W5: the momentum zero-cross contract requires both signs non-zero, with a
  boundary test.
- W6: the information ratio is unavailable when the period cannot be
  annualized; missing execution totals are optional and publish an unavailable
  reason.
- W7: the Monte Carlo dictionary and the strategy-input module doc match the
  code.

The final full gate passed: `tools/gate.sh` ran the Rust format, clippy,
workspace tests, rustdoc, governance checkers, and the Bun check, unit suite,
and build. The web unit suite reports 330 pass and 0 fail; the browser build
succeeds with the existing chunk-size warning. The Chromium end-to-end suite
reports 181 pass and 1 skipped.

Delivery: issue #1646, branch `fix/whole-project-audit-remediation`, and pull
request #1647. The work is split into eight commits: records, browser label
test, full gate, model report, price-core evidence, analytics, docs, and the
delivery record. CI runs `48935990479` and `48936561868` passed every job
(`plan_and_check`, `rust`, `web`, `web-e2e`, `web-cross-browser`, and the `Gate`
aggregator). PR #1647 merged as `d2120e4a`; issue #1646 closed and the board item
is `Done`. This closure record is the only follow-up change; the audit findings
move to `Fixed`, and the independent `Verified` pass stays with the human.

## Quant Validator pass (sequential, 2026-12-12)

The same agent performed the Quant Validator review sequentially; it is not an
independent review.

- Reproduced `cargo test -p quantrule-model --lib price_core` (2 passed) and
  `cargo test -p quantrule-model --test event_validation` (9 passed, 1 ignored).
- Read the new tests: they append a later bar and assert the earlier record is
  unchanged, repeat the detector, and assert the exact 151–158 fields.
- Confirmed the momentum zero-cross change is a registry/contract/test change;
  the event detector code is unchanged, so signal generation does not change.
- Confirmed the verification manifest cites the new tests for events 151–158 and
  that the risk events have a checked-in numeric lock.
- Residual limit: the review is sequential and shares the implementation
  context; the human remains the final authority.

## Learning

- The plan separates the test fix, the gate change, the report contract, the
  verification evidence, the momentum contract, the analytics fixes, and the
  docs into distinct sub-issues so an unrelated change is not mixed into one PR.
- The recommended momentum fix is a contract/docs correction (option B), not a
  model behavior change. If the human chooses option A, the plan stops and the
  Model Change workflow takes over with the Quant roles.
- The report fix is additive (an extended count/by-source block), which keeps
  the historical core counts stable and resolves the subtype-25 latent issue.
- No secrets, credentials, or local `secrets/` or `pki/` material were read.
