# Fresh Whole-Project Audit

- Date: 2026-12-30 (UTC)
- Tool: OpenCode (deepseek-v4.1-flash)
- Workflow: Audit Workflow (`docs/workflows/audit-workflow.md`), Stage 1 Audit
- Baseline: `9dd82ce413effdd15f3f209cd4ac6184ab0c8359`
- Status: Audit document is `Draft`; findings are `Open`

## Intent and boundary

Produce a completely new read-only audit of the whole repository at the baseline commit:
docs, README, AGENTS, contracts, tests, Rust crates, browser client, tooling, deploy, CI,
and containers. Prior audit documents under `docs/audits/` were deliberately not read or
used. No production code, tests, issues, PRs, or environment were modified. The only
files written were this log and `docs/audits/2026-12-30/fresh-whole-project-audit.md`.

Read-only exploration was split across delegated agent passes for engine crates, service
crates, web/tools/deploy, docs, and tests/governance. These were sequential/parallel
agent passes in the same session, not independent human review or independent model
judgments. The orchestrator checked the reported evidence against the tree and rejected
or narrowed unconfirmed/ambiguous claims (for example, no API-level bypass was found for
the backtest workspace `safe_key` observation, so it was recorded as an unconfirmed
limitation rather than a finding).

## Verification and evidence

Executed in the audit worktree:

- `git rev-parse HEAD` — `9dd82ce413effdd15f3f209cd4ac6184ab0c8359`.
- `cargo fmt --all -- --check` — passed.
- `bash -n tools/*.sh deploy/multi-host/*.sh deploy/v3/*.sh .github/scripts/*.sh` — no syntax errors.
- `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-governance -- check --all` — `governance check ok`.
- `target/gate/debug/qr-governance gate plan --files <path> --field mode` — reproduced `docs` classification for test-consumed docs paths.
- Temporary `/tmp/opencode/qr-model-contracts-repro*` copies with missing/corrupt registry files — `check --checker model-contracts` still exited 0 with `governance check ok`.
- `jq`/`rg`/`node`/`ls`/`test -e` queries confirmed 34 validation claims citing the weak event test, 17 event golden entries using inline expectations, 17 command-level error codes absent from chapter 12 troubleshooting, missing data-source links, and the exact source/path citations recorded in the audit document.

No full `cargo test`, clippy, rustdoc, Bun check/test/build/e2e, Composed tier, HA tier, Docker, or live service verification was performed by the Audit Agent. A delegated engine pass reported a scoped Rust test run with exit 0, but that is not presented as independent verification of the audit findings; the findings rely on the static evidence above.

## Remediation execution (human instruction `APPROVE PROCEED`)

- The audit was published and findings triaged/planned. The approved program plan
  `docs/execution-plans/2026-12-30/fresh-whole-project-audit.md` covers
  `AUD-2026-12-30-88`..`-118`; model findings `-86`/`-87` were deliberately kept in
  a separate `Proposed` model-change plan and no model behavior, golden fixture,
  registry, or edition was changed.
- Five read-only-audit/implementation passes edited non-overlapping workstreams:
  core Rust contracts/security/shell, governance/test evidence, browser client,
  documentation/contracts, and tooling/CI. The orchestrator reviewed the diffs,
  moved the new row-contract fixture outside the frozen model golden fixture
  directory to preserve the model golden lock, fixed clippy formatting/import
  warnings, and ran the verification suite. These sequential same-agent checks are
  not independent human review or independent model verification.
- Observed verification after integration:
  - `cargo fmt --all -- --check` — passed.
  - `CARGO_TARGET_DIR=$PWD/target/gate cargo test --workspace --no-fail-fast` — exit 0; no failed tests.
  - `CARGO_TARGET_DIR=$PWD/target/gate cargo clippy --workspace --all-targets -- -D warnings` — exit 0.
  - `CARGO_TARGET_DIR=$PWD/target/gate RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` — exit 0.
  - `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-governance -- check --all` — `governance check ok`.
  - `cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build` — svelte-check 0 errors/0 warnings; 397 tests passed; Vite build passed.
  - `bash -n` shell syntax checks; `tools/tooling-checks.sh` (project-sync, verify, secrets, release-contract self-tests, Compose checks) — `tooling checks ok`.
  - `tools/gate.sh` — `gate passed: full` with worktree-local `target/gate`.
- No commit, push, PR, merge, release, tag, board mutation, or cleanup was performed;
  those remain behind separate human authorization. Findings `-88`..`-118` are
  recorded as `Fixed` pending independent verification and human acceptance, not
  `Verified`. Model findings `-86`/`-87` were initially `Triaged`; after the later
  human `APPROVE PROCEED` for the separate model plan they were implemented in the
  same worktree under `fresh-whole-project-model.md` and recorded `Fixed` there with
  its own AI log, model validation record, and edition identity.

## CI follow-up (2026-12-31 UTC)

- PR #1864's first CI run failed `web-e2e` and `web-cross-browser` on
  `apps/web/e2e/strategy-stage.e2e.ts` ("a late explanation for the previous stage
  is dropped") because the new record-URL binding cleared `seen` before the hash
  route dropped the record id; the route effect could observe the old id and reopen
  the record being closed, racing the next Open click. `recordRoute.cleared` now
  keeps `seen` until the route drops the id, and `router.navigate` updates the
  current route synchronously with the hash write so a quick follow-up click cannot
  observe a stale record id.
- Re-ran locally: targeted strategy-stage test passed in Chromium and Firefox; full
  Chromium e2e 263 passed, 2 skipped; full Firefox e2e 243 passed, 22 skipped;
  `bun run check`, `bun test` (397 passed), and `bun run build` passed.

## Learning and corrections

- The audit document was initially Draft/Open; after planning and approved program
  remediation it is Published, with non-model findings `Fixed` after the final
  worktree checks and model findings `Fixed` under the separate model plan.
- Existing prior audits and their remediation claims were not consulted; findings
  were derived from the current tree only.
- The new row-contract fixture was initially placed under
  `crates/quantrule-model/tests/fixtures/`, which changed the model golden-lock
  digest without a model behavior change; it was moved outside that locked
  directory so the frozen model golden lock remains unchanged.
- Findings distinguish confirmed defects (reproducible file/line evidence) from
  unconfirmed observations in the limitations section. Model behavior findings
  remain gated on Quant roles and explicit human approval of a new edition.
