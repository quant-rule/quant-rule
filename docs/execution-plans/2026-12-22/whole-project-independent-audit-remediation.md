# Whole-Project Independent Audit Remediation

- Status: Verified
- Date: 2026-12-22 (UTC)
- Issue: none assigned; audit record `docs/audits/2026-12-21/whole-project-independent-audit.md`
- Claim type: Behaviour Claim
- Owner: Orchestrator / Planner
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) remediation + [Execution Plan](../../workflows/execution-plan.md)

## Intent

Repair the ten `Open` findings in `docs/audits/2026-12-21/whole-project-independent-audit.md`
without changing any trading hypothesis or expanding the audit scope. The
remediation restores the documented research-baseline workflow, corrects
analytics and simulation outputs, closes an unauthenticated gateway sign-in
lockout, and aligns CLI and metric documentation with their contracts.

## Current state

- Baseline commit: `main` at `74b64d8a`; the remediation was committed in the
  audit worktree `quant-rule--whole-project-audit` on `docs/whole-project-audit`,
  pushed, and merged into `main` as PR #1813 (merge commit `e644c683`). The
  post-merge cleanup cleared generated ignored build directories, passed
  `qr-governance worktree check`, removed that worktree, and deleted its local
  and remote branches. Closure records are updated on a docs-only follow-up
  branch; no release or deployment was performed.
- Findings:
  - `AUD-2026-12-21-01`: accepted improvement baselines set `model_version: None`
    and the Postgres decision insert omits `model_version`.
  - `AUD-2026-12-21-02`: fresh evidence ledger has no seeded
    `MODEL-2026-12-15-01` row; `current_baseline` filters pre-2026-12-12 rows.
  - `AUD-2026-12-21-03`: `order_count` emits `fill_count` instead of
    `fill_count + rejection_count`.
  - `AUD-2026-12-21-04`: `/auth/verify` uses shared `verify:unknown` limiter key
    for link-token sign-ins.
  - `AUD-2026-12-21-05`: simulation `event_rows` always takes `index + 1` as
    `confirmation_bar` regardless of `confirmation_bars`.
  - `AUD-2026-12-21-06`: ELPM `compute_with_activity` iterates `activity`
    instead of `bars`, so length mismatches truncate or extend output.
  - `AUD-2026-12-21-07`: bracket entry emits `OcoCancelled` for the opposite leg
    before the triggered leg is validated/filled.
  - `AUD-2026-12-21-08`: shell baseline output and command contract omit
    `model_version`.
  - `AUD-2026-12-21-09`: metric dictionary says `loss_count` is
    `count(net_pnl <= 0)` while code counts `< 0`.
  - `AUD-2026-12-21-10`: simulation `best_cell` breaks equal-mean ties by larger
    `n` while its doc says table order is preserved.
- Targeted package tests, contract regeneration/check, formatting/clippy/doc,
  `qr-governance check --all`, and `tools/gate.sh` passed (observed results in
  the verification table); Postgres-only suites remain ignored without
  `QR_TEST_DATABASE_URL`. PR #1813 CI checks all passed, including `rust`,
  `web`, `web-e2e`, `web-cross-browser`, and `Gate`; local Chromium E2E passed
  187 tests with 1 skipped after refreshing the help visual baseline.

## Scope

Included:

- Workstream 1 (`AUD-01`, `AUD-02`, `AUD-08`): persist and expose the exact model
  identity on accepted model baselines, seed the documented current model
  baseline in the evidence ledger, and include `model_version` in baseline CLI
  output/contracts.
- Workstream 2 (`AUD-03`, `AUD-09`): correct `order_count` emission and update
  the metric dictionary/generated contract; correct the `loss_count` formula.
- Workstream 3 (`AUD-04`): fix `/auth/verify` limiter keying so invalid
  link-token attempts cannot block legitimate link sign-ins.
