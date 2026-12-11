# Tutorial — The Shell as a Gateway Client

- Date: 2026-11-14
- Status: Current in v2.0.2
- Audience: operator, agent, reviewer
- Related: [`command-surface.md`](../../architecture/command-surface.md),
  [`http-api.md`](../../architecture/http-api.md)

The shell is a thin client over `quantrule.api/v1`: it parses a command, usually
makes one gateway call, and prints the result. Every command accepts `--token`,
`--json`, `--color`, and `--plain`; `--profile` is global except on `profile use`. The manual command
reference lists every command; this is a tour of the core families.
```bash
export QUANTRULE_API_URL=http://localhost:8080/api/v1
export QUANTRULE_HOME="$HOME/.quantrule"
```
## 1. Connection and profiles
```bash
quantrule health
quantrule profile list
quantrule profile create "Research Lab"
quantrule profile use research-lab
quantrule health --profile default
```
`profile create` derives a lowercase, hyphenated id unless `--id` names one.
`profile use` stores the local default only after the gateway lists it. The
`--profile` flag overrides the stored value and is never written.

## 2. Datasets and configs

```bash
quantrule dataset list
quantrule dataset upload candles.csv --name btc-1m
quantrule dataset upload candles.csv --tolerant
quantrule dataset show <data_version>
quantrule config list
quantrule config show <config_id>
quantrule inspect candles <data_version>
quantrule inspect timeframes <data_version>
quantrule inspect events <data_version> --timeframe 5m
```

The gateway owns the hash and the upload limit; the shell never constructs a `data_version`.
## 3. A run

```bash
quantrule run submit <data_version> <config_id>
quantrule run submit <data_version> <config_id> --model-artifact <model_artifact_id>
quantrule run status <run_id>
quantrule run email <run_id>
quantrule run list --status succeeded --limit 20
quantrule run fetch <run_id> ./bundle
quantrule verify <run_id>
quantrule run cancel <run_id>
```

`run submit --model-artifact` reuses a succeeded model stage as the frozen model
input. The run record shows the artifact id; strategy, execution, and portfolio
are recomputed, and the model bytes and canonical digest must equal a full run.
`run fetch` writes each named artifact and checks its size and SHA-256 against
the run record before writing it. `verify` prints the digest the gateway
recorded; it does not recompute it. A failed call keeps its stable code:

```text
error: run.not_found: run is unknown
```

## 4. A model stage

```bash
quantrule stage run model <data_version> <config_id>
quantrule stage list --kind model --status succeeded --limit 20
quantrule stage show <stage_run_id>
quantrule stage events <stage_run_id> --timeframe 5m
quantrule stage fetch <stage_run_id> ./stage-bundle
quantrule stage cancel <stage_run_id>
quantrule stage delete <stage_run_id>
```

A stage is diagnostic: `stage show` prints `evidence: false`, and the artifact
is never a run, a baseline, or a canonical digest. `stage events` filters the
published `events.csv` and `report.json` without computing a model value;
`stage fetch` checks every artifact against the stage record before writing it.

## 5. A strategy stage

```bash
quantrule stage run strategy <model_artifact_id> <config_id>
quantrule stage show <stage_run_id>
quantrule stage explain <stage_run_id> --bar 12
quantrule stage explain <stage_run_id> --bar 12 --json
quantrule stage fetch <stage_run_id> ./strategy-bundle
```

`stage run strategy` names the `model_artifact_id` a succeeded model stage
published; the server derives the dataset from that upstream stage. The stage
artifact is only `decisions.ndjson`, `summary.txt`, and `provenance.json`. It
carries no fills, cash, P&L, exposure, drawdown, or canonical digest, and it is
never evidence. `stage explain` selects the published record whose `bar_index`
matches `--bar`; it does not recompute the decision.

The strategy simulates its own position. The coupled backtest passes the
position execution actually holds, so a rejected entry can make the standalone
decision sequence differ from the coupled run. That divergence is deliberate:
stage decisions never feed a backtest.

## 6. A portfolio stage

```bash
quantrule stage run portfolio <decisions_artifact_id> <config_id>
quantrule stage show <stage_run_id>
quantrule stage fetch <stage_run_id> ./portfolio-bundle
```

