# ADR-2026-12-16: Immutable Validation-Claim Identity and History

- Date: 2026-12-16 (UTC)
- Status: Accepted 2026-12-16 by plan approval; implementation verified locally
- Contract: [`typed-claims.md`](../../model/2026-12-14/typed-claims.md), [`README.md`](../../registry/README.md)
- Migrates: `quantrule.validation/v2` to `quantrule.validation/v3`
- Claim type: ADR (Architecture Decision)

## Context

The validation manifest held one mutable claim per active indicator or event.
A changed target, metric, or scope overwrote the previous claim, so the
2026-12-15 acceptance of `rvol` and `signal.rvol_expansion` left no readable
record of the claims it replaced. A strategy or evaluator could not name a
stable claim identity, distinguish accepted evidence from a mutable current
entry, or prove that a definition had not been edited after a result was seen.

The model contract already separates claim types, but the registry carried no
immutable identity, trust grade, acceptance event, or definition hash. The
research programme needs those properties before any new characterization or
typed strategy consumption can cite a claim.

## Decision

`docs/registry/validation.json` is `quantrule.validation/v3`. Each record is:

| Field | Meaning |
|---|---|
| `claim_id` | Stable `CLM-<digits>` identity, assigned once and never reused |
| `subject` | Indicator or event id the claim is about |
| `kind` | `indicator` or `event` |
| `definition` | Immutable typed claim definition, source/model version, units, timeframes, preregistration, partitions, evidence references |
| `definition_sha256` | SHA-256 over the canonical sorted-key definition JSON |
| `history` | Append-only ordered events with `seq`, `date`, `event`, `actor`, definition hash, predictive status, trust grade, acceptance status, note, optional validation result |

The latest history event determines `predictive_status`, `trust_grade`, and
`acceptance_status`. The allowed events are `registered`, `migrated`,
`validation_recorded`, `accepted`, `retired`, `superseded`, and
`decision_recorded`. A retired or superseded history is closed; an accepted
history may only retire or supersede. An accepted claim requires grade `A` or
`B` and `predictive_status: pass`. An evaluator records validation evidence; it
never accepts a claim or assigns eligibility.

Effective state binds one immutable definition. Any changed target, metric,
horizon, rule, or scope is a new `claim_id`, not an edit.

Eligibility derives only from the latest state:

| State | Eligibility |
|---|---|
| Accepted grade `A` or `B`, `predictive_status: pass`, non-legacy non-diagnostic type | Eligible for ordinary strategy consumption |
| Grade `C` | Diagnostic-only |
| Grade `D`, legacy, diagnostic, pending, retired, superseded, unaccepted | Ineligible |

## Migration

The 206 v2 claims migrate in order as `CLM-0000`..`CLM-0205`, preserving each
subject, kind, definition field, predictive status, and target reference
(remapped to the new claim id). `CLM-0038` (`rvol`) and `CLM-0172`
(`signal.rvol_expansion`) carry the accepted baseline history and validation
report hash. The replaced v2 `rvol` context claim and `signal.rvol_expansion`
legacy claim are reconstructed from commit `6c3fb3cc` as `CLM-0207` and
`CLM-0208`, marked `superseded`. No history is invented; the migration report
records the sources.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Add mutable fields to v2 | It preserves the overwrite defect and cannot prove a definition was unchanged |
| Separate ledger service | It adds a runtime dependency for metadata that the repository gate can verify |
| Discard legacy claims and keep only accepted records | It loses evidence and prevents future selective classification |
| Reuse the subject id as the claim id | One subject can legitimately carry competing or historical claims |
| Let an evaluator auto-accept a passing claim | Evidence is not a human acceptance decision, and grade/authority would drift |

## Consequences

- The checker fails closed on duplicate ids, edited definitions, unknown fields,
  sequence gaps, invalid transitions, invalid grades, and accepted claims
  without grade `A`/`B` and a passing status.
- `verification build` flattens the latest state for generated matrices; the
  generated files remain byte-identical.
- `improvement model-claim` reads historical v2 research claim files and the v3
  registry; existing evaluator dispatch is unchanged.
- Research and strategy tooling can distinguish eligible A/B claims from C
  diagnostics and ineligible records without parsing free-form notes.
- The remaining legacy claims stay ineligible. Selective classification is a
  separate pre-registered research decision, not part of this migration.
- No model formula, output, data, strategy, or accepted baseline changes.

## Links

- [`validation.json`](../../registry/validation.json)
- [`claim-registry-migration.md`](../../reports/2026-12-16/claim-registry-migration.md)
- [`typed-claims.md`](../../model/2026-12-14/typed-claims.md)
- [`immutable-claim-registry plan`](../../execution-plans/2026-12-16/program-2026-12-16-01-immutable-claim-registry.md)
