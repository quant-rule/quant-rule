# Research Mandate — Durable Rule-Based Edge

- Date: 2026-11-04 (UTC)
- Status: Current; approved by the human as the governing research mandate
- Scope: model, strategy, execution, and portfolio research conducted through
  the Improvement Workflow
- Contract: [`docs/workflows/improvement-workflow.md`](../../workflows/improvement-workflow.md)
  and [`docs/workflows/run-contract.md`](../../workflows/run-contract.md)
- Boundary: [`docs/architecture/decision-layers.md`](../../architecture/decision-layers.md)

## 1. Goal

Find a durable, cost-aware, rule-based edge on OHLCV candles that can be
adapted to prop-firm risk rules. Months of research are acceptable.

The goal is not a passing backtest, a lucky fold, or a strategy that only works
in-sample. The goal is evidence that survives out-of-sample data, costs,
slippage, multiple instruments or regimes, a drawdown limit, a minimum trade
count, a profit factor above one, and stability across folds.

## 2. Evidence standard

A claim of an edge requires all of the following:

| Requirement | Rule |
|---|---|
| Out-of-sample | The confirmation partition was not used to generate or select the hypothesis |
| Costs | Commission, slippage, and funding are part of the result |
| Breadth | At least two instruments or regimes, unless the hypothesis is explicitly single-market |
| Sample | At least 30 closed trades and a meaningful cluster count |
| Drawdown | The pre-registered maximum is respected in every fold |
| Profit factor | Greater than 1.0 after costs |
| Stability | No single fold carries the result |
| Reproduction | The same data, config, and seed reproduce the artifacts |
| Independence | An independent Quant Validator record or a disclosed same-session review |
| Live boundary | A backtest is a filter; paper trading and small live validation follow before prop capital |

A backtest is not live proof. A model-gate pass is not a strategy edge. A
strategy-dev pass is not validation. A 2024 validation pass is a candidate
baseline pending human acceptance, not a live strategy.

## 3. Research model

The unit of work is a **program**, not a single strategy.

```text
PROGRAM = premise + finite pre-registered cells + correction + budget + stop rule
CELL    = one hypothesis, one config, one worktree, one result
```

A program is not a search for a passing configuration. A cell is not retried
with a different target, stop, horizon, filter, or timeframe after a result.

The coordinator creates the program, worktrees, and cell briefs, and aggregates
results. It does not tune, vote, or promote. The human approves the charter,
the validation access, and the baseline.

### 3.1 Diagnosis before a program

Phase 0 is read-only and uses `model_dev`: conditional lift, stability across
regimes, coverage, and cluster counts, with no strategy P&L. The outcome routes
the work: information missing (model), information present but rule failed
(strategy), account outcome poor (execution/portfolio), or a data/program defect
(audit). The diagnosis record is
`docs/reports/<YYYY-MM-DD>/<scope>-diagnosis.md`.

## 4. Exploration and confirmation

- **Exploration** is read-only and uses the development partition. It may
  generate hypotheses. It never consumes validation or supports a claim.
- **Confirmation** is a frozen, pre-registered run. Validation is one-shot per
  hypothesis.
- A batch of configurations is not a search. Every variation tried is recorded,
  including failures, and the correction is declared before the first run.
- An approved, bounded **autonomous campaign** may generate, run, rank, and
  propose exploratory cells. It must record every cell and failure, apply a
  correction that covers the whole campaign, and declare the selection rule
  before the first run. It may not promote to validation, accept a baseline,
  reuse a validation partition, or change the event, timeframe, target, stop,
  horizon, filter, or cost after seeing a result. The product command path does
  not submit, compare, or accept on its own; the agent operator drives the
  campaign outside the product.
- The number of confirmatory cells is declared in the program charter and
  covered by the correction. Exploratory cells are not counted as confirmatory
  evidence.

## 5. Data budget

The validation partitions are scarce and are not reused casually:

| Partition | Window | Use |
|---|---|---|
| `model_dev` | 2018-01-01..2020-12-31 | Model exploration and gate development |
| `model_validation` | 2021-01-01..2022-12-31 | One-shot model confirmation |
| `strategy_dev` | 2018-01-01..2022-12-31 | Strategy exploration and gate development |
| `strategy_validation` | 2024-01-01..2024-12-31 | One-shot strategy confirmation |
| `portfolio_dev` | 2024-01-01..2024-12-31 | Execution and portfolio exploration |
| `portfolio_holdout` | 2025-01-01..2025-12-31 | Final portfolio holdout |

2023 is excluded. A partition that has been used to choose among hypotheses is
no longer fresh for those hypotheses. The program registry records every use.

New data — 2025, 2026, and later — may refresh validation. The human approves a
new partition before it is used. Walk-forward or rolled holdout protocols
require a new approved charter.

## 6. Programs and hypotheses

Before the first run, the human approves a program charter with:

- the premise and economic rationale;
- the tier and frozen inputs;
- the finite hypothesis list and exact configs;
- the development and validation partitions;
- costs and green criteria;
- the multiple-testing correction and primary-cell count;
- the iteration cap and stop rule;
- the validation access.

A program stops when its premise is falsified, its budget is exhausted, or the
human stops it. A failed hypothesis is retired. It is not re-pre-registered as
a variant. A new program requires a new premise and a new approved charter; it
reuses the platform, partitions, costs, and accepted baselines.

The template is
[`program-charter-template.md`](program-charter-template.md).

## 7. Human role and residual risk

The human owns the goal, the policy, the program charter, the validation
access, and the final acceptance. The AI executes, records, and reports. It does
not declare an edge, accept a baseline, or approve its own result.

The workflow may conclude that the current model, timeframe, or envelope has no
edge. That is a valid result. It is not a failure of the process, and it is not
a reason to tune a failed hypothesis.

## 8. No guarantee

The process cannot promise an edge. It can promise that a positive result is
not a false positive promoted by repeated testing, and that a negative result
is recorded rather than hidden.

Markets are adaptive and noisy. Most systematic strategies fail after costs.
The purpose of this mandate is to make the search honest, not to make it
succeed on demand.

## 9. Current program status

The 2026-12-12 reset retired the pre-`price-core` model and strategy evidence.
The current model is `model:price-core@2026-12-13` with momentum, volatility, and
risk measurement families; model baseline `MODEL-2026-12-15-01` is accepted as
the magnitude claim set `CELL-15` (`rvol_fast` → `abs_return_atr`) and `CELL-57`
(`signal.rvol_expansion` → `range_atr`). No strategy or portfolio baseline is
accepted; strategy research still requires a human-owned hypothesis and
pre-registration. The retired research records remain in Git history and are not
current evidence.

A new program requires a new premise, a new approved charter, and a fresh
pre-registration. A failed hypothesis is not re-run as a variant.
