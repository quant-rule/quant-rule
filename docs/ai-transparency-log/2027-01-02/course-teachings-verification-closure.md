# AI Transparency Log — Course Teachings Verification Closure

- Date: 2027-01-02 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Work item: close the 14 verification gaps in the course-teachings integration
- Plan: [`docs/execution-plans/2027-01-02/course-teachings-verification-closure.md`](../../execution-plans/2027-01-02/course-teachings-verification-closure.md)
- Claim type: Behaviour Claim

## Task contract

- Outcome: every gap G1–G14 from the verification report is closed or explicitly
  recorded as a human-approved limit, with executable evidence and corrected
  records, without changing the deterministic signal path or product contracts.
- Context: baseline `main da5eb021` (`v2.7.0-13-gda5eb021`); full gate passed
  (5,470 passed, 70 ignored, 404 Bun); governance check ok; inventory exact at
  5,540 Rust / 70 ignored / 404 Bun / 250 e2e / 13 PDFs.
- Boundary: docs, tests, templates, evaluation-only `quantrule-research`, and
  test/checker support in `quantrule-governance`; no model/strategy/execution/
  portfolio/signal/API/schema/dependency change; no release tag.
- Permissions and tools: local reads/builds/tests in the dedicated worktree;
  no secrets; branch/commits/PR under human instruction `aprove proceed`; tag
  remains separately gated.
- Evidence and oracle: repository contracts, production constants, independent
  arithmetic references, governance/tooling checks, full gate, inventory/PDF
  reconciliation.
- Approach: spec-driven incremental closure by work package with independent
  regression tests and exact evidence reconciliation.

## Intent and boundary

The human approved the verification closure plan after the verification report
identified G1–G14. The work corrects stale documentation, evaluation-only code,
test coverage, templates, and records; it does not alter product model or
strategy behavior.

## Work performed

Implemented in the task worktree:

- W0: added this closure plan and matching AI log; corrected the prior final
  closure record status and linked the closure.
- W1: aligned auth attempt documentation with production `MAX_LOGIN_ATTEMPTS`.
- W2: made bootstrap intervals order-invariant and fixed pre-registration
  checker fail-closed/seed handling.
- W3: added 4-worker scale coverage and deterministic calibration evidence.
- W4: corrected failure-matrix test reference and method-level route matrix.
- W5: added operational-boundary test and governance/review template updates.
- W6: added hardening evidence/limits and SBOM-diff release procedure.
- W7: strengthened compatibility fixtures and architecture build-dep parser.
- W8: refreshed inventory, course sources/PDFs, changelog, and indexes.
- W9: ran targeted/full verification and recorded observed evidence.

## Verification and evidence

Observed in the task worktree:

- `cargo fmt --all -- --check`: clean; `cargo clippy --workspace --all-targets -- -D warnings` clean inside full gate.
- Research/governance: `quantrule-research` evaluation 12 tests + golden 2 pass; `quantrule-governance` 561 unit tests, `security_hardening` 8 tests, `architecture_fitness` 2 tests, `gate` 6, `release_workflow` 18 pass.
- Gateway/API/model/backtest: `authz_matrix` 5 tests pass (including new public/account method negatives); `quantrule-service-api` compatibility 5 pass; model-service bundle unit/integration tests pass; backtest worker scale tests including 4-worker case pass.
- `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.
- `cargo run -q -p quantrule-governance -- contract check`: `contract ok: 111 commands, 161 views, 51 errors` (unchanged contract).
- `bash tools/test_release_contract.sh` and `bash tools/tooling-checks.sh`: ok.
- Web: `bun run check` 0 errors/0 warnings; `bun test` 404 pass, 0 fail; `bun run build` pass.
- Inventory: 5,551 Rust test names / 70 ignored exact extraction; 404 Bun; 250 e2e titles.
- Course PDFs: `tools/course/build_pdfs.sh` rebuilt 13 PDFs; `pdfinfo` page counts match (security self-check 6); `pdftotext` confirms 5,551/70/404/250 counts.
- `tools/gate.sh`: `gate passed: full`; 5,481 passed, 0 failed, 70 ignored; Bun 404 pass; governance/tooling ok.
- Final diff: no model/strategy/execution/portfolio/API/schema/dependency production change; no tag created.

## Review evidence

- Reviewer / decision: sequential same-agent review pass — approve within accepted limits; human review remains the review gate.
- Independent oracle / contract checked: production `MAX_LOGIN_ATTEMPTS = 5`, independent bootstrap reference/golden fixture, governance checkers, full gate, inventory/PDF reconciliation.
- Bias and limitation check: prior Pass claims were rechecked against current source; sequential review is disclosed as not independent.
- Follow-up / residual owner: D5/D6 residual risk owner remains the human release owner; `v2.8.0` remains untagged until human release approval.

## Risk and residual control

| Risk | Control | Effort | Residual risk | Owner | Review point |
|---|---|---|---|---|---|
| Evaluation bootstrap golden changes | Order-invariant implementation + golden/order tests; boundary test green | Medium | No hosted/strategic decision impact | Quant Researcher / Test Engineer | W2 |
| Method-level route map maintenance | Explicit public/account map + seeded negative test; cross-user matrix covers profile methods | Medium | New method requires classification | Security Reviewer | W4 |
| Calibration scope | Controlled fixture counts only; no latency/hosted claim | Medium | No production calibration claim | Release verifier | W3 |
| Course evidence drift | Regenerate inventory/PDFs after all tests; exact reconciliation | Low | Docker needed for PDF build | Release verifier | W8 |
| Tag before approval | No tag in closure; release remains human-gated | Low | Release deferred | Human release owner | W9 |

## Rejected or corrected

The verification pass rejected earlier claims of complete implementation:
three-attempt docs, order-dependent bootstrap, missing 4-worker coverage, stale
failure-matrix test reference, unbacked operational test claim, path-only route
classification, missing governance docs/templates, missing measured calibration,
hardening coverage gaps, weak compatibility assertions, pre-registration
fail-open/seed bug, build-dependency parser blind spot, and record/course drift.

## Limits

Single-agent sequential role passes are disclosed, not independent review;
composed/multi-host/HA tiers and hosted production traffic are not claimed;
D5/D6 remain approved residual deferrals; `v2.8.0` is not tagged by this plan.

## Learning

Verification must validate production constants, executable evidence, and
document claims against each other, not only file presence or a green gate.
