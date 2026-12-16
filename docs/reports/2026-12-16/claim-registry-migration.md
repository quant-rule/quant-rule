# Validation Claim Registry Migration — `quantrule.validation/v3`

- Date: 2026-12-16 (UTC)
- Status: Current; v3 registry active
- Owner: Quant Researcher / Quant Developer / Quant Validator
- Workflow: [Model Change](../../workflows/model-change.md), [Execution Plan](../../workflows/execution-plan.md)
- Plan: [`PROGRAM-2026-12-16-01` immutable claim registry plan](../../execution-plans/2026-12-16/program-2026-12-16-01-immutable-claim-registry.md)
- Charter: [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- Claim type: Behaviour Claim; registry metadata migration, no model output or edge claim

## 1. Result

`docs/registry/validation.json` is now `quantrule.validation/v3` version
`2026-12-16.1`, with 208 immutable claim records. The pinned v2 source,
identity map, and superseded snapshot are retained under
`docs/reports/2026-12-16/` so the migration can be checked without Git history.

| Record group | Count | Latest acceptance status |
|---|---:|---|
| Current v2 claims migrated as `CLM-0000`..`CLM-0205` | 206 | accepted: 2; not accepted: 204 |
| Reconstructed replaced claims from `6c3fb3cc` | 2 | superseded: 2 |

Every current claim preserves its `subject`, `kind`, definition fields, and
validation status. The previous `rvol` context claim and previous
`signal.rvol_expansion` legacy claim are retained as historical superseded
records instead of being discarded.

## 2. Accepted baseline claims

| Claim ID | Subject | Type | Status / grade | Evidence |
|---|---|---|---|---|
| `CLM-0038` | `rvol` | magnitude | pass / B / accepted | `docs/reports/2026-12-15/model-hundred-premise-validation.md` (`CELL-15` validation pass; limitations recorded) |
| `CLM-0172` | `signal.rvol_expansion` | magnitude | pass / B / accepted | same validation report (`CELL-57` validation pass; limitations recorded) |

Both retained their accepted baseline references to `MODEL-2026-12-15-01`.
The grader recorded `B` because the validation report discloses limitations
(two instruments, sparse EURUSD, overlapping windows); acceptance remains a
human history event. No model formula, reading, event, or baseline changed.

## 3. Superseded historical claims

| Claim ID | Subject | Preserved definition | Superseded by |
|---|---|---|---|
| `CLM-0207` | `rvol` | v2 context claim targeting `signal.ema_pair_cross` (state `rvol_regime=1`) | `CLM-0038` on 2026-12-15 |
| `CLM-0208` | `signal.rvol_expansion` | v2 `legacy` event claim | `CLM-0172` on 2026-12-15 |

These definitions were reconstructed from `docs/registry/validation.json` at
commit `6c3fb3cc` and are marked `acceptance_status: superseded`.

## 4. Immutability and metadata

Each claim record carries:

- `claim_id` — stable `CLM-<digits>` identity assigned once in v2 order.
- `subject` and `kind` — the indicator/event subject and kind.
- `definition` — immutable typed claim fields plus `source_version`,
  `model_version`, `units`, `timeframes`, `preregistration`, `data_partitions`,
  and `validation_results`.
- `definition_sha256` — SHA-256 over the canonical JSON definition; the checker
  recomputes it and requires every history event to bind the same hash.
- `history` — append-only ordered events with `seq`, `date`, `event`, `actor`,
  state (`predictive_status`, `trust_grade`, `acceptance_status`), note, and the
  definition hash.

The checker rejects duplicate/edited claim IDs, definition hash mismatches,
missing/unknown fields, sequence gaps, initial events after seq 1, appends to a
retired or superseded history, acceptance repeats, and `accepted` claims
without grade `A`/`B` and a passing predictive status. An accepted claim may
append only `retired` or `superseded`. Evaluators do not auto-accept claims.

Eligibility is a read-side contract in `crates/quantrule-governance/src/claims.rs`:
accepted A/B claims with `predictive_status: pass` are eligible; grade C is
diagnostic-only; grade D, legacy, diagnostic, pending, retired, superseded, and
unaccepted claims are ineligible. A subject with several eligible claims fails
closed rather than picking one silently.

## 5. Compatibility and consumers

- `qr-governance check --checker validation` validates v3 only; v2 is rejected.
- `verification build` flattens v3 definitions/latest history state for
  generated verification matrices and preserves their byte output.
- `improvement model-claim` accepts both historical v2 research claims files
  and v3 registry lookups; existing model-claim tests pass unchanged.
- The ADR is [`docs/adr/2026-12-16/immutable-claim-registry.md`](../../adr/2026-12-16/immutable-claim-registry.md).
- `model-prediction` and other evaluator paths are unchanged.

## 6. Verification

- `cargo test -p quantrule-governance claims::tests --lib` (20 passed;
  includes migration-map/superseded parity, eligible/ineligible grades, edited
  definition, duplicate id, missing/unknown history field, retirement,
  acceptance-repeat, and ambiguous-subject tests).
- `cargo test -p quantrule-governance checks::validation --lib` (8 passed;
  includes definition-edit and invalid C-grade acceptance rejection tests).
- `cargo test -p quantrule-governance improvement::model_claim --lib`
  (20 passed; includes v2 research claims and v3 registry compatibility).
- `cargo build -p quantrule-governance --bin qr-governance && ./target/debug/qr-governance check --all` (governance check ok).

Limitations: this migration is metadata/governance only; it does not classify
the remaining `legacy` claims, validate new claims, or alter any model output.
The accepted claims' grade `B` records disclosed validation limitations; a
human may append a different acceptance/trust-grade decision through a future
governance change.
