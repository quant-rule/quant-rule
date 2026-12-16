# Typed Strategy Consumption Contract

- Date: 2026-12-16 (UTC)
- Status: Approved 2026-12-16 by human
- Schema: `quantrule.strategy/v11` (new); `quantrule.strategy/v1` remains historical
- Decision: [`typed-strategy-consumption.md`](../../adr/2026-12-16/typed-strategy-consumption.md)
- Registry: [`validation.json`](../../registry/validation.json) `quantrule.validation/v3`
- Claim type: strategy contract; no edge or profitability claim

## 1. Boundary

A strategy is a human-owned, deterministic rule over published model evidence.
`v11` lets it cite immutable accepted claims and read an accepted continuous
measurement. The strategy file contains no indicator formula, no fitted score, no
statistic, no fill, no cash, no position, and no P&L. The parser validates the
claim reference before a model bundle is read; the bundle reader projects only
the values the loaded strategy names.

`v1` remains readable for historical reproduction. A new coupled evidence run
uses `v11`; `v1` is not silently reinterpreted. The parser rejects a `v11`
document with a `v1`-only field and rejects a `v1` document that carries a `v11`
condition kind.

## 2. Schema

```json
{
  "schema": "quantrule.strategy/v11",
  "id": "strategy:rvol-filter@2026-12-16",
  "engine": "event_composite",
  "execution_timeframe": "1h",
  "context_timeframes": [],
  "event_window_bars": 1,
  "time_stop_bars": 20,
  "require_contiguous": true,
  "risk": {
    "stop_atr_multiple": 2.0,
    "reward_to_risk": 1.5
  },
  "entry": [
    {
      "kind": "event",
      "claim_id": "CLM-0132",
      "timeframe": "1h",
      "event_type": 3,
      "subtype": 1,
      "source": 4,
      "event_code": 17,
      "direction": 1
    },
    {
      "kind": "measurement",
      "claim_id": "CLM-0038",
      "timeframe": "1h",
      "operator": "gte",
      "value": 1.5
    }
  ],
  "exit": [
    {
      "kind": "state",
      "timeframe": "1h",
      "field": "macd_state",
      "value": -1
    }
  ]
}
```

The common fields (`schema`, `id`, `engine`, `execution_timeframe`,
`context_timeframes`, `event_window_bars`, `time_stop_bars`, `giveback_atr`,
`giveback_arm_atr`, `require_contiguous`, `risk`) keep their `v1` meaning. The
`compression_bracket` engine is unchanged and has no typed condition: execution
chooses the side when a boundary fills.

## 3. Claim references

Every `claim_id` is a stable `CLM-<digits>` identity from
`docs/registry/validation.json`. The parser resolves it once and records the
definition hash, claim type, trust grade, units, timeframe, horizon, and model
identity in the loaded strategy metadata.

| Latest claim state | Parse result |
|---|---|
| Accepted grade `A` or `B`, `predictive_status: pass`, type `direction` | Eligible side selector on a registered `signal` event |
| Accepted grade `A` or `B`, `predictive_status: pass`, type `magnitude`, `risk`, `context`, or `structure` | Eligible filter only; never a side selector |
| Grade `C` | Rejected: `diagnostic-only` |
| Grade `D` | Rejected: `grade-d` |
| `legacy`, `diagnostic`, `pending`, `not_accepted`, `retired`, `superseded` | Rejected with the state as the reason |
| Unknown `claim_id` | Rejected: `unregistered-claim` |
| Eligible claim whose subject does not match the event/reading identity | Rejected: `claim-subject-mismatch` |

An evaluator result never changes eligibility. The parser reads the registry; it
never writes it.

## 4. Event conditions

`v11` event conditions keep the `v1` identity fields (`timeframe`, `event_type`,
`subtype`, `source`, optional `event_code`, `direction`, optional
`contrarian`) and add a required `claim_id`.

- The claim's `kind` must be `event`.
- The claim's `subject` must resolve to the same registered event identity as
  the type/subtype/source/event_code tuple.
- A claim whose `claim_type` is not `direction` is a filter: it may match on the
  bar but cannot select a side. `direction` must then be `0`.
- A `direction` claim must be a registered `signal` event. A nonzero `direction`
  filters exactly; `direction: 0` matches either sign and takes the matched
  event's side, as in `v1`.
- `contrarian` is allowed only on a direction claim.
- A diagnostic claim or a diagnostic event role is always rejected.

## 5. Measurement conditions