- Workstream 4 (`AUD-05`, `AUD-10`): correct simulation confirmation-bar
  selection and `best_cell` tie ordering.
- Workstream 5 (`AUD-06`, `AUD-07`): make ELPM mismatch fail closed, and fix
  bracket-entry OCO cancellation ordering.
- Tests, docs, CHANGELOG entries, AI transparency log updates, and gate runs
  required by `AGENTS.md`.
- One logical fix branch/worktree per workstream after plan approval, subject
  to the commit gate; the human approved committing the reviewed changes in the
  existing audit worktree after being shown that the workstreams share contract
  files and were not split into per-workstream branches. No unrelated refactor
  or behavior change is included.

Excluded:

- Any change to strategy hypotheses, model formulas, execution policy beyond
  the bracket OCO ordering defect, data versions, portfolio policy, release tag,
  deployment, board cleanup of existing items, or historical audit/remediation
  records.
- Adding issue numbers or claiming human approval for work not described here.

## Assumptions and uncertainty

- The human instruction `aproved proceed` (2026-12-22) approved this remediation
  plan. Commit, push, PR, merge, release, and destructive Git operations remain
  separately gated under `AGENTS.md` sections 9 and 14; none has been performed.
- The exact model identity recorded in the `MODEL-2026-12-15-01` acceptance
  record was read as `model:price-core@2026-12-13`, accepted 2026-12-15.
- For multi-model runs, one baseline row owns one exact model identity; the
  implemented decision (D1) rejects an accepted model-tier baseline unless the
  linked run carries exactly one valid model identity. No per-model baseline
  splitting was added; that would be a contract expansion.
- The auth limiter fix uses the existing `AttemptLimiter` seams: code attempts
  are keyed by normalized email, link attempts by the SHA-256 token hash, both
  subject to the replica-global cap; expired keys are pruned. No new dependency
  or trust boundary was added.
- `AUD-07` changes execution behavior only for bracket entries whose validity
  window exceeds one bar or whose triggered leg is rejected; the existing
  compression strategy's one-bar restriction remains unchanged.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Baseline identity (`AUD-01`, `AUD-02`): derive one exact model identity per accepted model baseline from the linked run; reject missing/multi-model/invalid identities; seed `MODEL-2026-12-15-01` via idempotent migration with exact identity `model:price-core@2026-12-13`, accepted 2026-12-15. | Multi-model or invalid-owner acceptance is refused (`research.conflict`); fresh deployments resolve the documented baseline. | Approved 2026-12-22 |
| D2 | Baseline CLI (`AUD-08`): add `model_version` to text list/detail outputs, generated command contract, and manual. | CLI parity with `BaselineRecord`; additive output change. | Approved 2026-12-22 |
| D3 | Metric contract (`AUD-03`, `AUD-09`): emit `fill_count + rejection_count` for `order_count` as `derived` with order-count observations; document `< 0` for `loss_count`; regenerate client contract artifacts. | Analytics values change where rejections or break-even trades exist; consumers see corrected formula. | Approved 2026-12-22 |
| D4 | Auth limiter (`AUD-04`): key code attempts by normalized email and link-token attempts by token hash (10/min per key), use separate replica-global caps (link cap ten times the code cap), keep the per-code store cap, and prune expired limiter keys. | No shared `verify:unknown` lockout key; gateway tests cover valid-after-60-invalid and per-token caps. | Approved 2026-12-22 |
| D5 | Edge behavior (`AUD-05`, `AUD-06`, `AUD-07`, `AUD-10`): use pre-entry bar for `confirmation_bar`, fail ELPM mismatch closed with bars-aligned `InvalidPressure` unavailable outputs, validate triggered leg before OCO cancellation and keep the opposite leg live for remaining validity, and preserve documented table-order ties. | Simulation/execution/model edge outputs change only in the defective cases; port-parity fixtures remain green. | Approved 2026-12-22 |

## Acceptance criteria

