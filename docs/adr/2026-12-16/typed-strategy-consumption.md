# ADR-2026-12-16: Typed Strategy Consumption of Validated Claims

- Date: 2026-12-16 (UTC)
- Status: Accepted 2026-12-16 (human contract approval)
- Contract: [`strategy-typed-consumption.md`](../../config/2026-12-16/strategy-typed-consumption.md)
- Related: [`typed-claims.md`](../../model/2026-12-14/typed-claims.md), [`immutable-claim-registry.md`](immutable-claim-registry.md), [`strategy-config.md`](../../config/2026-11-06/strategy-config.md)
- Claim type: ADR (Architecture Decision)

## Context

`quantrule.strategy/v1` reads events and discrete states. An event condition
selects the side from any registered `signal` event, regardless of the event's
claim type. The first post-baseline strategy used `signal.rvol_expansion` — an
accepted **magnitude** claim — to choose long or short. The engine treated a
registered signal role as if it were a validated directional mechanism.

The immutable registry now carries claim type, eligibility, trust grade, units,
timeframe, horizon, and model identity. The strategy parser has no way to cite
that evidence, and no way to read an accepted continuous measurement.

## Decision

Introduce `quantrule.strategy/v11`. `v1` remains readable for historical
reproduction and is not silently reinterpreted. A `v11` file adds:

- `kind: "measurement"` conditions that name a registered `claim_id` and compare
  its published numeric value with a bounded operator and literal threshold;
- `claim_id` on `kind: "event"` conditions, so side selection cites the exact
  registered claim rather than a role;
- an explicit eligibility check against the immutable registry at parse time.

Only accepted A/B claims with `predictive_status: pass` are readable. Grade `C`
is diagnostic-only and rejected. Grade `D`, legacy, diagnostic, pending,
retired, superseded, unaccepted, and unregistered claims fail with a named
error.

**Side authorization.** A magnitude, risk, context, structure, or diagnostic
claim never chooses a side. An entry needs at least one eligible `direction`
claim on a `signal` event. Non-direction conditions filter or condition that
decision. A `v11` entry whose only side source is magnitude, risk, context,
state, or measurement is rejected at parse time; the engine repeats the check
at the boundary.

**Projection.** The strategy snapshot carries only the measurements named by
the loaded `v11` strategy. Each value carries its `claim_id`, numeric value,
units, timeframe, horizon, model identity, source column, and availability bar.
A missing claim, a source-column mismatch, a timeframe/horizon/model-identity
mismatch, a null value, or an availability bar after the decision bar fails
closed. The strategy computes no indicator and reads no candle.

The condition grammar stays bounded: at most six entry and six exit conditions,
no expression language, and one occurrence per `claim_id` per condition list.
The configuration carries thresholds only; it carries no formula or fitted
score.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Add a typed field to `v1` and reinterpret event sides | It would silently change historical strategy outputs and evidence |
| Let a magnitude event select a side | It is the defect this decision removes; magnitude does not imply sign |
| Expose every reading to every strategy | It bypasses eligibility and makes the strategy surface unbounded |
| Let the strategy compute a score from readings | It violates rule purity and the layer boundary |
| Keep the interface in the research tool only | The strategy would still consume unvalidated measurements |

## Consequences

- Existing `v1` configurations and fixtures remain byte-reproducible.
- New evidence runs use `v11`; a `v1` strategy is not accepted for a new
  coupled evidence run once the parser migration lands.
- A strategy author names a stable claim identity, not an indicator name.
  Replacing a claim requires a new `claim_id` and an explicit strategy change.
- The model bundle reader must project selected reading columns. It reads only
  the published bundle and never recomputes a model value.
- Execution and portfolio sizing are unchanged. This decision exposes typed
  eligibility and filtering; it does not add quantity, cash, or P&L to the
  strategy record.
- The parser and engine both enforce side authorization; a strategy file that
  passes one path cannot bypass the other.

## Approval

Approved by the human on 2026-12-16 with the `quantrule.strategy/v11` contract
in [`strategy-typed-consumption.md`](../../config/2026-12-16/strategy-typed-consumption.md).
Implementation proceeds under the approved execution plan.

## Links

- [`strategy-typed-consumption.md`](../../config/2026-12-16/strategy-typed-consumption.md)
- [`typed-claims.md`](../../model/2026-12-14/typed-claims.md)
- [`validation.json`](../../registry/validation.json)
- [typed strategy plan](../../execution-plans/2026-12-16/program-2026-12-16-01-typed-strategy-consumption.md)
