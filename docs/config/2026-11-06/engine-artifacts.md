# Engine Artifacts — Stage Inputs, Outputs, and Provenance

- Status: Current; approved 2026-11-06; updated 2026-11-16 for the gateway run path
- Applies to: the artifact set a submitted run writes and the data inspection commands
- Related: [`command-surface.md`](../../architecture/command-surface.md),
  [`qualification-criteria.md`](qualification-criteria.md),
  [`run-v4-strategy.md`](../2026-11-13/run-v4-strategy.md),
  [`price-core.md`](../../model/2026-12-12/price-core.md),
  [`model-research.md`](../../workflows/model-research.md),
  [`strategy-research.md`](../../workflows/strategy-research.md),
  [`portfolio-research.md`](../../workflows/portfolio-research.md)
- Claim type: artifact contract; no model, strategy, or edge claim.

## 1. Rules

An artifact is the handoff between two stages. It is data, not a decision that
belongs to another stage.

1. **One artifact set per run.** A submitted run writes one content-addressed
   artifact set; each stage contributes its own directory and `provenance.json`.
   A duplicate submission returns the existing run. The target is owned by the
   run, never inferred from the clock or a client path.
2. **Records and identity are separate.** The data files carry records; the
   provenance file carries the data version, configuration identity, code
   revision, source artifacts, and seed.
3. **Deterministic bytes.** Field order, row order, number formatting, and file
   order are fixed. No artifact carries a wall-clock timestamp. The same input,
   configuration, and data version produce the same bytes.
4. **Missing is null.** A measurement that is unavailable is `null` with a stable
   reason code where the schema defines one. It is never zero, an empty string,
   or a label that hides the absence.
5. **No cross-stage vocabulary.** A model artifact carries no strategy decision,
   fill, cash, or P&L. A strategy artifact carries no fill, cash, or P&L. An
   execution artifact carries no cash, equity, or P&L. A portfolio artifact
   carries no qualification verdict. An analytics artifact carries no verdict.
6. **No hidden recomputation.** A stage reads the artifact it is given. It does
   not silently recompute an upstream stage to avoid a missing input. When it
   must read candles for its own mechanics, the provenance names that source.
7. **One meaning per field.** A field name keeps its meaning across stages.
   `bar_index` is the zero-based position in the stage's series; `time` is a UTC
   Unix second; `available_bar` is the first bar on which the value was knowable.

## 2. Common provenance

New stage bundles use `quantrule.stage-provenance/v1`:

```json
{
  "schema": "quantrule.stage-provenance/v1",
  "stage": "strategy",
  "artifact": "decisions",
  "data_version": "dukascopy-bid-eurusd-m1-2025",
  "config_id": "sha256:...",
  "code_commit": "unknown",
  "source_artifacts": [
    {
      "stage": "model",
      "artifact": "model",
      "schema": "quantrule.provenance/v1",
      "data_version": "dukascopy-bid-eurusd-m1-2025",
      "config_id": "sha256:..."
    }
  ],
  "seed": null,
  "period": { "from": "2025-01-01", "to": "2025-12-31" }
}
```

| Field | Rule |
|---|---|
| `schema` | `quantrule.stage-provenance/v1` for new stage bundles. |
| `stage` | `data`, `model`, `strategy`, `execution`, `portfolio`, `backtest`, `qualification`, or `analytics`. |
| `artifact` | The bundle name, such as `decisions`, `fills`, `portfolio`, `backtest`, `qualification`, or `metrics`. |
| `data_version` | The input candle identity, copied from the run configuration or the source artifact. |
| `config_id` | A stable fingerprint of the files that configured the stage. It is never a resolved absolute path. |
| `code_commit` | The source revision supplied by the build. `unknown` when the build does not supply one; never read from the clock or a remote. |
| `source_artifacts` | Every stage artifact consumed, with its stage, artifact name, schema, data version, and config identity. |
| `seed` | The explicit seed when the stage uses randomness; `null` otherwise. A run that uses randomness without a seed is invalid. |
| `period` | The requested date range, as written. It is identity, not a clock reading. |

