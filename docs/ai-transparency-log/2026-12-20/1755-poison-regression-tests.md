# AI Transparency Log — Poison-Lock Regression Tests — 2026-12-20

- Date: 2026-12-20 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash)
- Work item: issue #1755 (`fix/1755-poison-regression-tests`); follow-up to `AUD-2026-12-20-04` / #1751
- Status: Closed — PR #1756 merged; AUD-2026-12-20-04 Verified 2026-12-20

## 2026-12-20 — AUD-04 poison-lock regression guard

- **Intent and boundary:** Add unit regression tests for the poisoned-lock
  behavior fixed in PR #1754, covering the in-memory test doubles in
  `quantrule-runtime`, `quantrule-data-service`, and
  `quantrule-evidence-service`. Tests poison each test-double mutex via a
  caught panic and assert either recovery (`PoisonError::into_inner` accessors)
  or a typed `ClientError::InvalidResponse` result (Result-returning methods)
  without a panic. No production behavior or Clippy configuration changed.
- **Verification and evidence:** Added 12 poison tests across 11 modules
  (runtime: data client typed error, artifact/count/evidence/pack recovery,
  memory-client and model typed error + recovery, evidence typed claim error;
  data-service: artifact catalog and catalog recovery; evidence-service: run
  and stage store recovery). Focused
  `cargo test -p quantrule-runtime -p quantrule-data-service -p quantrule-evidence-service`
  passed with all new poison tests green and 0 failures. The worktree full gate
  passed via `tools/gate.sh`: `cargo fmt --all -- --check`, workspace clippy with
  warnings denied, workspace tests with no failures, rustdoc with warnings
  denied, governance `check --all` (`governance check ok`), and Bun checks
  (svelte-check 0 errors/warnings; 335 tests passed, 0 failed; production
  build).
- **Learning and rejected suggestions:** A fail-before check is direct: each
  test poisons the mutex before calling the accessor, so the pre-PR-#1754
  `.expect()` implementation panics and the test fails. Poison tests live in
  `#[cfg(test)] mod poison_tests` inside each owning module so they can poison
  private mutex fields without exposing test hooks in the public API.

## 2026-12-20 — Verification addendum

PR #1756 merged at `00ffbb17`. Independent re-verification confirmed all 12
tests pass (8 runtime, 2 data-service, 2 evidence-service) and corrected the
fail-before statement above: all 12 tests poison a mutex; 11 fail against the
pre-PR-#1754 `.expect()` implementation, while the supplemental
`a_poisoned_evidence_lock_returns_a_typed_claim_error` test
(`crates/quantrule-runtime/src/client/evidence.rs`) was already passing at
baseline because `MemoryEvidence::claim` mapped poison errors before #1754.
`AUD-2026-12-20-04` was marked `Verified` after this re-verification. PR #1756
and issue #1755 bodies carry dated correction notes for this nuance.
