# Indicator and Parameter Registry

- Date: 2026-11-03 (UTC)
- Updated: 2027-01-01 for registry `2027-01-07.1` and `model:price-core@2027-01-07`: corrects `chaikin_oscillator` zero-range/missing-volume AD null semantics through the shared accumulation/distribution line and `confirmed_pivot_rejection` latest confirmed high/low selection with bearish high rejection precedence on a same-bar tie (AUD-2027-01-01-07/-08); prior 2027-01-01 for registry `2027-01-06.1` and `model:price-core@2027-01-06`: corrects retest invalidation ordering on missing/zero ATR, side-specific ELPM pressure denominators, and event deduplication primary/availability preservation (AUD-2026-12-31-01/-14/-15); prior 2026-12-31 for registry `2027-01-05.1` and the liquidity/ELPM unification: `anchored_price_activity` moves to `liquidity` with four derived pressure readings, `signal.liquidation_pressure_imbalance` (192/95), three fixed parameters, and pending claims `CLM-0465`/`CLM-0466` under `model:liquidity@2026-12-31` (88 indicators, 188 active events, 466 claims, 169 parameters); prior 2026-12-31 for registry `2027-01-04.1` and the `model:price-core@2027-01-05` edition: requires `level.profile_va_reentry` close inside `[VAL, VAH]`, publishes crossed boundary/band primary and close reference for `signal.ichimoku_cloud_break` and `signal.bollinger_breakout`, bumps `volume_profile`, `ichimoku`, `bollinger_bands`, and affected event revisions, and preserves the prior record; 2026-12-30 for registry `2027-01-03.1` and the `model:price-core@2027-01-04` edition: fixes `signal.cmf_cross` direction to follow the cross instead of the candle body, keys measured-move target state and once-per-target hit emission by numeric target price, bumps `cmf`, `measured_move_targets`, `signal.cmf_cross`, `signal.measured_move_target_hit`, and `level.measured_move_target_test` revisions, and preserves the prior record; 2026-12-30 for registry `2027-01-02.1` and the `model:price-core@2027-01-03` edition: makes `level.vwap_cross` strict on equality, publishes neutral direction `0` for zero transitions of `signal.vwap_slope`, `signal.obv_slope`, and `signal.profile_skew`, bumps `vwap`, `obv`, `volume_profile`, and affected event revisions, and preserves the prior record; 2026-12-29 for registry `2027-01-01.1` and the `model:price-core@2027-01-02` edition: makes session value-area acceptance emit once per streak, clarifies Fibonacci reaction episode wording, bumps `volume_profile` and affected event revisions, and preserves the prior record; 2026-12-28 for registry `2026-12-31.1` and the `model:price-core@2027-01-01` edition: fixes previous-bar band ATR evaluation and missing-ATR reaction/break episode expiry, bumps the affected event revisions, and preserves the prior record; 2026-12-28 for registry `2026-12-30.1` and the `model:price-core@2026-12-31` edition: fixes Fibonacci leg-identity event state and session-boundary profile event semantics, adds indicator claims `CLM-0463`..`CLM-0464`, and preserves the prior record; 2026-12-29 for registry `2026-12-29.2` and the `model:price-core@2026-12-30` edition: adds range-aware volume-profile scopes, volume nodes, naked POCs, and session/composite profiles with seven new events; adds multi-leg Fibonacci retracements, extensions, confluence, reactions, breaks, and invalidation with five new events; twelve fixed parameters and twelve claims `CLM-0451`..`CLM-0462`; existing history: 2026-12-28 for registry `2026-12-29.1` and the `model:price-core@2026-12-29` edition: adds seven diagnostic `balance_price` derived readings, the diagnostic `level.balance_price_test` event, two fixed parameters, and claim `CLM-0450` while keeping the constructs not strategy-readable; 2026-12-28 for registry `2026-12-28.1` and the `model:price-core@2026-12-28` edition: adds the diagnostic `balance_price` volume-profile median reading and claim `CLM-0449` without events, new parameters, or strategy eligibility; 2026-12-25 for registry `2026-12-25.1` and the `model:price-core@2026-12-25` edition: strict measured-move state and single target-hit, opening-range completion gating, strict zero-cross signs, registered `band_atr` for equal-highs/lows, missing-RVOL suppression for profile VA breakout, and revised changed-indicator implementation revisions; 2026-12-24 for registry `2026-12-24.1` and the `model:price-core@2026-12-24` edition: event-level dependency inputs, explicit VWAP precedence, diagnostic claim/ownership rules, indicator-event ownership, and revised changed-indicator implementation revisions; 2026-12-20 for ELPM: registry `2026-12-20.1`, 87 indicators, 174 active events, 448 validation claims and 448 claim-contract records, 152 parameters, diagnostic claim `CLM-0448`, and the additive typed sparse indicator output contract; 2026-12-19 for the gap-closure contracts: 86 indicators, 174 active events, 447 validation claims and 447 claim-contract records, six contract schemas (indicator, event, claim, evidence, model-portfolio, computation-identity), and complete four-dimensional claim relationships; 2026-12-18 for the remaining 14 model-wave protocols and 147 registered typed protocol/support claims (`CLM-0301`..`CLM-0447`); 2026-12-17 for wave-two candidate-model indicators and 145 fixed/configurable parameters; 2026-12-16 for immutable validation-claim identities and history
- Status: Current; populated 2026-11-03; CI check: `qr-governance check --checker registry`
- Contract: [`docs/model/2026-12-17/multi-model-contracts.md`](../model/2026-12-17/multi-model-contracts.md) and [`docs/model/2026-12-17/claim-contract.md`](../model/2026-12-17/claim-contract.md)
- ADR: [`docs/adr/2026-11-03/flat-indicator-event-model.md`](../adr/2026-11-03/flat-indicator-event-model.md)