`stage run portfolio` names the `decisions_artifact_id` a succeeded strategy
stage published; the server derives the dataset and model identity from that
upstream stage. The artifact carries two prefixed bundles: `execution/` with
`orders.csv`, `fills.csv`, `rejections.csv`, `summary.txt`, and
`provenance.json`, and `portfolio/` with `trades.csv`, `equity.csv`,
`funding.csv`, `risk_events.csv`, `metrics.json`, `summary.txt`, and
`provenance.json`.

The stage replays the frozen decisions through execution and portfolio
accounting. `stage show` lists the artifacts; `stage fetch` is the CLI
inspection path for the published `portfolio/metrics.json`, including fees,
funding, drawdown, and exposure. The published P&L is diagnostic accounting, not
an accepted result; it carries no canonical digest and is never evidence or a
baseline. A coupled backtest recomputes strategy, execution, and portfolio.
## 7. Simulation research

```bash
quantrule simulation create \
  --premise "a higher low into a confirmed level holds" \
  --bundle <simulation_digest> --inputs "EMA stack and RSI zone" \
  --seed 7 --criteria "good entry within five bars"
quantrule simulation list --status marking
quantrule simulation show <sim_id>
quantrule simulation windows <sim_id>
quantrule simulation series <sim_id> --chart 0 --candles 200 --context-bars 50
quantrule simulation chart <sim_id> --chart 0 --candles 200 --context-bars 50 --out chart.svg
quantrule simulation meta <sim_id> --origin human
quantrule simulation mark <sim_id> --chart 0 --bar 80 \
  --action entry --quality good --side long --note "higher low"
quantrule simulation marks <sim_id> --origin human
quantrule simulation review <sim_id>
quantrule simulation unmark <sim_id> <mark_id>
quantrule simulation oracle <sim_id>
quantrule simulation check <sim_id>
quantrule simulation check show <sim_id>
quantrule simulation exit-lab <sim_id> --horizon-bars 60 --cost-bps 6
quantrule simulation decide <sim_id> test --note "the rule is testable"
```
The `--bundle` is the `simulation-1m.json` sha256; the same premise, inputs, seed, and criteria produce the same `inputs_digest`; a decision closes marking. The bundle is continuous: the marking window
is a viewport and context is read-only. `simulation chart` writes the numbered
SVG; `simulation meta` prints the rows and cells; the exit lab describes, never an edge.
## 8. Research ledger
```bash
quantrule research validate --tier model --hypothesis "a retest holds" --partition model_dev \
  --data-version <data_version> --config <config_id> --code-commit <commit> \
  --green-criteria '{"criteria":[{"metric":"profit_factor","operator":"gte","target":1.2,"unit":"ratio"}]}'
quantrule research create --tier model --hypothesis "a retest holds" --partition model_dev \
  --data-version <data_version> --config <config_id> --code-commit <commit> \
  --green-criteria '{"criteria":[{"metric":"profit_factor","operator":"gte","target":1.2,"unit":"ratio"}]}'
quantrule research submit <improvement_id>
quantrule research list --tier model
quantrule research show <improvement_id>
quantrule research compare <improvement_id> --baseline <baseline_id>
quantrule research decide <improvement_id> --decision accepted --note "criteria passed" --confirm-consequence
quantrule baseline list
quantrule baseline show model
quantrule invalidation list
```
An improvement run is a coupled pipeline run; the config must carry a strategy.
`research validate` applies the same config, partition-window, manifest, and
structured-criteria rules without writing a record. A `portfolio_holdout`
request needs `--confirm-holdout`; `accepted` needs a succeeded run, canonical
digest, and `--confirm-consequence`. `research show` links a succeeded digest
lazily. A stage artifact is never a pipeline run or a baseline; a historical
baseline returns null values.
## 9. Help and JSON
```bash
quantrule overview
quantrule help
quantrule help run submit
quantrule help all
quantrule help glossary
quantrule help workflows
quantrule run status <run_id> --json
```
`--json` prints the gateway value, so an agent reads the contract shape rather than parsing the human table.
## Failure you should be able to explain

| Symptom | Cause |
|---|---|
| `profile.not_found` | The header names a profile the gateway does not have |
| `run.not_found` | The run id is unknown in this profile |
| `config.invalid` | The config failed validation, or the id is unknown |
| `simulation.check_incomplete` | Fewer than 30 events, or an unmarked window |
| `research.conflict` | A duplicate submit/decision, or an accepted decision without a succeeded run and digest |
| `cannot reach the gateway` | `QUANTRULE_API_URL` is wrong or the stack is down |
