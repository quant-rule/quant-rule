# QuantRule User Manual

- Date: 2026-11-23 (UTC)
- Status: Current in v2.2.1; 22 chapters
- Audience: operator, quant researcher, reviewer
- Scope: the end-to-end use of the product through the CLI and the browser
- Claim type: Behaviour Claim
- Related: [Workflow index](../workflows/README.md), [User journey](../architecture/user-journey.md), [Command surface](../architecture/command-surface.md)

## 1. What this manual is

This is the human-readable operating manual. It explains what the trader does,
which client to use, what the command prints, and what the result proves. It does
not replace the contracts: the model, config, run, and workflow documents remain
authoritative.

## 2. Chapters

| # | Chapter | File | Answers | Status |
|---:|---|---|---|---|
| 1 | First run | [01-first-run.md](01-first-run.md) | How to start a clean stack, upload a dataset, submit a run, and verify the digest | Current |
| 2 | Data | [02-data.md](02-data.md) | How to upload, inspect, admit, and version a dataset | Current |
| 3 | Model | [03-model.md](03-model.md) | How to run the model stage, read events and coverage, and reuse a model artifact | Current |
| 4 | Strategy | [04-strategy.md](04-strategy.md) | How to run a strategy stage and explain a published decision | Current |
| 5 | Portfolio | [05-portfolio.md](05-portfolio.md) | How to run execution and portfolio accounting, and read fills, costs, and drawdown | Current |
| 6 | Backtest | [06-backtest.md](06-backtest.md) | How to submit a coupled v4 or v5 run, read lineage, fetch artifacts, and verify the digest | Current |
| 7 | Improvement | [07-improvement.md](07-improvement.md) | How to pre-register, run, compare, and decide an improvement run | Current |
| 8 | Operations | [08-operations.md](08-operations.md) | Health, profiles, verification, retention, and network access | Current |
| 9 | Command reference | [09-command-reference.md](09-command-reference.md) | Every command, its arguments, output, errors, and browser control | Current |
| 10 | GUI reference | [10-gui-reference.md](10-gui-reference.md) | Every screen, tab, control, test id, and evidence badge | Current |
| 11 | Glossary | [11-glossary.md](11-glossary.md) | One term per concept | Current |
| 12 | Troubleshooting | [12-troubleshooting.md](12-troubleshooting.md) | Stable error codes, causes, and the next action | Current |
| 13 | Client access | [13-client-access.md](13-client-access.md) | Browser and CLI on Windows/Linux; macOS unsupported; same-host open/token and remote accounts over HTTPS | Current |
| 14 | Multi-host | [14-multi-host.md](14-multi-host.md) | How to place the six services on several hosts | Current |
| 15 | HA deployment | [15-ha-deployment.md](15-ha-deployment.md) | How to render, bootstrap, and check the v3 Swarm HA profile | Current |
| 16 | Observability | [16-observability.md](16-observability.md) | How to run Prometheus, Alertmanager, Loki, promtail, blackbox, node_exporter, and Grafana | Current |
| 17 | Accounts | [17-accounts.md](17-accounts.md) | Email sign-in, sessions, agents, result email preferences | Current |
| 18 | Simulation | [18-simulation.md](18-simulation.md) | How to create a simulation, read windows, marks, oracle, check, exit lab, and chart, and why it is never evidence | Current |
| 19 | Records | [19-records.md](19-records.md) | Result, evidence, governed evidence, report, email, lab, run workspace, and where each one lives | Current |
| 20 | Panel guide | [20-panel-guide.md](20-panel-guide.md) | Every panel, what it shows, how to read it, and its evidence boundary | Current |
| 21 | Metric dictionary | [21-metric-dictionary.md](21-metric-dictionary.md) | Every analysis section, metric, formula, and unavailable reason | Current |
| 22 | CLI visual guide | [22-cli-visual-guide.md](22-cli-visual-guide.md) | The shared CLI layout, semantic colour, glyphs, views, next actions, and flags | Current |

## 3. How the chapters are written

Chapters 1–8 are runnable procedures with six sections. Chapters 14–16 are
operational procedures with the same shape; chapter 13 is a client-access
procedure with Goal, supported clients, browser and CLI steps, proof, and
failure; chapter 17 is the account procedure; chapter 18 is the simulation
procedure; chapter 19 is the records and evidence reference. Chapters 9–12 are
reference tables.

- **Goal:** the trader's question in one sentence.
- **Before you start:** the profile, data, config, or artifact you need.
- **Steps:** the shell command and the browser control side by side.
- **What you see:** the printed or rendered fields that matter.
- **What it proves:** diagnostic, evidence, governed evidence, or verification.
- **Failure:** the stable error and what to do next.

A table carries the same information more clearly than prose, and
`qr-governance check --checker manual` enforces the chapter table, the
103 command rows, the screen and tab rows, and the six-section shape for chapters
1–8.

## 4. Evidence labels

| Label | Meaning |
|---|---|
| Diagnostic | A stage artifact or read-only inspection; for diagnosis only; never evidence |
| Evidence | A coupled backtest with a canonical digest; still not a baseline |
| Governed evidence | A pre-registered improvement run with a human decision |
| Verification | A clean-stack digest check; operational proof, not research |

A result is not evidence by itself. A report is a presentation of published
numbers, and an email is a delivery copy; neither is evidence. A lab is a
retired local bundle and is never current evidence. Chapter 19 defines the
record types and where each one lives.

A diagnostic artifact is never promoted by copying it into a run. The coupled
run recomputes strategy, execution, and portfolio, or reuses a frozen model
artifact and recomputes the rest.

## 5. Journey tutorials

These tutorials show the same product from nine entry points:

| Tutorial | Teaches |
|---|---|
| [The shell as a gateway client](../tutorials/2026-11-14/shell-http.md) | The core command families in one place |
| [Stage to backtest](../tutorials/2026-11-17/stage-to-backtest.md) | Model stage → strategy stage → portfolio stage → promoted run |
| [Run a backtest](../tutorials/2026-11-12/01-run-a-backtest.md) | The browser journey from upload to digest |
| [End-to-end verification](../tutorials/2026-11-17/end-to-end-verification.md) | `make up`, `make verify`, and the two-run digest |
| [Research artifacts from the client](../tutorials/2026-11-22/research-artifacts-client.md) | Pack lifecycle, signal compute/read, and run lineage |
| [Model portfolio roster and selection](../tutorials/2026-12-17/model-portfolio.md) | Model roster, claim grades, baselines, and v12 model selection |
| [Runtime observability](../tutorials/2026-11-22/runtime-observability.md) | Metrics, JSON logs, and request/trace ids |
| [Simulation](18-simulation.md) | A recorded bundle → windows → marks/oracle → check → exit lab |
| [Records and evidence](19-records.md) | Result vs evidence vs report, and where each one lives |

## 6. Status

Every chapter is `Current`: its commands, screen, and worked example exist and
the manual checker sees them. A command or screen that is not in the manual is a
documentation gap, not a hidden feature.

## 7. Related documents

- [`docs/workflows/README.md`](../workflows/README.md)
- [`docs/architecture/user-journey.md`](../architecture/user-journey.md)
- [`docs/architecture/command-surface.md`](../architecture/command-surface.md)
- [`README.md`](../../README.md)
- [`AGENTS.md`](../../AGENTS.md)
