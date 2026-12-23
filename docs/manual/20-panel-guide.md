# 20. Panel Guide

- Status: Current in v2.5.2
- Audience: human reading the browser or the shell
- Scope: what each panel shows, how to read it, what its actions do, and its evidence boundary

The in-app Help screen renders the same generated guide from the client contract;
the shell `help panels` prints the same topics. A panel is presentation only: the
client never computes an indicator, a fill, or a metric.

| Panel | Purpose | How to read it | Evidence |
|---|---|---|---|
| Now | Active runs, recent results, pending decisions, baselines, freshest data | Counts are server read models; a result row opens its record | Read model |
| Dashboard | Latest or chosen succeeded run: research context, paired return/drawdown, four groups of 12 metrics, equity, monthly returns, distributions, benchmark, robustness | Green positive, red negative, yellow caution, purple evaluation; dash plus reason means unavailable; definitions open in place | Derived evaluation, not evidence |
| Datasets | Dataset identity, coverage, quality, upload | `data_version` is content identity; quality rows explain skipped input | Data preparation |
| Inspect | Candles, timeframe ladder, coverage, events | Read-only inspection; coverage is diagnostic | Diagnostic |
| Configs | Configuration records, sections, diff, submit | Strategy is human-owned; model, execution, and portfolio are contracts | Configuration |
| Packs | Strategy, execution, and portfolio definitions; signals | A pack is a definition; a signal is computed alpha | Definition, not evidence |
| Diagnostics | Model, strategy, and portfolio stage runs | Diagnostic stages never become evidence or a digest | Diagnostic |
| Backtests | Run list and the record, report, analysis, charts, trades, equity, compare tabs | A succeeded run carries the canonical digest | Evidence |
| Analysis | Trade, return, risk, risk-adjusted, benchmark, cost, statistics, exposure, regime, robustness | Each row names source, status, unit, and reason; derived values are not evidence | Derived evaluation |
| Charts | Deterministic dark SVG gallery and ZIP export | Section filter, individual SVG, or Download all; exports are self-contained and dark in both themes | Presentation |
| Simulation | Chart-first hindsight research | Human marks are judgment; the run has no output digest | Research plane |
| Programme | Premise, budget, partitions, cells, holdout | The human approves the protocol before a run | Programme record |
| Research | Pre-registration, comparison, decision, baselines | An accepted decision needs a canonical digest | Governed evidence |
| Profile | Identity, research profiles, sessions and tokens, notifications | Profile is organisational; the user/session is the security boundary | Account state |
| Connection | Gateway, services, version, image digest | Degraded keeps the stack reachable; down does not | Operations |
| Operations | Retention, cleanup, run verification | Runs and research memory are permanent | Operations |
| History | Archive and typed-confirmation erase | A protected record refuses erase | Record lifecycle |
| Help | Tabbed commands, panels, metrics, charts, colours, glossary, workflows, CLI layout, shortcuts | Search the command table and the guide | Reference |

## Screen rules

| Rule | Meaning |
|---|---|
| Guide | Every panel header has a `Guide` button; `?` opens the current panel; Help carries the full reference |
| Colour | Colour is never the only signal; a status also has a word and a glyph |
| Numbers | The gateway publishes numbers; the client maps units and labels |
| Unavailable | A missing value is null with a stable reason, never zero |
| Profile | A profile switch clears profile-scoped rows before the next read |