- [x] `AUD-01`: accepted model-tier research decisions persist a non-null exact
  model identity through both memory and Postgres paths; v12 strategy
  submission accepts the accepted baseline.
- [x] `AUD-02`: a fresh migrated evidence ledger returns
  `MODEL-2026-12-15-01` from `GET /research/baselines/model` with its accepted
  date and model identity; migration is idempotent.
- [x] `AUD-03`: `order_count == fill_count + rejection_count` in analysis output,
  with `fill_rate` unchanged; contract, generated client, and dictionary updated.
- [x] `AUD-04`: invalid link-token attempts from one caller do not block a valid
  link-token sign-in (or only limit the offending caller/source); code attempts
  remain capped.
- [x] `AUD-05`: `confirmation_bars > 1` `close_back` tests use the last closed
  bar before entry; default and PORT-001 behavior unchanged.
- [x] `AUD-06`: shorter/longer activity slices return output aligned to bars with
  unavailable entries, no panic.
- [x] `AUD-07`: rejected triggered bracket leg does not cancel a live opposite
  leg; first successful fill still cancels the opposite leg.
- [x] `AUD-08`: `baseline list/show` text output and docs expose
  `model_version`.
- [x] `AUD-09`: dictionary formula matches `loss_count` behavior and break-even
  classification is tested.
- [x] `AUD-10`: equal-mean tie test asserts the documented deterministic choice;
  port parity remains green.
- [x] `cargo fmt --all -- --check`, workspace clippy, tests, docs, governance
  checkers, and affected browser checks pass through `tools/gate.sh` or scoped
  gate commands in each worktree.
- [ ] CHANGELOG and AI transparency log updated; findings moved to `Fixed` after
  merge, then independently verified; worktrees/branches removed after merge.

## Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| 0 | Verify findings against current code; record plan `Proposed`; await plan approval. | Planner | audit record | this plan | Proposed plan | Human plan approval |
| 1 | Baseline identity/seed/CLI: derive and persist `model_version`, seed `MODEL-2026-12-15-01`, add CLI field and contract/docs/tests. | Implementation (Quant Developer for baseline semantics) | Phase 0 | `crates/quantrule-evidence-service/src/routes/research/decision.rs`, `research/ledger/postgres/decide.rs`, migrations, `routes/research/mod.rs`, `crates/quantrule-shell/src/output/research.rs`, `docs/architecture/command-surface.md`, `docs/manual/09-command-reference.md`, tests | Fix branch/PR 1 | `cargo test -p quantrule-evidence-service -p quantrule-shell`, governance checks |
| 2 | Analytics/contracts: correct `order_count`, `loss_count` formula, regenerate contract artifacts. | Implementation (Quant Developer for evaluation semantics) | Phase 0 | `crates/quantrule-research/src/analysis/metrics_cost_statistics.rs`, `metrics_trade_return.rs`, `contracts/client-surface.json`, `apps/web/src/lib/generated/contract.ts`, `docs/manual/21-metric-dictionary.md`, tests | Fix branch/PR 2 | `cargo test -p quantrule-research`, `cargo run --quiet -p quantrule-governance -- contract check`, governance checks |
| 3 | Auth limiter: split code/link verification bounds and add per-token/store cap or safe source key. | Implementation + Security and Privacy Reviewer (sequential evidence pass) | Phase 0 | `crates/quantrule-gateway/src/auth/routes.rs`, `limiter.rs`, auth store/adapters if needed, gateway tests | Fix branch/PR 3 | `cargo test -p quantrule-gateway`, security test review |
| 4 | Simulation fixes: confirmation-bar selection and `best_cell` tie rule. | Quant Developer (simulation); Quant Validator sequential pass | Phase 0 | `crates/quantrule-simulation/src/check.rs`, `meta.rs`, tests, port-parity expectations | Fix branch/PR 4 | `cargo test -p quantrule-simulation`, port-parity test |
| 5 | ELPM and bracket fixes: fail-closed length mismatch and OCO cancellation ordering. | Quant Developer (model/backtest); Quant Validator sequential pass | Phase 0 | `crates/quantrule-model/src/elpm.rs`, `crates/quantrule-backtest/src/execution/engine/bracket_entry.rs`, tests | Fix branch/PR 5 | `cargo test -p quantrule-model -p quantrule-backtest` |
| 6 | Integration gate, records, and closure: update CHANGELOG/AI logs, run full gate, verify every finding, clean up merged worktrees/branches. | Implementer + Reviewer + Improvement Verifier (sequential disclosed pass where independent agents unavailable) | Phases 1-5 | `CHANGELOG.md`, AI logs, audit record statuses, plan verification table | Merged PRs and cleanup record | `tools/gate.sh` / scoped gates; `qr-governance worktree check` |