The existing model bundle keeps its `quantrule.provenance/v1` file, which carries
`report`, `data_version`, `config_hash`, `config_files`, `config`, `period`, and
`artifacts`. Its `config_hash` is the model-input identity: the data version
label, the model config bytes, and the effective model ladder. The strategy,
execution, and portfolio files do not contribute, so a strategy-only change can
reuse the same model artifact. The model stage keeps the full config identity in
its own provenance. The model bundle does not carry `code_commit` or
`source_artifacts` today; a later stage that consumes it records those in its own
provenance. The model bundle is not rewritten by this contract.

## 3. Data stage

The data stage owns source access, normalization, timeframe construction,
ordering, and gap handling. It does not know about indicators or strategies.

| Command | Artifact | Shape |
|---|---|---|
| `dataset upload` | Dataset record | The content-addressed `data_version`, candle count, coverage, quality, and object identity. |
| `inspect candles` | Coverage summary | Counts, first and last bar, and gaps for one `data_version`. |
| `inspect timeframes` | Ladder summary | Bars and partial buckets per timeframe for one `data_version`. |

The data stage's provenance is the run configuration's `data_version`, source
path, instrument, source timeframe, and requested period. The gateway owns the
dataset object; the client sends a `data_version`, never a path. A data artifact
is not written outside the run.

The candle record is the only data shape every later stage may assume. Timeframe
construction is a data-engine responsibility; a later stage does not aggregate a
lower timeframe itself.

## 4. Model stage

The model stage consumes candles and the model configuration and publishes
numbers, nulls, and stable codes.

| Command | Artifact | Shape |
|---|---|---|
| `run submit` | Model bundle in the run artifact set | The run's `model/` directory with the files below. |
| `inspect events` | Event batch | One JSON event record per line, in availability order, for one dataset and timeframe. |

The model bundle contains:

| File | Contents |
|---|---|
| `summary.txt` | Coverage, core and extended event counts, latest readings/states/context, and progression. |
| `report.json` | The flat report envelope with numeric readings, states, levels, core and extended event counts, progression, and context. |
| `result.json` | `quantrule.model-result/v4` with the effective config and per-timeframe result. |
| `readings.csv` | Per-bar readings, states, progression, context, and extended readings. |
| `events.csv` | The registered and extended event batch in availability order. |
| `levels.csv` | Every confirmed level with occurrence and availability bars. |
| `legs.csv` | Every retained progression leg. |
| `conditions.csv` | Present for a v1 spec, or a v2 spec that declares conditions. |
| `prediction.csv` | Present for a v2 spec that declares predictions. |
| `panel.csv` | Present for a v2 spec that declares a panel. |
| `session.csv` | Present for a v2 spec that declares a session. |
| `provenance.json` | `quantrule.provenance/v1`: data version, config hash, period, config files, effective config, spec identity, and the artifact list. |

An event record carries `event_code`, `event_type`, `event_subtype_code`,
`source_code`, `timeframe_secs`, `occurred_bar_index`, `available_bar_index`,
`direction_code`, `reference_code`, `primary_value`, and `reference_value`. The
model publishes codes; the shell maps them to labels for display. The per-bar
`readings.csv` carries `macd_histogram_state` beside `macd_state`, so the
strategy stage can read a state the model result already publishes.

The model stage never publishes a label, a confidence, a composite score, a
cross-timeframe aggregate, a strategy decision, a fill, or a P&L.

### 4.1 Model ladder subset

`run.json` accepts an optional `model_timeframes` list. When present, the model
computes only those timeframes; the data engine still builds the full
`available_timeframes` ladder from the source. The list must be strictly
ascending, a subset of the data ladder, and contain the execution fill
timeframe. A strategy that reads only its execution timeframe can use this to
avoid computing unused views; the selected timeframe's model output and
provenance are unchanged. The earlier dual-design run used it to reduce a cell from
minutes to seconds.

## 5. Strategy stage

The strategy stage consumes the model bundle, a strategy configuration, and its
own position state. It publishes a decision and the as-of evidence that justified
it. It does not know the fill price, quantity, fee, cash, or P&L.

### 5.1 Gateway path

