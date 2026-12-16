# Immutable Claim Registry — Sequential Quant Validator Record

- Date: 2026-12-16 (UTC)
- Status: Sequential Quant Validator pass; not an independent agent or human review
- Scope: `PROGRAM-2026-12-16-01` immutable claim-registry migration
- Plan: [`immutable claim registry`](../../execution-plans/2026-12-16/program-2026-12-16-01-immutable-claim-registry.md)
- Claim type: Behaviour Claim; registry metadata and eligibility, no model or edge claim

## 1. Boundary

This pass validates registry identity, history, migration parity, and read-side
eligibility. It does not validate an RVOL hypothesis, run a model/strategy,
accept a baseline, or change any model output. It is a sequential same-agent
pass and is not an independent Quant Validator review.

## 2. Checks and observations

| Check | Method | Observed |
|---|---|---|
| v2 → v3 migration completeness | `claims::tests::the_migration_mapping_preserves_every_current_v2_claim` compares the pinned `validation-v2-source.json` and `claim-id-map.json` against every v3 record | 206 current claims preserved; subject, kind, copied definition fields, remapped `target_claim`, and predictive status match |
| Historical replacement preservation | `claims::tests::the_superseded_migration_preserves_the_historical_definitions` compares `validation-v2-superseded.json` | `CLM-0207` and `CLM-0208` retain the reconstructed definitions and `superseded` state |
| Accepted baseline traceability | `claims::tests::the_repository_registry_preserves_accepted_and_superseded_claims` | `CLM-0038` and `CLM-0172` are accepted, three-event histories, with validation report reference; exactly two eligible claims |
| Immutable definition | edited-definition test and checker hash recomputation | A changed definition fails `definition_sha256`; sorted-key hashes are order-independent |
| Identity uniqueness | duplicate-id test and checker | Duplicate `claim_id` fails |
| Append-only transitions | accepted→retired allowed; accepted repeated rejected; retired/superseded append rejected | Transitions match the contract |
| Eligibility authority | accepted A/B eligible; C diagnostic-only; D/legacy/diagnostic/pending/retired/superseded/unaccepted ineligible; evaluator never writes acceptance | Read-side `claims.rs` fails closed |
| Consumer parity | `cargo test -p quantrule-governance improvement::model_claim --lib` | 20 tests pass; v2 research claims and v3 registry lookup both work |
| Repository governance | `./target/debug/qr-governance check --all` | `governance check ok` |

## 3. Residual risk and limitations

- The migration is a one-time reconstruction from the pinned v2 registry and
  Git commit `6c3fb3cc`; the retained source/map/superseded snapshots make it
  reviewable, but they are not a runtime migration tool.
- `trust_grade: B` for the accepted baseline claims reflects disclosed
  limitations in the 2026-12-15 validation report. This pass does not
  re-adjudicate the baseline or claim a higher grade.
- The 204 non-accepted current claims remain `legacy` or `not_accepted` and
  ineligible. No bulk classification or new evidence is claimed.
- No model/strategy run, data ingestion, or baseline change was performed.

## 4. Verdict

Registry identity, history, migration parity, and eligibility pass the planned
checks. The pass supports proceeding to tooling that consumes stable claim
identities, subject to human review and the full repository gate. It is not an
independent validation and does not create evidence that any new claim is true.
