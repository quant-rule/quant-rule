# AI Transparency Log — Library Lock Poisoning Remediation — 2026-12-20

- Date: 2026-12-20 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash)
- Work item: issue #1751 (`fix/1751-library-lock-poisoning`); parent plan `docs/execution-plans/2026-12-20/whole-project-audit-remediation.md` on branch `fix/1749-simulation-model-identity`
- Status: In Progress

## 2026-12-20 — WP3 (#1751) implementation

- **Intent and boundary:** Fix `AUD-2026-12-20-04` in worktree
  `quant-rule--1751-library-lock-poisoning`: remove the 39 banned `.expect()`
  calls in the in-memory runtime, data-service, and evidence-service library
  clients/stores. Infallible test-double accessors recover the guard with
  `PoisonError::into_inner`; Result-returning methods map poisoning to an
  explicit `ClientError`/internal error instead of panicking. No production
  database, network, model, strategy, execution, or portfolio behavior changed.
- **Verification and evidence:** Strict Clippy passed for the three library
  crates:
  `cargo clippy -p quantrule-runtime -p quantrule-data-service -p quantrule-evidence-service --lib --no-deps -- -D clippy::expect_used -D clippy::unwrap_used`
  (exit 0; this command failed before the fix with 34 runtime, 3 data-service,
  and 2 evidence-service `expect_used` errors). The worktree full gate passed
  via `tools/gate.sh`: `cargo fmt --all -- --check`, workspace clippy with
  warnings denied, workspace tests with no failures, rustdoc with warnings
  denied, governance `check --all` (`governance check ok`), and Bun checks
  (svelte-check 0 errors/warnings; 335 tests passed, 0 failed; production
  build).
- **Learning and rejected suggestions:** Chose explicit poison handling over a
  clippy allow or narrowing the lint because the audit finding is a library
  error-contract violation. Kept infallible test-double accessor signatures
  stable to avoid expanding public API changes, and used error mapping for
  Result-returning trait methods. Non-test build scripts and binary-crate sites
  outside this finding's library scope were left unchanged.
