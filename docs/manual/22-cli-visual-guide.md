# 22. CLI Visual Guide

- Status: Current in v2.5.2
- Audience: operator or agent reading the shell
- Scope: the shared layout, semantic colour, glyphs, views, next actions, and flags
- Cross-interface contract: [`docs/design.md`](../design.md)

The shell keeps commands as navigation. It does not become a TUI. Rich output is
structured, deterministic text: no terminal-width query, no clock, no ANSI
unless `--color` is explicit. `overview` prints the compact group strip
(`[HOME*] [DATA] …`); every other command uses the breadcrumb. `help <command>`
also prints the command's `effect` (`read`, `create`, `modify`, or `delete`).

## Layout

```text
QUANTRULE / RESULTS / RUN 1a2b3c4d / ANALYSIS
────────────────────────────────────────────────────────────
  STATUS               ✓ succeeded
  PERIOD               2025-01-01..2025-12-31 (365 days, 252 points)
  SOURCE               sha256:…
  ASSUMPTIONS          rf=0.00%  confidence=95%  resamples=5000  seed=0

HEADLINE
  TOTAL RETURN           +12.40%
  WIN RATE               54.80%
  MAX DRAWDOWN           8.40%

VIEWS
  charts  trades  equity  compare
NEXT    quantrule run charts 1a2b3c4d ./charts
HELP    help metrics
```

## Semantic colour

| Role | Token | Meaning |
|---|---|---|
| Green | `positive` | Positive return, win, pass, long, success |
| Red | `negative` | Loss, fail, short, drawdown, error |
| Yellow | `caution` | Pending, running, stale, caution |
| Blue | `info` | Information, selection, link, equity |
| Orange | `cost` | Fees, commission, funding, slippage, exit |
| Purple | `evaluation` | Sharpe/Sortino/Calmar, bootstrap, evaluation |
| Grey | `neutral` | Structure, neutral, unavailable |

`--color` emits ANSI semantic colour. `--plain` forces plain text. `--json` prints
the gateway JSON and no ANSI. Colour is never the only signal: every status also
has a word and a glyph.

## Glyphs and commands

| Glyph | Meaning |
|---|---|
| `✓` | succeeded / pass |
| `✗` | failed / fail |
| `●` | running |
| `·` | queued / neutral |
| `×` | cancelled |

| Command | Use |
|---|---|
| `run analysis <run_id> [--section <id>]` | full derived evaluation or one section |
| `run charts <run_id> <directory>` | canonical SVG folder with `index.html` |
| `help panels / metrics / charts / colors / layout / user` | reference topics |
| `help <command> --json` | structured command contract for agents |
| `run analysis <run_id> --json` | complete analysis JSON, no ANSI |

## Chart ids

The canonical export publishes 15 chart ids. The browser Charts tab and
`run charts` write the same files from the same server renderer. `run charts`
writes into a new or empty relative directory; it refuses unsafe paths and
existing non-empty targets, and prints the run id in human output.

| Chart id | Section |
|---|---|
| `equity` | returns |
| `drawdown` | risk |
| `monthly_returns` | returns |
| `yearly_returns` | returns |
| `trade_pnl` | trades |
| `trade_return` | trades |
| `cumulative_trade_pnl` | trades |
| `exposure` | exposure |
| `rolling_sharpe` | statistics |
| `rolling_volatility` | risk |
| `benchmark` | benchmark |
| `trade_frequency` | trades |
| `cost_breakdown` | costs |
| `regime_performance` | regime |
| `monte_carlo` | statistics |

`--plain` maps the status glyphs and typographic punctuation to ASCII, so an
agent or a non-Unicode terminal reads the same structure without ANSI.