### Finding traceability

Issue and PR references are not invented; none is assigned yet, so the plan
itself and its verification rows are the traceability links until the human
authorizes commits/PRs.

| Finding | Phase | Regression guard | Verification row |
|---|---|---|---|
| `AUD-2026-12-21-01` | 1 | Accepted model decision exposes `model_version`; multi-model/invalid-owner acceptance refused; v12 single-model run accepted | V1 |
| `AUD-2026-12-21-02` | 1 | Fresh memory ledger exposes seeded `MODEL-2026-12-15-01` with identity/date; migration 44 registered and conflict-tolerant | V2 |
| `AUD-2026-12-21-03` | 2 | `order_count` = fills + rejections, `fill_rate` unchanged, contract regenerated | V4 |
| `AUD-2026-12-21-04` | 3 | Invalid link burst cannot block valid link sign-in; per-token cap and existing code cap remain | V5 |
| `AUD-2026-12-21-05` | 4 | `confirmation_bars = 2` pass/fail `close_back` uses pre-entry bar | V6 |
| `AUD-2026-12-21-06` | 5 | Shorter/longer activity slices return bars-aligned unavailable output | V7 |
| `AUD-2026-12-21-07` | 5 | Rejected first trigger leaves opposite leg live; later opposite fill succeeds; successful fill cancels opposite | V7 |
| `AUD-2026-12-21-08` | 1 | Shell list/detail tests and generated contract/help fixtures expose `model_version` | V3 |
| `AUD-2026-12-21-09` | 2 | Break-even trade is neither win nor loss; dictionary/contract formula `< 0` | V4 |
| `AUD-2026-12-21-10` | 4 | Equal-mean tie with different `n` preserves table order; simulation/port-parity tests pass | V6 |

## Verification