## 1. Purpose

The registry is the single documented index of every indicator, event, source
code, and behaviour-affecting parameter in the model, execution,
portfolio, and benchmark contracts.

If a number can change a model value, an event, a strategy decision, a fill, a
position, or a reported result, it belongs here. A number that is not in the
registry must not affect the model or an approved strategy.

The registry is documentation and validation metadata. It is not a
user-editable runtime configuration source. The spec parser embeds it at compile
time so event identifiers and roles cannot drift from the published registry.
The engines read their JSON configs; the registry checks that those configs and
the code defaults agree with the documented contract.

## 2. Files

```text
docs/registry/
  README.md          this guide
  schema.json        JSON Schema for the registry file
  indicators.json    indicators, events, parameters, and codes
  validation.json    immutable typed claim records with append-only history
  verification.json  one evidence map per active indicator and event
  contracts.json     indicator, event, and claim contract records
  claim-relationships.json  four-dimensional claim relationship registry
  indicator.schema.json, event.schema.json, claim.schema.json, evidence.schema.json
  model-portfolio.schema.json, computation-identity.schema.json
  indicators.md      generated human-readable table
  model-golden-lock.json  model identity, registry version, and golden fixture digest lock
  model-freeze-exceptions.json  dated human-approved future-dated freeze exceptions
  history.md         current-vs-history boundary after the 2026-12-12 reset
```

`model-freeze-exceptions.json` is the sole allowlist for future-dated model
editions and registry versions; the `model-dates` gate rejects undeclared
future dates, future claim dates, future approval dates, and duplicate
same-line same-day freezes. The current decision record is
[`docs/governance/2027-01-01/fresh-whole-project-audit-model-freeze-approval.md`](../governance/2027-01-01/fresh-whole-project-audit-model-freeze-approval.md);
earlier approvals remain historical, including
[`docs/governance/2027-01-01/whole-project-audit-model-freeze-approval.md`](../governance/2027-01-01/whole-project-audit-model-freeze-approval.md)
and [`docs/governance/2026-12-29/future-dated-model-freeze-approval.md`](../governance/2026-12-29/future-dated-model-freeze-approval.md).

`indicators.json` is the source of truth. `indicators.md` is generated from it
and is never edited by hand. `apps/web/src/lib/labels.generated.ts` and
`crates/quantrule-shell/src/output/labels_generated.rs` are generated from the
same file by `qr-governance labels generate`; `qr-governance check --checker
labels` fails the gate when either checked-in client table drifts.

## 3. Entry types

### 3.1 Indicator

