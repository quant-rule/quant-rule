# AI Transparency Log — Poison-Lock Regression Tests — 2026-12-20

- Date: 2026-12-20 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash)
- Work item: issue #1755 (`fix/1755-poison-regression-tests`); follow-up to `AUD-2026-12-20-04` / #1751
- Status: In Progress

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
