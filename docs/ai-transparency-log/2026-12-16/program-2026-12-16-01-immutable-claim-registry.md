# Immutable Claim Registry — AI Transparency Log

- Date: 2026-12-16 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `PROGRAM-2026-12-16-01` immutable claim registry plan
- Claim type: record-keeping / model-change metadata; no edge claim

## Intent and boundary

The human approved the four implementation plans with `aproved proceed`. The
agent migrated the validation registry to `quantrule.validation/v3` with
immutable claim identities, append-only history, definition hashes, metadata,
and eligibility/acceptance validation. No model code, formula, reading, event,
strategy, execution, portfolio, data, or baseline output was changed.

## Implemented and verified

| Item | Observed |
|---|---|
| Schema migration | Migrated `docs/registry/validation.json` from v2 to v3 version `2026-12-16.1`; 208 records: current `CLM-0000..0205` plus reconstructed historical `CLM-0207..0208` |
| Accepted claims | `CLM-0038` (`rvol`) and `CLM-0172` (`signal.rvol_expansion`) recorded accepted magnitude claims with trust grade B and validation report evidence |
| Historical preservation | Previous `rvol` context claim and `signal.rvol_expansion` legacy claim reconstructed from `6c3fb3cc` and marked superseded |
| Checker and reader | Validation checker updated to v3; `claims.rs` adds fail-closed eligibility; tests cover edited definition, duplicate id, missing/unknown history fields, retirement/repeat transitions, C/D eligibility, ambiguous subject, and migration parity |
| Consumers | Verification build flattens v3; model-claim reads both v2 research claims and v3 registry; existing 20 model-claim tests pass |
| Docs | ADR, typed-claims contract, registry README, migration report, sequential Quant Validator record, changelog updated |
| Verification | `claims::tests` 20 passed; validation checker 8 passed; model-claim 20 passed; `qr-governance check --all` passed; full `tools/gate.sh` passed |
| Preregistered RVOL claims | 26 pending claims `CLM-0209`..`CLM-0234` appended for `model:price-core@2026-12-16`; no acceptance or trust grade assigned |

## Learning

- The v2 registry had no history for the replaced `rvol` and
  `signal.rvol_expansion` claims; the migration reconstructs them from pinned
  Git history rather than fabricating a narrative.
- Trust grade B is recorded for accepted baseline claims because the validation
  report discloses limitations; acceptance remains a human history event and is
  never assigned automatically by an evaluator.