| Field | Meaning |
|---|---|
| `id` | Stable snake_case identifier, e.g. `ema` |
| `code` | Stable numeric indicator code |
| `name` | Human name |
| `taxonomy` | Reporting label: `trend`, `momentum`, `structure`, `progression`, `volatility`, `volume`, `participation`, `flow`, `price_action`, `path`, `cross_asset`, `session`, `calendar`, `risk`, or `liquidity` |
| `role` | `signal`, `context`, or `diagnostic` |
| `claim` | One falsifiable sentence the validation harness tests |
| `formula` | The exact formula or a reference to the contract section |
| `inputs` | Candle fields and other readings the indicator consumes |
| `parameters` | Parameter entries, including fixed constants |
| `outputs` | Published readings and states |
| `availability` | First valid bar and any confirmation delay |
| `events` | Event IDs the indicator can produce |
| `tests` | Required test classes; active indicators and events declare `property` in addition to their golden/causality/determinism/edge evidence |
| `status` | `active`, `planned`, `retired`, or `experimental` |
| `implementation_revision` | Model implementation revision included in the dependency fingerprint; update when the indicator implementation changes without altering its formula contract |

### 3.2 Event

| Field | Meaning |
|---|---|
| `id` | Stable identifier, e.g. `level.break` |
| `code` | Stable positive event identity, unique across every event |
| `event_type` | 1 Level, 2 Divergence, 3 Signal |
| `subtype` | Numeric subtype |
| `source` | Numeric primary source code |
| `sources` | Optional source aliases; the model may emit the event on any listed source |
| `indicator` | Owning indicator ID |
| `role` | `signal`, `context`, or `diagnostic` |
| `claim` | One falsifiable sentence, or `none` for a descriptive event |
| `formula` | The exact arithmetic condition that emits the event; required and non-empty |
| `parameters` | Parameter IDs that shape the event |
| `precedence` | Events it suppresses on the same bar, if any |
| `tests` | Required test classes; active indicators and events declare `property` in addition to their golden/causality/determinism/edge evidence |
| `status` | `active`, `planned`, `retired`, or `experimental` |

`code` is the runtime identity. Several events may share a type, subtype, and
source, but no two events share a code. A retired code is never reused. The model
publishes the code in every event record, and the spec filters, counts, and votes
by it.

### 3.3 Parameter

| Field | Meaning |
|---|---|
| `id` | Stable identifier, e.g. `events.level.test_atr` |
| `path` | Config path, e.g. `defaults.events.level.test_atr` |
| `type` | `integer`, `number`, `boolean`, `string`, `array<...>`, or `object` |
| `default` | Default value; must match the code |
| `min`, `max`, `enum` | Allowed range or set, when applicable |
| `unit` | `bars`, `records`, `fraction`, `atr`, `seconds`, `bps`, `currency`, `period`, or `none` |
| `configurable` | `true` when a run config may change it; `false` for a fixed formula constant |
| `affects` | `model`, `policy`, `execution`, `portfolio`, or `benchmark`; the registry currently uses `model`, `execution`, `portfolio`, and `benchmark` |
| `status` | `active`, `planned`, `retired`, or `experimental` |

A fixed formula constant is listed with `configurable: false`. It is documented
so a reader can find it, but it is not a tuning knob. A `configurable: true`
parameter must be accepted by a config parser and recorded in the run
provenance.

### 3.4 Codes

`codes` records the stable numeric registries: event types, event subtypes,
sources, roles, scales, target bases, lifecycle, stages, and unavailable reasons.
A code is never reused after retirement. The 2026-12-17 wave extends source
codes to 94; signal subtypes run 1–25.

## 4. Role and claim rules

- `signal`: claims a forward behavioural edge. It may be used in a strategy only
  after an A/B grade from the model validation gate. A C grade is allowed only as
  one explicit human-approved hypothesis.
- `context`: conditions or modulates another measurement. It may filter a
  strategy decision, but it cannot be the sole entry signal.
- `diagnostic`: descriptive only. It is never readable by a strategy.

Every indicator and event carries a claim string. A `signal` or `context`
indicator or event has a falsifiable forward claim. A `diagnostic` indicator
carries a descriptive measurement claim only, never a tradeable claim, and it is
never strategy-readable; a `diagnostic` event has `claim: "none"`.

### 4.1 Validation claims