| Command | Input | Output |
|---|---|---|
| `run submit` | `data_version`, `config_id` | A queued run that computes the strategy stage. |
| `run status` | `run_id` | Stage states and provenance. |
| `run fetch` | `run_id`, directory | The run artifact set, including `<artifact>/strategy/`. |

The v4 run config names `strategy.json`; the run's strategy stage supplies the
position execution actually holds. The compression-bracket engine needs the fill
side from execution, so it is supported by the run rather than by a standalone
decision preview.

The strategy config schema is `quantrule.strategy/v1`; its contract is in
[`strategy-config.md`](strategy-config.md). This document fixes the run path and
the decisions artifact, not the rule language itself.

### 5.2 Decisions bundle

```text
<out>/strategy/
  decisions.ndjson
  summary.txt
  provenance.json
```

`decisions.ndjson` carries one object per execution bar, in ascending bar order:

| Field | Rule |
|---|---|
| `schema` | `quantrule.strategy-decision/v1`. |
| `timeframe_secs` | The execution timeframe. |
| `bar_index` | The zero-based execution bar. |
| `open_time` | The bar's UTC open time in Unix seconds. |
| `available_bar_index` | The first bar on which every input used by the decision was knowable. It is never later than the decision bar. |
| `position_before` | `flat`, `long`, or `short`; the position execution actually holds at the decision bar. |
| `position_after` | The intended position after the decision: `flat`, `long`, or `short`. |
| `decision` | `hold`, `enter`, `enter_bracket`, or `exit`. |
| `side` | `long`, `short`, or `null` for a hold. |
| `reason` | A stable decision reason code, or `null` for a hold. |
| `intent` | The entry or exit request, or `null` for a hold. |
| `atr14` | The decision bar's ATR(14), or `null`. Execution uses it to resolve an ATR-based stop; the strategy decision logic does not read it. The runner copies it from the published model bar. |
| `evidence` | The as-of references that justified the decision. |

An entry intent carries the side, the entry style (`market` or `bracket`), the
stop specification, the target specification, and the last bar on which the
intent is valid. A bracket entry carries the two boundary prices. An exit intent
carries `event_condition`, `time_stop`, or `giveback`. The strategy never sets a
fill price.

On the entry bar, OHLC cannot prove whether the bar's low or high occurred
before or after the entry trigger. A market entry or a stop entry that gaps
through its boundary is live for the whole entry bar: a bar range that crosses
the stop records a stop-out; a range that reaches the target without crossing
the stop records a take-profit. An intrabar stop entry starts its bracket on the
next bar, because the trigger itself is intrabar and the bar range cannot order
it against the trigger. The convention can reject a candidate, but it never
invents a fill or claims the intrabar order was observed.

The evidence list carries only published signal/context inputs:

| Evidence kind | Fields |
|---|---|
| `event` | `event_code`, `event_type`, `subtype`, `source`, `occurred_bar`, `available_bar`, `direction`. |
| `state` | `timeframe_secs`, `field`, `value`, `bar_index`. |

The current rule language emits event and state evidence only. A level or
progression condition would be a new approved rule-language change, not an
undocumented extension.

A diagnostic reading never appears in the evidence list. A statistical value
never appears in a decision record. The strategy input carries the published
event batch; the configuration parser and the engine reject an unregistered or
diagnostic identity, and the compression bracket is restricted to the registered
range event. A boundary test shows that a diagnostic event in the input cannot
satisfy a registered condition. The strategy input carries no raw indicator, fill,
position, cash, or P&L.

The run's strategy stage consumes the merged event set (`all_events()`),
including the core and extended events. The bundle reader re-sorts the evidence
rows by event code for display; the engines match by identity and are
order-independent. The event-composite language names only the base subtypes
`1..=7`; the compression bracket names the registered range event `(3,8,5)`.

`summary.txt` carries the counts by decision, side, and reason, the data version,
the config identity, and the model source. It carries no fill or P&L.

## 6. Execution stage

The execution stage consumes a decisions bundle, the execution configuration,
and the candles needed to resolve an order. It publishes orders, fills, and
rejections. It does not decide direction, quantity, or risk; the decision and the
portfolio sizing supply those.

