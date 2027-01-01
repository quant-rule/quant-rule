# Whole-Project Audit — AI Transparency Log

- Date: 2026-12-31 (UTC)
- Work item: whole-project fresh audit (`docs/audits/2026-12-31/whole-project-audit.md`)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214), with parallel read-only specialist subagents in the same session

## Intent and boundary

- Ran a fresh read-only Audit Workflow pass over the whole repository (code, tests, README, docs, contracts, tooling, deployment, CI) at baseline `25ecfe7a`.
- Per the human instruction, old audit/assessment/refactor/report/execution-plan/transparency records were not consulted as evidence.
- No code, tests, issues, PRs, commits, or pushes were made. The only repository artifacts created are this log and the draft audit document.
- Specialist subagents were used for parallel read-only inspection of core engines, services/clients, docs, and web/tooling/deployment. Their findings were re-verified by the orchestrator against the current code and commands before inclusion; the review is sequential same-agent evidence, not independent review.

## Verification and evidence

- Read-only checks performed: `cargo fmt --all -- --check` (exit 0), `CARGO_BUILD_JOBS=4 tools/gate.sh` (exit 0; `gate passed: full` with 5,346 Rust tests passed, 0 failed, 70 ignored; governance check ok; clippy/rustdoc/web checks/tooling checks passed), `cargo run --quiet -p quantrule-governance -- check --all` (`governance check ok`), `bun test` 397 passed after an isolated-copy run, and Chromium e2e 263 passed / 2 skipped in an isolated copy.
- Source evidence for the findings is recorded as `file:line` references and reproducible `git`/`jq`/`cargo` commands in the audit document.
- Confirmed findings include release/changelog drift at v2.6.0, schema migration/rollback misstatement, shell deadline mismatches, gateway transfer-deadline gaps, model retest invalidation bug, stage owner disclosure, unbounded evidence artifact buffering, false verification-evidence citations, HA topology/DR/observability/deployment defects, and documentation/config drift.
- Candidate items that were tested and rejected/downgraded: the internal ELPM conservation invariant means the ELPM denominator bug is masked in the normal model pipeline (kept as Minor because the public API and contract still disagree); the `sha256_hex` naming issue is a naming defect rather than a security boundary; the shared local-stack password is explicitly documented accepted risk and was not treated as a new defect; a few event-gating/measured-move/timestamp-precedence hypotheses were left as hypotheses because the contract wording is ambiguous and not proven to be a defect.

## Learning

- Release records must be checked against the actual tag-to-tag Git delta, not only the prose of the release note; the v2.6.0 note and changelog missed the intervening main-branch migrations/deploy changes.
- Evidence-class checkers that validate test names exist do not prove the cited test exercises the target indicator/event; family-scope citations need reachability checks or row-level tests.
- Newly added model families (ELPM/panel/session) can escape generic property/edge fixtures, and pure public helpers need side-specific/boundary tests independent of upstream invariants.
- Some verification tooling can fail open (observability fallback, readiness count checks, parity test calling its own client) and needs negative tests against invalid fixtures.
- The isolated worktree preserves the main checkout; the task branch/worktree remain for the human review gate and were not cleaned up because the audit is not merged/accepted.
