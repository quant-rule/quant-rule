# REM-04 Model Spec Determinism and Event Edge Contracts — Quant Validator Record

- Date: 2026-12-21 (UTC)
- Status: Verification record
- Role: Sequential same-agent Quant Researcher / Quant Developer / Quant Validator pass, disclosed as not independent
- Plan: [`docs/execution-plans/2026-12-21/whole-project-audit-remediation.md`](../../execution-plans/2026-12-21/whole-project-audit-remediation.md)
- Issue: [#1765](https://github.com/quant-rule/quant-rule/issues/1765)
- Findings: `AUD-2026-12-21-14`, `AUD-2026-12-21-17`, `AUD-2026-12-21-18`, `AUD-2026-12-21-19`
- Claim type: Behaviour Claim
- Scope: Contract restoration for panel determinism, event edges, and projection consistency; no claim or baseline acceptance

## 1. Contract rulings and boundary

- **Panel determinism (`AUD-2026-12-21-14`):** `SpecRun::compute` now requires
  the supplied panel to contain exactly the spec's declared `panel_instruments`
  set, rebuilds it in declared leader-first order, and rejects missing or extra
  instruments. Caller order cannot change cross-asset readings or events.
- **Measured-move ambiguity (`AUD-2026-12-21-17`):** invalidation origin touch is
  inclusive (`low <= origin` for long, `high >= origin` for short), so a bar
  equal to the origin and reaching the target is ambiguous state `2.0` and
  emits no target-hit event.
- **Promoted session events (`AUD-2026-12-21-18`):** the flat report and v1 spec
  `EventPredicates` now consume `TimeframeModel::all_events()`, so promoted
  session events are counted in the extended block and reach v1 conditions the
  same way `events.csv` and the strategy snapshot see them.
- **POC-cross (`AUD-2026-12-21-19`):** `signal.profile_poc_cross` now uses
  strict cross-up/cross-down predicates against the previous and current POC;
  equality at POC emits nothing and direction is the side crossed into.

No strategy, execution, or portfolio rule was changed. No claim, baseline,
validation partition, or confirmatory partition was accessed.

## 2. Reproduction evidence

Commands were run in worktree `fix/1765-model-spec-determinism-and-event-edges`:

| Check | Command | Observed |
|---|---|---|
| Model suite | `cargo test -p quantrule-model` | 642 unit tests plus all runnable integration and doctest suites passed |
| Application suite | `cargo test -p quantrule-app` | 473 unit tests plus integration and doctest suites passed |
| Clippy | `cargo clippy -p quantrule-model -p quantrule-app --all-targets -- -D warnings` | passed |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full`; Postgres-only concurrency tests remain ignored without `QR_TEST_DATABASE_URL` |

New regression tests cover:

- reversed panel order producing identical panel readings/events and an extra
  instrument returning `UnexpectedPanelInstrument`;
- equality at the measured-move origin producing ambiguous state `2.0` for both
  directions, with the existing event test proving state `2.0` emits no hit;
- promoted opening-range breakout reaching the flat report's extended source
  counts and a v1 spec condition;
- strict POC-cross direction and equality non-emission for both sides.

The only golden fixture change is
`crates/quantrule-model/tests/fixtures/extended_domain_readings_golden.csv`:
`measured_move_target_state` changed from `0` to `-1` at bars 66, 67, and 121
because those bars touch the invalidation origin exactly and are now
invalidated under the inclusive-touch contract. It was regenerated deliberately
with the added ignored `regenerate_domain_readings_fixture` test; no other cell
changed.

## 3. Causality, determinism, and performance

- Panel ordering is now a function of the spec declaration, not caller order;
  reversed input is tested to produce identical output.
- `all_events()` is a deterministic merged stream sorted by availability and
  occurrence; flat report counts and v1 predicates sort or consume it in fixed
  order.
- Measured-move and POC-cross changes are pointwise predicates over the current
  and previous bar; existing causality and determinism tests continue to pass.

## 4. Residual risks and limitations

- Independent review was not available; the Quant Researcher, Quant Developer,
  and Quant Validator passes were performed sequentially by the same agent and
  are not represented as independent review.
- The inclusive-origin measured-move fix changes state values on bars that
  exactly touch the origin; downstream models or claims that consume those
  states should be re-evaluated when a new baseline is proposed. No accepted
  baseline was changed by this contract restoration.
- Postgres-only concurrency tests, composed, multi-host, HA, and Playwright tiers
  were not run for this work package.
