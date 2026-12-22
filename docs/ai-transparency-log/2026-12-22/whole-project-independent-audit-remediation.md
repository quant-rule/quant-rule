# AI transparency log — whole-project independent audit remediation

- Date: 2026-12-22 (UTC)
- Tool: OpenCode AI coding agent (DeepSeek V4.1 Flash 1214, opencode-go provider)
- Work item: `docs/execution-plans/2026-12-22/whole-project-independent-audit-remediation.md`
- Audit record: `docs/audits/2026-12-21/whole-project-independent-audit.md`

## Intent and boundary

The human approved proceeding after the independent read-only audit and then
approved the remediation plan with `aproved proceed`. The work implements the
ten findings in the audit record without changing any trading hypothesis, model
formula, strategy rule, data version, release, deployment, or unrelated
behavior. The human approved committing the reviewed changes on 2026-12-22 in
the existing audit worktree `quant-rule--whole-project-audit` on
`docs/whole-project-audit` after being shown that the workstreams share
contract files and were not split into per-workstream branches. Later human
gates approved pushing and opening PR #1813, merging it, clean-up, and updating
the closure records. The remediation commit is `4e3b1534`, the help visual
baseline refresh is `4f1c30d0`, and PR #1813 merged into `main` as `e644c683`.
The worktree was removed and its local/remote branches were deleted after
`qr-governance worktree check` reported clean. No release tag or deployment was
performed and no new dependency, architecture boundary, or schema change beyond
the baseline seed migration was introduced.

## Proposed work versus implemented work

Implemented from the approved plan:

- `AUD-2026-12-21-01`, `AUD-2026-12-21-02`, `AUD-2026-12-21-08`: accepted
  model-tier research decisions derive and persist one exact `model_version`,
  rejecting missing, multi-model, non-model, and malformed identities; the
  Postgres decision insert writes `model_version`; migration 44 seeds
  `MODEL-2026-12-15-01` (`model:price-core@2026-12-13`, accepted 2026-12-15) for
  the default profile with `ON CONFLICT DO NOTHING`; the migration ledger
  manifest pins its checksum; shell `baseline list/show` and generated command
  contract/help fixtures/docs expose `model_version`.
- `AUD-2026-12-21-03`, `AUD-2026-12-21-09`: `order_count` emits derived
  `fill_count + rejection_count` with order-count observations; the metric
  contract, generated TypeScript contract, and dictionary document
  `loss_count = count(net_pnl < 0)` and `order_count = fill_count + rejection_count`;
  tests cover rejections and break-even trades.
- `AUD-2026-12-21-04`: `/auth/verify` separates code and link limiter keys
  (normalized email vs token hash, 10/min per key), uses separate replica-global
  ceilings with the link ceiling ten times the code ceiling, retains the store's
  five-attempt code cap, and prunes expired limiter keys. Tests cover 60
  rotating invalid link tokens followed by a valid link sign-in, a per-token
  cap, and existing code caps.
- `AUD-2026-12-21-05`, `AUD-2026-12-21-10`: simulation `event_rows` uses
  `entry_index - 1` for multi-bar confirmation bars; `best_cell` preserves
  table order for equal-mean ties; pass/fail `close_back` and tie tests added.
- `AUD-2026-12-21-06`, `AUD-2026-12-21-07`: ELPM `compute_with_activity`
  returns bars-aligned `InvalidPressure` unavailable output on length mismatch;
  bracket entry validates/prepares the triggered fill before OCO cancellation,
  retains only the live opposite leg after a rejected trigger with remaining
  validity, and expires it when the window ends. Bracket state tracks each leg
  independently so already rejected order ids are not emitted again.

Git closure completed after the implementation log: PR #1813 CI checks all
passed (`plan_and_check`, `rust`, `web`, `web-e2e`, `web-cross-browser`, `Gate`);
the help visual baseline follow-up fixed the one screenshot mismatch (Chromium
E2E locally 187 passed, 1 skipped); PR #1813 merged at `e644c683`; cleanup
removed the task worktree and local/remote branches. No issue or board item
existed, no separate fix branches per workstream were created, and no release
tag or deployment was performed. Post-merge closure records moved all ten audit
findings to `Verified` through a disclosed sequential same-agent Improvement
Verifier pass, not an independent verifier.

## Verification and evidence

- `cargo fmt --all -- --check`: passed.
- `cargo run --quiet -p quantrule-governance -- contract check`: `contract ok:
  104 commands, 158 views, 50 errors` after regeneration.
- `cargo run --quiet -p quantrule-governance -- check --all`: `governance check
  ok`.
- `cargo test -p quantrule-evidence-service -p quantrule-shell -p
  quantrule-research -p quantrule-simulation -p quantrule-gateway -p
  quantrule-model -p quantrule-backtest`: passed (including new evidence
  acceptance/v12 tests, 76 research unit tests, 94 simulation unit tests, 27
  gateway account tests, 643 model unit tests, 252 backtest unit tests).
- `cargo test -p quantrule-runtime --test migration_contract`: 5 passed after
  pinning migration 44 in `deploy/postgres/migration-ledger.json`.
- `tools/gate.sh`: `gate passed: full with CARGO_TARGET_DIR=.../target/gate`;
  workspace clippy/doc/fmt/contract/help/documentation/governance checks passed;
  svelte-check 0 errors and 0 warnings; browser 351 tests passed; simulation
  `port_parity` 6 passed.
- PR #1813 remote CI: `plan_and_check`, `rust`, `web`, `web-e2e`,
  `web-cross-browser`, and `Gate` all passed; local Chromium E2E passed 187
  tests with 1 skipped after refreshing the help visual snapshots.
- Post-merge cleanup: generated ignored directories removed, `qr-governance
  worktree check` returned `status: clean`, then the worktree and local/remote
  `docs/whole-project-audit` branch were removed; `main` clean at `e644c683`.
- Postgres-only tests (including the updated Postgres research-ledger
  conformance and migration idempotency path) are compiled but ignored without
  `QR_TEST_DATABASE_URL`; no live database or Compose stack was run. This is a
  residual verification limitation, not observed passing evidence.

## Role passes and limitations

Quant Researcher/Quant Developer semantics for baseline, research metric,
simulation, ELPM, and bracket changes; Security and Privacy Reviewer for the
auth limiter; Quant Validator for simulation/model/backtest behavior; Code
Reviewer for the full diff; and Improvement Verifier for post-merge closure
records were performed as **sequential same-agent passes**. They were not
independent agents or independent model judgments. The human reviewed and
authorized the commit, push, PR, merge, cleanup, and closure records.

## Learning

- Keeping the evidence decision route's exact-owner check strict (reject
  multi-model acceptance instead of inventing a per-model baseline fan-out)
  preserved the one-row/one-identity contract and avoided a new product
  contract.
- Keying link verification by token hash alone still left the shared global
  cap as a readily reachable lockout at 60 requests/min; splitting code/link
  global buckets and raising only the link ceiling preserved bounded work while
  making the audit's 10-request lockout impossible and the 60-request regression
  pass.
- On a rejected bracket trigger, an order id is terminal; the opposite leg must
  remain live for its remaining validity while the rejected leg is not emitted
  again, requiring per-leg liveness rather than simply restoring the old
  two-leg bracket.
