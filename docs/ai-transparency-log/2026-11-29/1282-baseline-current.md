# AI transparency log — 1282 baseline current

- Date: 2026-11-29 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 3
  (Execution) under the approved whole-project remediation plan
  (`AUDIT-2026-11-29-whole-project`; plan
  `docs/execution-plans/2026-11-29/whole-project-audit-remediation.md`). Claim
  type: Behaviour Claim.
- Intent: close `AUD-2026-11-29-05` by making each tier have one current accepted
  baseline, setting `supersedes` in the decision transaction, and selecting the
  row without a successor in `baseline show` and `compare`.
- Boundary: the change is limited to the evidence-service research baseline
  decision/selection path, one forward migration, the baseline conformance and
  route tests, the human-owned baseline registry, the changelog, and this log. No
  model, strategy, execution, portfolio, or strategy-result behavior changed.
- Issue: https://github.com/quant-rule/quant-rule/issues/1282

## Quant role passes (sequential, not independent)

- **Quant Researcher:** the invariant is one chain per `(profile, tier)`. A new
  accepted baseline supersedes the current tail; the current baseline is the only
  row without a successor. The seeded historical order is
  `MODEL-2026-11-04-04..05` → `...-06..07` → `...-10..11`, so `...-10..11` is
  current. This is a registry/evidence fix, not a market hypothesis and not a
  profitability claim.
- **Quant Validator:** reproduced the seeded selection and the second-acceptance
  supersession from the recorded fixtures and the route tests; checked that no
  model, strategy, execution, portfolio, or analytics value changes. This was a
  sequential pass by the same agent, not an independent validator.

## What was read

- The audit finding `AUD-2026-11-29-05`, its verification, and the approved plan
  P2.2/V05 rows; the baseline rules in `docs/workflows/run-contract.md` and
  `docs/improvement/baselines.md`.
- The decision route, the baseline and compare routes, the memory and Postgres
  decision transactions, the baseline registry queries, the migration ledger,
  and the seeded historical baseline rows.

## Implemented

- Migration 24 chains every existing baseline row per profile/tier in acceptance
  order, restores the append-only trigger, and adds a unique root index and a
  unique `supersedes` index. The migration is the one controlled data repair for
  the seeded rows.
- The Postgres decision transaction selects the tier's current baseline with
  `FOR UPDATE` and writes its id into the new row's `supersedes`; a unique-index
  race becomes a `research.conflict`, not a second current row. The memory store
  performs the same selection under its state lock.
- `current_baseline` selects the row no later row supersedes; `baseline show`
  and `compare` use it. The explicit `--baseline` override still selects the
  named row, including a superseded one.
- `seeded_baselines()` now mirrors the migration chain, and the human-owned
  registry marks the earlier two rows superseded and the latest row current.
- Added seeded-chain, second-acceptance, compare-selection, and Postgres chain
  assertions; the baseline-order conformance helper now links its later row.

## Verification

- Fail-before: with the pre-fix store and route selection, all three new tests
  failed — `baseline show` and `compare` selected `MODEL-2026-11-04-04..05`, and
  the second acceptance left `supersedes` null. The fixed tests pass.
- `cargo test -p quantrule-evidence-service --test research_baselines --test
  research_routes --test research_ledger`: 3 baseline, 19 route, and 6 ledger
  tests pass; the Postgres ledger test is ignored in the fast gate.
- The ignored `the_postgres_ledger_conforms` passed against a disposable
  `qr_p22_test` database; it asserted the migrated seeded chain, the unique
  indexes, and the decision transaction's current-baseline selection. The
  database was dropped afterwards.
- `cargo clippy -p quantrule-evidence-service --all-targets -- -D warnings`:
  clean.
- `cargo fmt --all -- --check`: clean.
- `tools/gate.sh --changed main`: `gate passed: full`; 3,495 passed, 0 failed,
  37 ignored. No browser, composed, HA, or Windows tier was run for this
  evidence-service-only change.

## Learning and corrections

- The three seeded rows share `accepted_on` and `created_at`, so no sort
  tie-break could identify the current row; the successor chain is the authority.
- The baseline table is append-only. The migration drops and restores the trigger
  inside one transaction, so the repair is atomic and later writes remain
  immutable.
- The unique indexes are the concurrency backstop: a decision that loses the
  current-row race returns a conflict instead of creating a second current row.
- The Postgres conformance helper originally appended two unlinked baselines; the
  new root index correctly rejected it, and the helper now chains the later row.

## What was not done

- No model, strategy, execution, portfolio, or analytics value changed; no
  baseline was accepted or rejected by this work.
- No change to the explicit `--baseline` override semantics.
- No other audit finding was changed.
- No commit, push, or PR was made by this log entry itself; the fix commit and
  push are recorded in the branch history.