| Check | Command | Expected |
|---|---|---|
| Warning-free formatting | `cargo fmt --all -- --check` | Pass |
| Workspace lints | `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| Evidence/shell baseline tests | `cargo test -p quantrule-evidence-service -p quantrule-shell` | Pass, including new acceptance/seed/CLI tests |
| Analytics tests | `cargo test -p quantrule-research` | Pass, including rejection-count and zero-PnL tests |
| Contract generation/check | `cargo run --quiet -p quantrule-governance -- contract check` | Pass after regeneration |
| Gateway auth tests | `cargo test -p quantrule-gateway` | Pass, including lockout-resistance and code-attempt caps |
| Simulation tests | `cargo test -p quantrule-simulation` | Pass, including confirmation-bar and tie tests; PORT-001 unchanged |
| Model/backtest tests | `cargo test -p quantrule-model -p quantrule-backtest` | Pass, including ELPM mismatch and bracket OCO tests |
| Full gate | `tools/gate.sh` | Pass |
| Cleanup | `qr-governance worktree check <worktree>` before removing each merged worktree | Check passes; no container/data blockers; branches removed |

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Baseline derivation chooses an identity that disagrees with the committed acceptance record | Read `docs/reports/2026-12-15/model-baseline-acceptance.md` and `docs/improvement/baselines.md` before coding; use exact recorded identity; test migration idempotency | Revert migration/workstream before release and re-issue with corrected identity |
| Migration conflicts with existing profiles/rows | `ON CONFLICT DO NOTHING`; only seed `default` row matching existing convention; migration test on clean and populated DB | Roll back migration in a forward migration; never update/delete append-only rows |
| Auth limiter change weakens brute-force protection | Keep per-code 5-attempt cap, per-address/global bounds, add tests for both valid and invalid flows; Security Reviewer sequential pass | Revert workstream; choose store-backed per-token counter from approved alternatives |
| Contract regeneration touches generated hash and web artifact | Run generator once from updated contract; verify diff only expected fields; run contract checker and web tests | Restore generated files and regenerate after correcting source contract |
| Simulation/port-parity behavior changes on fixtures | Run simulation and PORT-001 tests before/after; verify `confirmation_bars=0` fixtures unchanged | Stop workstream if parity changes outside the defect; return to human per stop conditions |
| Bracket OCO fix alters batch ordering expected by reports | Add tests for fill/rejection order and recompute affected golden artifacts only with recorded justification | Revert workstream and reconsider option C only with plan revision |

## Stop conditions

- A fix requires a new dependency, schema change beyond the explicit baseline
  column/seed migration, architectural boundary change, or product-scope change
  not listed above.
- The baseline acceptance record does not define a single exact identity for a
  multi-model acceptance, or the seed conflicts with append-only history.
- The auth limiter cannot be fixed with existing source/store seams without a
  new trust boundary or dependency.
- A port-parity or golden test changes unexpectedly outside the identified
  defect cases.
- Any required verification row fails, or plan approval/commit/PR authorization
  is not granted.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Phase 1 / `AUD-01` baseline persistence | Accepted model decision stores exact `model_version`; v12 gate passes | `cargo test -p quantrule-evidence-service -p quantrule-shell` plus new HTTP acceptance test | New tests pass; old tests pass | Evidence unit+integration tests and shell tests passed; new `research_model_baseline_acceptance` tests (invalid/multi identity refusal and accepted baseline -> v12 run) passed. Postgres ledger test updated but ignored without `QR_TEST_DATABASE_URL`. | Pass | Implementer; disclosed sequential reviewer pass (same agent) | 2026-12-22 | Sequential pass, not independent review |
| V2 | Phase 1 / `AUD-02` baseline seed | Fresh migration exposes `MODEL-2026-12-15-01` with identity/date | Fresh-DB migration test and `GET /research/baselines/model` test | Returns seeded baseline; re-run is idempotent | Memory HTTP test returned seeded `MODEL-2026-12-15-01` (`model:price-core@2026-12-13`, `2026-12-15`); migration 44 registered and pinned with checksum in `deploy/postgres/migration-ledger.json`; `migration_contract` 5 passed. Seed SQL uses `ON CONFLICT DO NOTHING`; live-Postgres idempotency test not run without `QR_TEST_DATABASE_URL`. | Pass | Implementer; disclosed sequential reviewer pass (same agent) | 2026-12-22 | Postgres-only execution not observed |
| V3 | Phase 1 / `AUD-08` CLI output | `baseline list/show` includes `model_version`; generated contract/docs match | `cargo test -p quantrule-shell`; `cargo run --quiet -p quantrule-governance -- check --all` | Output and contract checks pass | Shell tests passed (111 unit + all integration, including help fixtures); contract generator regenerated; `contract ok: 104 commands, 158 views, 50 errors`; `governance check ok`. | Pass | Implementer; disclosed sequential reviewer pass (same agent) | 2026-12-22 | Additive command contract change approved in D2 |
| V4 | Phase 2 / `AUD-03`,`AUD-09` metrics | `order_count` uses fills+rejections; `loss_count` formula matches code; contract regenerated | `cargo test -p quantrule-research`; `cargo run --quiet -p quantrule-governance -- contract check` | Metric tests and contract check pass | Research tests 76 passed including order-count and break-even cases; contract check passed; dictionary/contract formula updated and generated TS refreshed. | Pass | Implementer; disclosed sequential reviewer pass (same agent) | 2026-12-22 | — |
| V5 | Phase 3 / `AUD-04` auth limiter | Invalid link attempts cannot block valid link sign-in; code cap remains | `cargo test -p quantrule-gateway` plus new adversarial/valid tests | Gateway tests pass; sequential security review recorded | Accounts tests 27 passed: 60 rotating invalid link tokens followed by valid link sign-in returned 200; same-token 11th attempt returned 429; code per-address/per-row limits stayed green. Sequential security pass checked key separation, global caps, pruning, and no new trust boundary. | Pass | Implementer; disclosed sequential security reviewer pass (same agent) | 2026-12-22 | Sequential pass, not independent review |
| V6 | Phase 4 / `AUD-05`,`AUD-10` simulation | Confirmation bar delay >1 and equal-mean ties behave per contract | `cargo test -p quantrule-simulation` | Simulation and PORT-001 tests pass | Simulation 94 unit tests passed including confirmation-bar pass/fail and tie-order tests; `port_parity` 6 passed. | Pass | Implementer; disclosed sequential Quant Validator pass (same agent) | 2026-12-22 | Sequential pass, not independent validation |
| V7 | Phase 5 / `AUD-06`,`AUD-07` ELPM/bracket | Mismatch aligns to bars as unavailable; bracket trigger rejection preserves live opposite leg | `cargo test -p quantrule-model -p quantrule-backtest` | Model/backtest tests pass; sequential Quant Validator record | Model 643 unit tests passed (ELPM short/long mismatch closed to bars-aligned unavailable); backtest 252 unit + 9 execution golden + boundary tests passed (rejected trigger leaves opposite live; multi-bar opposite fill; full suite green). Sequential Quant Validator pass reviewed causality/ordering. | Pass | Implementer; disclosed sequential Quant Validator pass (same agent) | 2026-12-22 | Sequential pass, not independent validation |
| V8 | Phase 6 / full gate | Workspace gate passes | `tools/gate.sh` | Pass | `gate passed: full with CARGO_TARGET_DIR=.../target/gate`; `governance check ok`; svelte-check 0 errors/0 warnings; browser 351 passed; migration contract fixed and pinned. | Pass | Implementer; disclosed sequential reviewer pass (same agent) | 2026-12-22 | Postgres-only suites ignored without `QR_TEST_DATABASE_URL` |
| V9 | Phase 6 / records | Audit findings `Fixed`, CHANGELOG and AI transparency log updated | repository diff review; `qr-governance check --all` | Records complete and checks pass | CHANGELOG and AI transparency log updated; audit published; PR #1813 merged at `e644c683`; disclosed post-merge sequential same-agent verifier pass moved all ten findings to `Verified`; `governance check ok`. | Pass | Disclosed sequential same-agent verifier (not independent) | 2026-12-22 | Closure records follow-up |
| V10 | Closure / issues, PRs, board, cleanup | Issues and PRs merged/board `Done`; worktrees and branches removed | `git worktree list`; `qr-governance worktree check <worktree>` | No task worktree or branch remains; board history retained | PR #1813 merged; `qr-governance worktree check` reported clean after generated ignored build directories were removed; audit worktree and local/remote `docs/whole-project-audit` branches removed; no issue or board item existed; main clean at `e644c683`. | Pass | Disclosed sequential same-agent verifier (not independent) | 2026-12-22 | Cleanup was mandatory after merge |

## Related documents

- [`docs/audits/2026-12-21/whole-project-independent-audit.md`](../../audits/2026-12-21/whole-project-independent-audit.md)
- [`docs/workflows/audit-workflow.md`](../../workflows/audit-workflow.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`AGENTS.md`](../../../AGENTS.md)