```json
{
  "kind": "measurement",
  "claim_id": "CLM-0038",
  "timeframe": "1h",
  "operator": "gte",
  "value": 1.5
}
```

| Field | Rule |
|---|---|
| `claim_id` | Required eligible claim of type `magnitude`, `risk`, `context`, or `structure`; a `direction` claim is not a measurement condition |
| `timeframe` | Required; must be one of the claim's recorded timeframes and a timeframe published by the model bundle |
| `operator` | `lt`, `lte`, `eq`, `gte`, or `gt`; exact comparison on the published number |
| `value` | Finite literal threshold in the claim's recorded `units`; no expression |

The condition is a filter. It never selects a side. A null reading, an
unavailable reading, or an availability bar after the decision bar makes the
condition false; it is not replaced by zero. `eq` uses exact floating-point
equality and is intended for integer-like readings; a strategy that needs a
tolerance states two threshold conditions.

The claim's `source_column` names the published reading. The bundle reader
matches that column, and the measurement carries `units`, `timeframe`,
`horizon_bars`, `model_version`, `source_version`, and `availability_bar_index`.
A missing column, a mismatched unit/timeframe/horizon/model identity, or a value
from beyond the decision bar fails the run closed.

## 6. Side authorization

At least one entry condition must be an eligible `direction` event claim on a
registered `signal` event. The engine computes the side only from the matched
direction events. The following are rejected at parse time and at the engine
boundary:

- an entry with no direction condition;
- a magnitude, risk, context, structure, or diagnostic claim carrying a
  nonzero `direction` or `contrarian`;
- a measurement condition with `direction` or `contrarian`;
- an entry whose only direction condition is on a non-signal event;
- a measurement or state condition presented as the side source.

A context condition may filter a direction-validated decision. A diagnostic
claim never enters a decision. A claim identity appears at most once in an entry
or exit list; a duplicate is rejected rather than counted twice.

## 7. Availability and causality

The model bundle is read in bar order. A measurement is visible only when its
`availability_bar_index` is at or before the decision bar. The projection
carries the availability bar so the decision record can cite it. No future
bar, future event, or future measurement may influence an earlier decision.

The same bundle, strategy file, and bar produce the same decision bytes. The
snapshot and decision artifact use ordered collections; no map iteration order
or wall clock enters the output.

## 8. Error names

The parser and engine report named errors: `unregistered-claim`,
`ineligible-claim` (with the state), `diagnostic-only`, `grade-d`,
`claim-subject-mismatch`, `claim-kind-mismatch`, `claim-timeframe-mismatch`,
`claim-unit-mismatch`, `claim-horizon-mismatch`, `claim-model-mismatch`,
`missing-measurement`, `measurement-unavailable`, `measurement-from-future`,
`non-direction-side-selector`, `unknown-operator`, `duplicate-claim`, and
`condition-budget`. The error carries the JSON path and the claim identity.

## 9. Compatibility and deprecation

- `v1` parses and produces the same decisions as before this contract.
- `v11` is additive: a `v11` file never falls back to `v1` semantics.
- A new coupled evidence run should reject `v1` with
  `strategy-schema-requires-typed`; this enforcement is pending because current
  v4/v5 test fixtures still use `v1`. It must not rewrite the historical file.
- The `compression_bracket` engine remains `v1`-compatible and is out of scope
  for typed conditions; it never chooses a side in the strategy.
- The strategy pack path uses the same parser and the same `v11` rules.

## 10. Non-goals

This contract does not add an expression language, a fitted score, a statistic,
a new indicator, a sizing rule, a quantity, cash, fees, or P&L to the strategy.
It does not change execution or portfolio behavior. It does not authorize an
RVOL strategy run, a claim acceptance, a data admission, or a baseline.

## 11. Verification

- Parser tests: accepted A/B direction and measurement claims pass; C, D,
  legacy, pending, retired, superseded, unknown, subject-mismatch, unit,
  timeframe, horizon, and model mismatches fail with named errors.
- Side tests: a magnitude-only entry, a measurement-only entry, and a
  context-only entry are rejected at parse and engine boundary; a direction
  claim plus measurement filter passes.
- Projection tests: only declared claims are present; a null, absent, stale, or
  future value fails closed; units/timeframe/horizon/model metadata match.
- Causality tests: appending or truncating later bars does not change an earlier
  decision; determinism tests compare decision bytes across repeated runs.
- Compatibility tests: `v1` fixtures remain byte-identical; `v11` never silently
  falls back.