`validation.json` carries immutable claim records with append-only history.
The current schema is `quantrule.validation/v3` (migrated from `v2` on
2026-12-16; historical replaced claims remain as `superseded` records). The
registry holds 466 records: 208 migration records, 26 RVOL characterization
claims `CLM-0209`..`CLM-0234` registered on 2026-12-16 for
`model:price-core@2026-12-16`, 7 wave-one claims `CLM-0235`..`CLM-0241`, 47
wave-two construct claims `CLM-0242`..`CLM-0288`, 12 trend-wave premise/target
claims `CLM-0289`..`CLM-0300` registered on 2026-12-17, 147 remaining-wave
protocol/support claims `CLM-0301`..`CLM-0447` registered on 2026-12-18,
diagnostic ELPM claim `CLM-0448` registered on 2026-12-20, diagnostic
`balance_price` claim `CLM-0449` registered on 2026-12-28, diagnostic
`level.balance_price_test` claim `CLM-0450` registered on 2026-12-28, and twelve
range-aware volume-profile / multi-leg Fibonacci event claims
`CLM-0451`..`CLM-0462` registered on 2026-12-29; `CLM-0463`..`CLM-0464` registered on 2026-12-28; pending predictive claims `CLM-0465` (indicator magnitude) and `CLM-0466` (event direction) registered on 2026-12-31 under `model:liquidity@2026-12-31`. The ELPM indicator `anchored_price_activity` moves to the `liquidity` line; its historical `CLM-0448` diagnostic claim remains immutable and the line carries the additive typed sparse distribution contract plus derived pressure readings and event 192. The
remaining-wave claims and closed programme dispositions are recorded in
`docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md`; no pending,
retired, legacy, or non-accepted claim is eligible until a human acceptance
event records an accepted A/B state.
Each
record has `claim_id` (`CLM-<digits>`), `subject`, `kind`, an immutable
`definition` bound by `definition_sha256`, and `history` events
(`registered`/`migrated`, `validation_recorded`, `accepted`, `retired`,
`superseded`, `decision_recorded`). The latest event determines
`predictive_status`, `trust_grade` (`A`/`B`/`C`/`D` or null), and
`acceptance_status` (`not_accepted`/`accepted`/`retired`/`superseded`). A claim
is **typed**: `direction`, `magnitude`, `risk`, `context`, `structure`,
`diagnostic`, or the migration value `legacy`.

| Claim type | Required fields | Target |
|---|---|---|
| `direction` | `horizon_bars`, `target_atr`, `stop_atr`, `baseline`; `source_column` and `notes` for an indicator-state claim | Sign of the forward path or barrier outcome |
| `magnitude` | `horizon_bars`, `metric`, `baseline`; `source_column` for an indicator; optional `expected_direction` | Absolute return, range, MFE/MAE, or continuation |
| `risk` | `horizon_bars`, `metric`, `calibration`; `source_column` for an indicator | Realized range, downside, tail loss, or drawdown |
| `context` | `horizon_bars`, `metric`, `target_claim`, `state_column` or `state_all` | Change in the target claim's effect |
| `structure` | `horizon_bars`, `metric`, `baseline` | Path reaction at a level or progression reference |
| `diagnostic` | `primary_outcome: "none"`, `predictive_status: "not_applicable"` | No tradeable claim |

Every claim carries `construct_tests` and `construct_status`. The cited test
must exercise the condition and, for an event, name the event's registered code
constant; a family test that cannot emit the event does not satisfy the claim.

A `direction` claim is not inferred from the `signal` role. A `participation` or
`volatility` event is not silently evaluated as a direction claim. An indicator
state direction claim requires a registered `source_column` and a written
`notes` rationale. A context claim conditions on a signal or context subject
(never a diagnostic), and `state_all` clauses are conjunctive value/bound,
`match_prediction`, `oppose_prediction`, `match_column`, or `oppose_column`
conditions. Event magnitude/risk claims may filter entries by one reading at the
available bar; indicator risk keeps its rank/ratio calibration while event risk
uses the directional effect, corrected bound, randomization control, and
declared coverage.

A claim definition also binds `source_version`, `model_version`, optional
`units`, `timeframes`, `preregistration`, `data_partitions`, and
`validation_results`. `target_claim` references a registered `claim_id`.

Only a claim whose latest history state is `accepted` with `trust_grade` `A` or
`B` and `predictive_status: "pass"` is eligible for ordinary strategy
consumption. Grade `C` is diagnostic-only; grade `D`, legacy, pending, retired,
superseded, and unaccepted claims are ineligible. An evaluator result never
auto-accepts a claim; acceptance and trust grade are recorded history events.

