# AI Transparency Log — Whole-Project Audit Remediation — 2026-12-20

- Date: 2026-12-20 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash)
- Work item: `docs/execution-plans/2026-12-20/whole-project-audit-remediation.md`
- Baseline: `44083428` (`440834289d5aed4d890526162e9e85be5251e27b`)
- Status: In Review

## 2026-12-20 — Whole-project audit and remediation planning

- **Intent and boundary:** Produce a read-only whole-project audit of the current
  `main` baseline and draft the remediation execution plan. No code, tests,
  issues, PRs, or Git history were modified. Earlier audit/refactor records were
  not used as evidence; findings came from current-tree inspection and current
  commands. Created the draft audit record and Proposed plan only.
- **Verification and evidence:** Ran `cargo fmt --all -- --check` (exit 0);
  `CARGO_TARGET_DIR="$PWD/target/audit" cargo run --quiet -p quantrule-governance
  -- check --all` at baseline (`governance check ok`); `cargo clippy --workspace
  --all-targets` (exit 0, no warnings); and `cargo test --workspace
  --no-fail-fast` (all suites `ok`, 4689 passed, 0 failed, 55 ignored). Confirmed
  findings by code reference: simulation entry constants and fixtures still pin
  `model:price-core@2026-12-12`/`2026-12-12.2` while current bundle output and
  docs use `model:price-core@2026-12-13`/`2026-12-17.2`; README link to the
  retired 2026-12-12 contract; public `ClaimCompositeConfig::new_with_lookup`
  duplicate lookup `.expect`; 39 library test-double lock `.expect` sites found
  with strict Clippy (`expect_used`/`unwrap_used`). `deploy/v3/evidence` was
  unreadable (mode 700), so its contents remain unexamined.
- **Learning and rejected suggestions:** Left candidate observations out of the
  findings where code inspection showed availability guards or no reachable
  defect; did not modify old dated model contracts or historical records. Did
  not begin implementation despite the human's proceed instruction because the
  repository execution-plan gate requires human approval of the Proposed plan
  (and all Git operations remain separately gated). No implementation or test
  result is claimed as verified beyond the baseline checks above.

## 2026-12-20 — WP1 (#1749) implementation

- **Intent and boundary:** Implement the approved WP1 remediation for
  `AUD-2026-12-20-01` and `AUD-2026-12-20-02` in worktree
  `quant-rule--1749-simulation-model-identity` on branch
  `fix/1749-simulation-model-identity`: align simulation entry constants,
  fixtures, tests, workflow/template, and README link to the current
  `model:price-core@2026-12-13` / `2026-12-17.2` contract. No model, strategy,
  execution, or portfolio behavior was changed; no historical dated contract
  was rewritten.
- **Verification and evidence:** Focused simulation tests passed (35 unit,
  5 memory concurrency, 2 health, 17 simulation, 1 actions, 7 chart/meta,
  5 exit-lab, and 6 identity tests; 8 Postgres concurrency tests remained
  ignored as requiring `QR_TEST_DATABASE_URL`). The identity suite includes
  `a_legacy_identity_is_refused` and `the_run_detail_names_the_bundle_identity`
  covering the current identity. The worktree full gate passed:
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --
  -D warnings`, workspace tests with no failures, rustdoc with warnings denied,
  governance `check --all` (`governance check ok`), and Bun web checks
  (svelte-check 0 errors/warnings; 335 tests passed, 0 failed; production build).
- **Learning and rejected suggestions:** The stale fixtures were the reason the
  old identity tests passed; updated the test data itself to the current values
  and added an explicit legacy rejection test instead of only changing the
  constants. Kept `quantrule-model-service`/`quantrule-app` test example strings
  out of scope because they are arbitrary fixture values rather than the
  simulation entry contract; no dependency was added to import the model
  registry in simulation-service.
- **Delivery record:** Commit `9c7d8ef1` recorded the approved plan, audit, and
  log; commit `04e6442f` contains the WP1 fix; branch
  `fix/1749-simulation-model-identity` was pushed and PR #1752 was opened with
  `Closes #1749`. PR checks are green and issue #1749 is In Review; human
  review/merge and independent verification remain pending.
- **Remediation PR set:** WP2 PR #1753 (`AUD-03`, Option B explicit
  `ClaimUnregistered` error plus stateful-lookup regression test) and WP3
  PR #1754 (`AUD-04`, explicit lock-poison handling across the three library
  test-double crates) are open with green CI and issues #1750/#1751 In Review;
  their separate issue AI logs record the observed verification. The plan is
  In Review at commit `dc7b6858` plus this record update; no finding is claimed
  `Fixed` or `Verified` before merge and independent verification, and cleanup
  awaits human acceptance.
