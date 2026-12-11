# 22. CLI Visual Guide

- Status: Current in v2.0.1
- Audience: operator or agent reading the shell
- Scope: the shared layout, semantic colour, glyphs, views, next actions, and flags

The shell keeps commands as navigation. It does not become a TUI. Rich output is
structured, deterministic text: no terminal-width query, no clock, no ANSI
unless `--color` is explicit.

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

| Role | Meaning |
|---|---|
| Green | Positive return, win, pass, long, success |
| Red | Loss, fail, short, drawdown, error |
| Yellow | Pending, running, stale, caution |
| Blue | Information, selection, link, equity |
| Orange | Fees, commission, funding, slippage, exit |
| Purple | Sharpe/Sortino/Calmar, bootstrap, evaluation |
| Grey | Structure, neutral, unavailable |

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
