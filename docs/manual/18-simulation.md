# 18. Simulation

- Status: Current in v2.5.2
- Audience: operator exploring a chart-first hypothesis
- Related: [Simulation Research workflow](../workflows/simulation-research.md), [Records](19-records.md)

## Goal

Create a simulation over a recorded model bundle, select its windows, read the
chart and marks, and understand why a simulation is never evidence.

## Before you start

| Need | Value |
|---|---|
| Dataset | Development-partition candles only; never validation or holdout |
| Model bundle | A succeeded model stage whose `simulation-1m.json` SHA-256 is the bundle id |
| Config | The config that produced the bundle, for provenance |
| Profile | The profile that owns the bundle and will own the simulation |
| Stack | Healthy simulation service and gateway |

A simulation reads a recorded bundle. It does not compute a model, write a run
artifact, or produce a canonical digest. A decision closes the marking window;
it does not accept a baseline or an edge.

## Steps

| # | Shell | Browser | Expect |
|---:|---|---|---|
| 1 | `quantrule simulation create --premise "a higher low into a confirmed level holds" --bundle <digest> --seed 7 --criteria "good entry within five bars"` | Simulation → Create simulation | `sim_id` |
| 2 | `quantrule simulation windows <sim_id>` | Simulation run → Windows | The deterministic window selection |
| 3 | `quantrule simulation series <sim_id> --chart 0 --candles 200 --context-bars 50` | Simulation run → Chart | The continuous candle slice, with context outside the marking window |
| 4 | `quantrule simulation mark <sim_id> --chart 0 --bar 80 --action entry --quality good --side long --note "higher low"` | Simulation run → Mark | The server-assigned mark id |
| 5 | `quantrule simulation marks <sim_id> --origin human` | Simulation run → Marks | The human marks in order |
| 6 | `quantrule simulation unmark <sim_id> <mark_id>` | Simulation run → Remove mark | The deleted mark id |
| 7 | `quantrule simulation oracle <sim_id>` | Simulation run → Oracle | The deterministic oracle marks |
| 8 | `quantrule simulation check <sim_id>` | Simulation run → Check | The check table and verdict |
| 9 | `quantrule simulation exit-lab <sim_id> --horizon-bars 60 --cost-bps 6` | Simulation run → Exit lab | The label, check exits, windows, horizon, and cost proxy |
| 10 | `quantrule simulation chart <sim_id> --chart 0 --candles 200 --context-bars 50 --out chart.svg` | Simulation run → Download chart | The written path, bytes, and ranges |
| 11 | `quantrule simulation meta <sim_id>` | Simulation run → Meta | Windows, rows, cells, candidate, check, and unmatched count |
| 12 | `quantrule simulation decide <sim_id> test --note "the rule is testable"` | Simulation run → Decision | The decision record; marking closes |

The seed, premise, inputs, and criteria produce one `inputs_digest`. The same
values must select the same windows. A decision is a human judgment, not a model
output.

## What you see

| Field | Meaning |
|---|---|
| `sim_id` | Server-assigned simulation identity |
| `status` | `draft`, `marking`, `reviewed`, `checked`, or `decided` |
| `bundle` | The recorded `simulation-1m.json` digest |
| `inputs_digest` | The deterministic digest of premise, inputs, seed, and criteria |
| `windows` | The marking windows selected from the seed |
| `marks` | Human and oracle mark records |
| `check` | The rule check table and verdict |
| `exit_lab` | Descriptive exits under the declared horizon and cost proxy |
| `chart` | The numbered SVG over the continuous series |

## What it proves

**Diagnostic.** A simulation proves the research plane selected the declared
windows, preserved the recorded bundle, and published marks, a check, and an
exit lab. It proves no model run, no coupled backtest, no fill, no P&L, no edge,
and no baseline. It has no `run_id` and no canonical digest, and no strategy,
execution, or portfolio code may read it.

## Failure

| Code or symptom | Cause | Next action |
|---|---|---|
| `simulation.not_found` | Unknown simulation id or profile | Re-read `simulation list` |
| `simulation.mark_invalid` | Bar outside the window, schema violation, invalid UTC timestamp, unusable bracket, horizon above its documented maximum, or mark/oracle before window selection | Re-read `windows`; fix the mark, bracket, or horizon |
| `simulation.check_incomplete` | Fewer than 30 check-window events produced a row; the sample is underpowered | Use a bundle or timeframe with at least 30 events; do not mark the same small sample harder |
| `simulation.locked` | The simulation is decided | Start a new simulation; do not reopen a decided one |
| `service.unavailable` | Simulation or gateway is down | Read `health`; stop |
| Bundle hash mismatch | The recorded bytes do not match | Re-fetch the model stage; do not use the bundle |

## Related

- [Records](19-records.md)
- [Simulation Research workflow](../workflows/simulation-research.md)
- [Command reference](09-command-reference.md)
- [GUI reference](10-gui-reference.md)