Execution needs a quantity for every entry. The run's execution stage computes
the quantity with the portfolio sizing rule from the run configuration's
portfolio block at the decision-bar close, then passes it to the execution
engine. The execution engine never chooses direction or sizing, and the
portfolio engine owns cash and equity. The run sizes from the ledger's current
equity. The execution provenance records the portfolio config identity, the
sizing basis, and the fixed sizing equity when the basis is initial cash.

### 6.1 Run stage

The run's orchestration supplies the data source, the execution timeframe, and
the execution configuration. The strategy stage supplies the decision records,
including the decision-bar ATR(14) that execution needs for an ATR-based stop.
The run refuses a decision artifact whose stage or schema is unsupported, a
decision whose timeframe is not the run's execution timeframe, and a decisions
data version that does not match the run's.

A bracket entry is sized only after execution chooses the fill side. A rejected
entry does not re-run the strategy; the next bar sees the position execution
actually holds.

### 6.2 Fills bundle

```text
<out>/execution/
  orders.csv
  fills.csv
  rejections.csv
  summary.txt
  provenance.json
```

| File | Columns or contents |
|---|---|
| `orders.csv` | `order_id`, `submitted_bar`, `submitted_time`, `side`, `quantity`, `reason`, `trigger_kind`, `trigger_price`, `state`, `filled_bar`, `filled_time`, `fill_id`, `rejection_reason`. |
| `fills.csv` | `fill_id`, `side`, `quantity`, `reference_price`, `price`, `slippage`, `fee`, `bar`, `time`, `reason`. |
| `rejections.csv` | `order_id`, `bar`, `time`, `reason`. |
| `summary.txt` | Counts of orders, fills, and rejections by reason; total fee and slippage; data version; config identity. |

`fill_id` is assigned in fill order from zero. `order_id` is assigned in creation
order from zero. The order record keeps the final state; a pending order at the
end of the data is written as pending, and an order with no next bar is written
as rejected. A fill carries the reference price, the executed price after
slippage, the fee, and the bar; it carries no cash, equity, or P&L.

## 7. Portfolio stage

The portfolio stage consumes a fills bundle, the portfolio configuration, and
the marks needed to value an open position. It publishes positions, trades,
equity, funding, risk events, and performance metrics. It does not decide a
signal.

### 7.1 Run stage

The run configuration supplies the data source, the portfolio configuration, and
the mark-to-market rule. The execution stage supplies the executed trades. The
run refuses a fills artifact whose stage or schema is unsupported, and it refuses
a fills data version that does not match the run's. It marks each
execution-timeframe close and records one equity point per UTC date.

### 7.2 Portfolio bundle

```text
<out>/portfolio/
  trades.csv
  equity.csv
  funding.csv
  risk_events.csv
  metrics.json
  summary.txt
  provenance.json
```

| File | Contents |
|---|---|
| `trades.csv` | One row per closed trade: `trade_id`, `side`, `quantity`, `entry_bar`, `entry_time`, `entry_price`, `exit_bar`, `exit_time`, `exit_price`, `gross_pnl`, `execution_fees`, `commission`, `funding`, `net_pnl`, `return_fraction`, `hold_bars`, `exit_reason`. |
| `equity.csv` | One row per UTC date with a mark: `date`, `cash`, `position_value`, `equity`, `peak_equity`, `drawdown`. |
| `funding.csv` | One row per funding charge: `bar`, `time`, `rate`, `price`, `quantity`, `amount`. |
| `risk_events.csv` | One row per drawdown-limit event: `bar`, `time`, `drawdown`, `equity`, `peak_equity`, `limit`. |
| `metrics.json` | `quantrule.portfolio-metrics/v1`: initial cash, final equity, total return, realized and unrealized P&L, gross and net P&L, fees, commission, funding, max drawdown, drawdown duration, trades, wins, losses, win rate, profit factor, average trade, average hold, exposure, halt state, open position, and monthly returns. |
| `summary.txt` | A fixed-order rendering of the metrics, the data version, and the config identity. |

