# v2.2.0 Release Remediation Validation

- Date: 2026-12-19 (UTC)
- Claim type: Behaviour Claim / validation record
- Scope: `price_impact_proxy` zero-volume/zero-range contract conformance, close-convention canonical provenance, partition documentation reconciliation, real 15-model identity orchestration coverage, and v2.2.0 release records
- Related: [`v2-2-0-release-remediation.md`](../../execution-plans/2026-12-19/v2-2-0-release-remediation.md), [`v2-2-0-release-decision.md`](../../governance/2026-12-19/v2-2-0-release-decision.md)

## Roles and independence

Sequential same-agent Quant Researcher / Quant Developer / Quant Validator passes
were performed by the implementing agent; this is not an independent external
Quant Validator review. The human instruction `aprove proceed` authorized the
remediation and release records.

## Quant Reviewer / Developer summary

- `price_impact_proxy` now matches D3: null on missing/zero ATR, zero/missing
  volume, or zero fast mean; zero range with positive volume returns `0.0`.
  The shared extended edge suite now asserts finiteness and empty behavior for
  all wave-one/wave-two and domain readings and sessions.
- The new regression test constructs a mixed zero-volume/positive-mean bar and
  a zero-range positive-volume bar; it fails before the code fix and passes after.
- Close-convention artifact provenance now matches
  `CanonicalMetadata::bar_bounds`: `bar_start = timestamp - timeframe_secs`,
  `bar_end = timestamp`, `available_at = timestamp`; a domain bundle test pins
  this for the close convention while the open convention remains unchanged.
- No indicator formula, claim, baseline, strategy selection, confirmation
  partition, or frozen `price-core` production artifact/migration is changed.
  The model-service regression oracle hash moves only because the package
  version string is part of the object key/payload.

## Quant Validator evidence

| Check | Observed |
|---|---|
| Model edge contracts | `cargo test -p quantrule-model --test edge_cases --test per_row_extended_indicators` — 9 + 67 passed |
| Domain bundle provenance | `cargo test -p quantrule-app artifact::model_bundle::domain_tests --lib` — 11 passed |
| Orchestration 15-model identity | `cargo test -p quantrule-app model_orchestration::tests --lib` — 6 passed |
| Verification manifest builder | `cargo test -p quantrule-governance --lib verification::tests::the_builder_reproduces_the_committed_artifacts` — passed after regenerating `docs/registry/verification.json` |
| Model-service oracle | `cargo test -p quantrule-model-service --test model` — 8 passed |
| Governance | `qr-governance check --all` — `governance check ok` |
| Full gate | `tools/gate.sh` — gate passed full with worktree-local target; 335 web tests passed |

## Verdict

Sequential same-agent validation finds the remediation consistent with the
approved contracts and closure boundary: no accepted claim or baseline, no
confirmation access, no production migration, and no model edge is claimed.