`legacy` is a migration state, not a claim. It keeps
`predictive_status: "pending"` and cannot be cited by a model baseline or a
strategy. Every new or modified claim is typed and receives a `claim_id`.
`predictive_status: pending` is honest and allowed; it means the construct is
covered but the forward claim has not been tested. It is never counted as a
pass. The contract is [`typed-claims.md`](../model/2026-12-14/typed-claims.md).

The compiled model registry maps each active indicator/event definition to one
candidate domain-model line by taxonomy; indicator definitions are shared
registry/library objects, while events and claims have one owning domain model.
The claim relationship registry is `docs/registry/claim-relationships.json`
(primitive family, related claims, dependency classification, computation
dependencies, semantic overlap, evidence dependence, and composition policy).
Every `evidence_dependence` entry uses structured `scope=...;condition=...;evidence=...`
fields pointing to an existing repository evidence path; pending placeholders
are rejected and final WP5 closure scopes are recorded in
`docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md`.
The contract is [`model-portfolio.md`](../architecture/model-portfolio.md); the
generated catalog is in `crates/quantrule-model/src/portfolio.rs` and its build
generator. Active registry events also carry `implementation_revision`; claim
contract records in `contracts.json` are synchronized with
`claim-relationships.json` and checked field-for-field by the governance
checker. Historical legacy `price-core` claim records are explicitly exempt
from the modern charter completeness rule and remain ineligible for strategy
selection. `verification.json` requires the `property` class for every active
indicator and event, citing the deterministic `domain_properties` tests.

## 5. CI checks

`qr-governance check --checker registry` enforces:

1. The registry root and the per-entry required keys agree with `schema.json`,
   and `schema.json` rejects additional properties.
2. Indicator, event, source, and parameter IDs are unique.
3. Event codes are unique, match `crates/quantrule-model/src/events/codes.rs`,
   and `REGISTRY_VERSION` matches `crates/quantrule-model/src/lib.rs`.
4. Every `configurable: true` parameter has a default config owner; a `fixed`
   parameter is documented but not configurable.
5. Every code default matches the registry default.
6. Every event source is a registered indicator or series; every event-level
   `inputs` entry names an active indicator.
7. Every indicator's `events` list names only events that name that indicator
   as their owner; every indicator claim is descriptive (never `"none"`); every
   `signal`/`context` event has a descriptive claim and at least one validation
   test kind; every `diagnostic` event has `claim: "none"`.
8. `indicators.md` is a current generation of `indicators.json`.

The `model-contracts` checker validates the four separate indicator, event,
claim, and evidence schema files, the complete bounded contract records in
`docs/registry/contracts.json` (every active indicator/event and every
non-legacy claim, with no foreign schema fields), derived claim ownership, and
the complete four-dimensional claim relationship registry. The check fails on
drift; it is not a warning. `qr-governance check --checker validation`
additionally resolves every `construct_tests` entry to a Rust function name and,
for an event, proves the cited test reaches the event code.

### 5.1 Verification evidence

`verification.json` maps every active indicator and event to the eleven evidence
classes: formula, causality, determinism, golden, edge, availability,
no-double-count, precedence, math, spec, and emitter. Each class carries a
scope:

- `row` — the test names the row's indicator or event;
- `family` — the test exercises the family that contains the row;
- `tool` — a repository gate covers every row;
- `n/a` — the class does not apply.

`qr-governance check --checker verification` rejects a missing class, an unknown scope, a
missing Rust test, a row scope that does not name its row, or an unknown tool
gate. `family` means family-level evidence; it is not displayed as per-row
proof.

## 6. Scope

The registry covers **behaviour-affecting parameters**. It does not list syntactic
literals such as array indices, `0`/`1` comparisons, loop bounds, or JSON field
names. The test is: if changing the number changes an output or a decision, it is
in the registry.

## 7. Adding an indicator

The full implementation process is
[`docs/workflows/model-change.md`](../workflows/model-change.md). The research
process that justifies the indicator is
[`docs/workflows/model-research.md`](../workflows/model-research.md).

1. Add the contract section and the registry entry together.
2. Add the numeric codes and the source.
3. Add the event definitions and their claims.
4. Add golden, causality, determinism, and edge-case tests.
5. Add the validation plan and the pre-registered outcome.
6. Run `qr-governance check --checker registry`.
7. Add the construct tests and the validation claim in `validation.json`.
8. Run `qr-governance check --checker validation`.
9. Update the generated Markdown.

An indicator with role `diagnostic` is descriptive only and cannot enter a
strategy.