A metric that is undefined is `null`: win rate with no trades, profit factor with
no losses, and exposure with no marks are not zero. A monthly return with no
equity point or a zero prior equity is absent or `null`, never zero.

## 8. Run orchestration

- Status: Implemented 2026-11-06; gateway path since 2026-11-13.

`run submit` is the orchestration path, not a sixth engine. It runs the data and
model stages, then interleaves the strategy, execution, and portfolio engines so
the strategy sees the position execution actually holds. The run writes one
artifact set and preserves each stage. It adds no domain logic and hides no
stage. The execution sizes each entry from the ledger's current equity and
records `sizing_basis: ledger_current` in the execution bundle.

```text
run submit <data_version> <config_id>
run status <run_id>
run fetch <run_id> <directory>
```

```text
<artifact>/backtest/
  manifest.json
  model/
  strategy/
  execution/
  portfolio/
  provenance.json
```

`manifest.json` uses `quantrule.backtest-manifest/v1` and records the run name,
the data version, the config identity, the code revision, the seed, the stage
order, the path and content hash of every stage provenance, and the strategy
config identity. It carries no clock timestamp. The model, strategy, execution,
and portfolio directories are the stage artifacts in the same run set. The
manifest's `stages` array records each stage, its relative path, its provenance
path, and its FNV content hash. The run provenance lists the four stage source
artifacts.

## 9. Qualification stage

- Status: Implemented 2026-11-06.

The qualification stage consumes an evidence bundle and the human-owned
qualification criteria. It publishes a qualification record. It does not write
the human's acceptance decision. The criteria fingerprint is the stage
`config_id`; the backtest manifest hash is the evidence identity.

### 9.1 Run stage

The run's qualification stage consumes the evidence bundle and the criteria named
by the run configuration. It writes the qualification artifact into the same run
set. There is no standalone qualification command.

### 9.2 Qualification bundle

```text
<out>/qualification/
  qualification.json
  criteria.csv
  qualification.md
  provenance.json
```

`qualification.json` uses `quantrule.qualification-result/v1`:

| Field | Rule |
|---|---|
| `schema` | `quantrule.qualification-result/v1`. |
| `stage` | `qualification`. |
| `id` | The criteria file's `id`. |
| `verdict` | `pass`, `fail`, or `insufficient_evidence`. |
| `criteria` | One object per criterion: `id`, `dimension`, `mandatory`, `status`, `observed`, `threshold`, `operator`, `evidence_artifact`, `evidence_field`, `reason_code`. |
| `reasons` | One `criterion_id` and `code` for every criterion that is not `pass`. |
| `evidence` | The backtest manifest identity and hash, data version, config identity, code revision, period, partitions and required-partition coverage, costs, seed, sample counts, multiple-testing declaration, and stage provenance. |
| `not_applicable` | The human's not-applicable dimensions and reasons. |
| `human_decision` | `null` from the engine. The human records acceptance separately. |

`criteria.csv` carries the same criterion rows in the same order. The header is
`id,dimension,mandatory,status,observed,threshold,operator,evidence_artifact,evidence_field,reason_code`.
`qualification.md` is a deterministic rendering of the record. The verdict
semantics, the artifact field prefixes, the reason codes, and the required
dimensions are in [`qualification-criteria.md`](qualification-criteria.md).

The reader refuses a bundle whose manifest, stage provenance, portfolio metrics,
or declared cost fields are missing or malformed, and a bundle whose stage
provenance hash does not match the manifest. A missing measurement inside a
present artifact is a criterion result, not a refusal.

## 10. Analytics stage

- Status: Implemented 2026-11-06.

The analytics stage consumes result artifacts and publishes descriptive metrics
and evaluation tables. It does not produce a verdict or a strategy decision. The
shared backtest-bundle reader validates the manifest and every stage provenance
hash before a metric is read.

### 10.1 Run stage

The run's analytics stage consumes the result artifacts and writes the analytics
artifact into the same run set. There is no standalone analytics command.

### 10.2 Analytics bundle

```text
<out>/analytics/
  metrics.json
  tables/
  summary.txt
  provenance.json
```

`metrics.json` uses `quantrule.analytics-metrics/v1`:

| Field | Rule |
|---|---|
| `schema` | `quantrule.analytics-metrics/v1`. |
| `stage` | `analytics`. |
| `evidence` | The backtest manifest identity and hash, data version, config identity, code revision, period, and seed. |
| `metrics` | Trade count, win and loss counts, win rate, profit factor, average trade, average hold, exposure, drawdown and its duration, total return, initial cash, final equity, gross/net/realized/unrealized P&L, execution fees, commission, funding paid and received, net costs, halt state, monthly returns, and decision counts. |
| `null_reasons` | One stable reason code for every null metric. |
| `tables` | One entry per table: `name`, `path`, `columns`, and `rows`, in the declared order. |
| `unsupported` | The tables the evidence cannot support, with a stable reason code. |

The declared tables are `trades`, `monthly_returns`, `costs`, `decisions`,
`by_timeframe`, `equity`, `funding`, and `risk_events`. The `by_regime` and
`by_instrument` tables are not synthesized: the backtest bundle publishes no
regime label and no instrument identity, so they are recorded as unsupported
with `regime_label_not_published` and `instrument_identity_not_published`.
`tables/` carries one CSV per declared table, with a stable header and row order.

`summary.txt` is a fixed-order rendering of the metrics and the evidence
identity. No metric enters a strategy decision, and the bundle carries no
verdict, no acceptance, and no human decision.

Inferential metrics are not synthesized: the v1 result bundle carries no fold or
p-value structure. The qualification stage owns the multiple-testing declaration
and its adjusted threshold. A later evidence contract that publishes folds or
p-values can extend the analytics surface without changing the signal path.

The shell enables `serde_json`'s `float_roundtrip` feature, so a portfolio
decimal parses back to the same `f64` it was serialized from. A copied metric
therefore does not drift in the last digit.

## 11. Handoff matrix

| Consumer | Required input | Refuses when | Records in provenance |
|---|---|---|---|
| Model | Candle CSV, run config, model config | The source is malformed, the ladder is outside the model ceiling, or the period is empty. | Data version, config identity, period, config files. |
| Strategy | Model bundle, strategy config, position state | The model bundle schema or stage is unsupported, or a referenced event/state is not published. | Model bundle, data version, strategy config identity. |
| Execution | Decisions bundle, run config, execution and portfolio sizing configs | The decision schema or stage is unsupported, the timeframe is not the execution timeframe, a candle is missing, or the sizing rule rejects the entry. | Decisions bundle, data version, execution config identity, sizing config identity, sizing equity. |
| Portfolio | Fills bundle, run config, portfolio config | The fills schema or stage is unsupported, a fill is malformed, or a mark is missing. | Fills bundle, data version, portfolio config identity. |
| Run | Run config, strategy config | Any stage above refuses, or a stage writes an artifact it did not declare. | All stage artifacts and their hashes. |
| Qualification | Backtest bundle, qualification criteria | The backtest manifest is missing, a criterion names absent evidence, or a mandatory criterion has no evidence. | Backtest manifest, criteria identity, data version, partitions, costs, seed. |
| Analytics | Backtest bundle | The evidence schema or stage is unsupported, or a required table is absent. | Evidence bundle, data version, config identity. |

A consumer records the input identity before it evaluates. It does not copy an
upstream verdict into its own artifact.

## 12. Compatibility and verification

- The existing model bundle and its `quantrule.provenance/v1` file are unchanged
  by this contract. New bundles use `quantrule.stage-provenance/v1`.
- Every new artifact has a schema version. A consumer rejects an unsupported
  schema with an error that names the artifact and the expected schema.
- A run-stage test asserts the artifact file list, the header order, the row
  order, and the provenance fields.
- A determinism test runs the same submission twice and compares every artifact
  byte for byte.
- A boundary test proves a later stage cannot read a field that belongs to an
  earlier stage's private state, and that the strategy configuration/engine
  rejects a diagnostic identity; the strategy input carries no raw indicator,
  statistical value, fill, position, cash, or P&L.
- The run artifact checker proves that every stage artifact is documented and
  reachable through `run fetch`, and that no retired local command is listed as
  available.
