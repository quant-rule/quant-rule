# 10. GUI Reference

- Status: Current
- Audience: operator or reviewer finding the browser control for a command

The browser and the shell reach the same gateway contract. Test ids are stable:
a Playwright test and the client-doc checker use them. The evidence badge column
names what the screen must display; a screen that hides a diagnostic boundary is
a defect.

## Navigation groups

| Group | Screens |
|---|---|
| Home | Overview, Dashboard |
| Data | Datasets, Inspect |
| Design | Configs, Packs |
| Backtest | Diagnostics |
| Results | Backtests, Simulation |
| Research | Programme, Research |
| System | Connection, Profile, Operations, History, Help |

`overview` is the default landing screen. `help groups` prints the same grouping
in the shell; every command remains reachable from its screen.

## Command palette

`Ctrl+K` or `Cmd+K` opens the palette. It searches the generated command table
and the recent records; a selection navigates to the screen that owns the use
case. `quantrule completion bash|zsh|fish|powershell` prints the equivalent
command and option names for a shell. Raw JSON stays behind a closed disclosure.

## Number formats

The contract names the presentation for numeric fields; one formatter renders
them in tables, details, the report, trades, and equity. Raw values stay in
`data-value` and in `--json`.

| Format | Rendering |
|---|---|
| `percent` | Fraction ×100 with two decimals and `%` |
| `currency` | Grouped fixed two decimals, no symbol |
| `bps` | Two decimals with `bps` |
| `r` | Two decimals with `R` |
| `duration` | Milliseconds as `1.2s` or `2m 5s` |
| `signed` | Explicit `+` or `-` and two decimals |
| null value | `—` for a formatted field |
| `direction` | `higher`, `lower`, or `neutral` from the contract; never inferred from a number |

| Screen / tab | Component | Shows | Controls and test ids | Evidence badge | Commands mirrored |
|---|---|---|---|---|---|
| Sign in | `LoginPanel.svelte` | Two-step passwordless sign-in: email request with a collapsible generated CLI equivalent, then verification code with an enumeration-safe notice; magic-link confirmation, mail-unavailable notice, and stable errors; no password field | `auth-login`; `auth-verify`; `auth-verify-area`; `auth-link-confirm`; `auth-status`; `auth-error` | No evidence badge; the login screen is the account gate and a link needs an explicit continue | `auth login`, `auth verify` |
| Profile | `ProfileHubPanel.svelte` | Account hub with five tabs: Account (`AccountPanel.svelte`), Sessions (browser and CLI), Agent access (named tokens), Notifications (result emails), and Research profiles (`ProfilesPanel.svelte`); the masthead user chip and profile switcher open it | `profile-hub`; `profile-account`; `profile-sessions`; `profile-tokens`; `profile-notifications`; `profile-profiles`; `user-chip`; `profile-use` | Account state and profile scope; no market measurement | `auth whoami`, `account show`, `profile list`, `profile create`, `profile use` |
| Account | `AccountPanel.svelte` | Signed-in identity and verification state, account mode/registration/mail badges, browser/CLI sessions with human-readable kinds and revoke, agent-token create/list/revoke with one-time warning, result-email preferences, sign out | `account-show`; `account-notify`; `auth-whoami`; `auth-session-list`; `auth-session-revoke`; `auth-token-list`; `auth-token-create`; `auth-token-revoke`; `auth-created-token`; `auth-logout`; `auth-status` | No evidence badge; preferences are convenience settings; no current-session badge is invented | `auth status`, `auth whoami`, `auth session list`, `auth session revoke`, `auth token create`, `auth token list`, `auth token revoke`, `account show`, `account notify`, `auth logout` |
| Connection | `ConnectionPanel.svelte` | Gateway state, product, API, image digest, service health, account mode | Refresh; `health-report`; `version-report` | Connection badge: `connected`, `degraded`, `version mismatch`, `unreachable`, or `token required`; no evidence badge | `health`, `version` |
| Profiles | `ProfilesPanel.svelte` | Profile list, counts, create | Refresh; `profile-table`; `profile-create` | `active` badge on the selected profile; no evidence badge | `profile list`, `profile create` |
| Overview | `OverviewPanel.svelte` | Counts, a next-action card, recent results with published return/drawdown/trades/profit factor, active runs, pending decisions, baselines, and datasets; every row opens its record and the newest result carries a published-equity sparkline | `overview`; `overview-active`; `overview-results`; `overview-decisions`; `overview-baselines`; `overview-data` | One server read model; no client aggregate | `overview` |
| Diagnostics | `WorkbenchPanel.svelte` | URL-backed diagnostic stage tabs for data, model, strategy, and portfolio | `stage-table`; `stage-submit`; tab controls | `diagnostic · not evidence`; no P&L on the strategy and model stages | `stage run model`, `stage run strategy`, `stage run portfolio`, `stage list` |
| Diagnostics — Data | `DatasetsPanel.svelte` | Dataset table, upload with optional name, record detail, quality and skipped rows | Upload; name; Skip bad rows; `dataset-upload`; `dataset-table`; `dataset-detail-open`; `dataset-detail` | None; upload is diagnostic preparation | `dataset list`, `dataset show`, `dataset upload` |
| Diagnostics — Model | `ModelStagePanel.svelte` | Model stage form, status/limit filters, stage table, detail with input, labelled and filtered events with paging, coverage, and one verified download or a bundle with a manifest | `stage-submit`; `stage-table`; `stage-detail`; `stage-events`; `stage-fetch`; `stage-cancel`; `stage-delete` | `Evidence: false` in the detail; the stage is diagnostic and never evidence | `stage run model`, `stage list`, `stage show`, `stage events`, `stage fetch`, `stage cancel`, `stage delete` |
| Diagnostics — Strategy | `StrategyStagePanel.svelte` | Strategy stage form, status/limit filters, decisions with readable evidence and intent, a one-bar explanation in prose, and a verified bundle download | `strategy-submit`; `strategy-table`; `strategy-detail`; `strategy-decisions`; `strategy-explain`; `strategy-fetch`; `strategy-cancel`; `strategy-delete` | `diagnostic · not evidence`; `Evidence: false`; no P&L | `stage run strategy`, `stage list`, `stage show`, `stage explain`, `stage fetch`, `stage cancel`, `stage delete` |
| Diagnostics — Portfolio | `PortfolioStagePanel.svelte` | Portfolio form, status/limit filters, headline published metrics, typed orders/fills/rejections/trades/risk tables, a published-equity chart, and a verified bundle download | `portfolio-submit`; `portfolio-table`; `portfolio-detail`; `portfolio-metrics`; `portfolio-summary`; `portfolio-execution-summary`; `portfolio-orders`; `portfolio-fills`; `portfolio-rejections`; `portfolio-fetch`; `portfolio-cancel`; `portfolio-delete` | `diagnostic · not evidence`; `Evidence: false`; P&L is diagnostic accounting | `stage run portfolio`, `stage list`, `stage show`, `stage fetch`, `stage cancel`, `stage delete` |
| Datasets | `DatasetsPanel.svelte` | Dataset table with coverage and quality inline, upload with bytes progress and optional name, record detail with every skipped row | `dataset-table`; `dataset-detail`; `dataset-upload` | None; data identity and quality only | `dataset list`, `dataset show`, `dataset upload` |
| Configs | `ConfigsPanel.svelte` | Searchable, filterable, paged config table with validity and parser message; structured section view; a diff between two configs; a submit card that names the dataset and its published partition windows | `config-table`; `config-detail-open`; `config-detail`; `run-submit` | `valid` or `invalid` badge; a frozen model artifact is marked `diagnostic input` on the run detail | `config list`, `config show`, `run submit` |
| Config upload | `ConfigsPanel.svelte` | Multi-file bundle upload; name and file map | `config-upload`; `config-upload-files` | Server validation, hash, and profile scope; no client path | `config upload` |
| Config sections | `ConfigsPanel.svelte` | Run, data, model, execution, portfolio, strategy, and references with server paths redacted | `config-inspect-open`; `config-inspect`; `config-inspect-raw` | Full normalized sections, or a parser message | `config inspect` |
| Backtests | `RunsPanel.svelte` | Backtest rows with published metrics, URL-backed status/page filters, sortable headers, column selection, a live-poll indicator with pause and configurable interval/timeout (`run.watch`), bulk compare/archive with progress, and cancel | `run-table`; `run-poll`; `run-bulk`; `run-bulk-compare`; `run-columns`; `run-cancel`; open a run by its id | Run status badge: `queued`, `running`, `succeeded`, `failed`, `cancelled`; a selection is explicit | `run list`, `run cancel`, `run compare`, `history archive` |
| Dashboard | `DashboardPanel.svelte` | Context-first succeeded result: shared research context, paired return/drawdown, grouped 12 metrics with definitions and reasons, evidence charts, monthly returns, robustness, and investigation links; run picker and retry states | `dashboard`; `dashboard-run-picker`; `run-context`; `dashboard-kpis`; `dashboard-distributions`; `dashboard-risk-statistics`; `dashboard-monthly`; `dashboard-robustness` | Derived evaluation; values and formatting match the Analysis tab | `run list`, `run analysis`, `run report` |
| Run detail | `RunDetail.svelte` | Compact header with digest, copy, permalink, two-run verify, and run again; stage timeline; provenance; pack-linked lineage; artifact table with one verified download and a manifest; notes/tags history; frozen model artifact, verified downloads including download-all, Run again | `run-status`; `run-timeline`; `run-annotations`; `run-annotation-history`; `run-rerun`; `run-lineage`; `run-verify`; `run-fetch`; `run-fetch-all` | Run status badge; timeline uses only observed stage states and elapsed, never a percentage; Run again prefills the dataset, config, and optional frozen model artifact | `run status`, `run watch`, `run lineage`, `run fetch`, `verify` |
| Run chart | `RunChart.svelte` | Two deterministic panels from the published series (equity and underwater drawdown), each with its own axis, units, gridlines, and UTC date ticks; entry/exit markers with a keyboard order; legend and title inside the exported SVG | `run-chart`; `run-chart-svg`; `run-chart-export`; `run-chart-trade-detail` | Presentation only; no metric recomputation; the same series is in `run equity` and `run trades` | `run equity`, `run trades` |
| Run report | `RunReport.svelte` / `RunChart.svelte` | Published portfolio metrics with generated formats, a published-cost card, a year-by-month heatmap, verified server Download PDF (`run-report-pdf`) with a server-derived receipt separating the PDF checksum from the canonical run digest, browser-native Print (`run-report-print`), availability note, Markdown/CSV export matching the shell fixture, an Email a copy group with verified recipient, **Email report to me** (`report-email`), and read-only Preview (`run-email-preview`), full attachment receipt, and a deterministic equity/drawdown chart with trade markers | `run-report-open`; `run-report`; `run-report-metrics`; `run-report-monthly`; `run-report-note`; `run-report-export`; `run-report-pdf`; `run-report-print`; `document-export-receipt`; `report-email`; `run-email-preview`; `run-chart`; `run-chart-svg`; `run-chart-export`; `run-chart-trade-detail` | `published metrics` or `unavailable`; the note explains a non-succeeded or metrics-less run; PDF checksum verifies exported bytes only; Print is browser-native; the canonical record remains evidence | `run report`, `run email`, `run email preview`, `run export` |
| Run analysis | `RunAnalysisPanel.svelte` | Derived trade, return, risk, risk-adjusted, benchmark, cost, statistical, exposure, regime, and robustness sections; assumptions; unavailable reasons; metric definitions | `run-analysis`; `analysis-section`; `analysis-kpis`; `analysis-table`; `analysis-checks` | `derived · not evidence`; every row names its source and status | `run analysis` |
| Run charts | `RunChartsPanel.svelte` | Deterministic dark SVG gallery with section filter, individual downloads, and Download all ZIP; images scroll inside their card at narrow widths | `run-charts`; `charts-section`; `charts-download-all`; `chart-<id>` | Presentation only; dark standalone exports; source values stay in the analysis and artifacts | `run charts` |
| Run trades | `RunTrades.svelte` | Published closed trades with paging, side/reason/date filters, a totals row from published metrics, CSV export, and generated formats | `run-trades-open`; `run-trades`; `run-trades-table`; `run-trades-limit`; `run-trades-note` | `closed trades` or `unavailable`; the note explains a non-succeeded or trades-less run | `run trades` |
| Run equity | `RunEquity.svelte` | Paged published cash, position value, equity, peak, and drawdown points with generated formats, beside the published chart | `run-equity-open`; `run-equity`; `run-equity-table`; `run-equity-note` | `points` or `unavailable`; the note explains a non-succeeded or equity-less run | `run equity` |
| Run comparison | `RunCompare.svelte` | Candidate/baseline metrics with units, deltas, direction, and a per-metric outcome | `run-compare-open`; `run-compare`; `run-compare-baseline`; `run-compare-submit`; `run-compare-table`; `run-compare-note` | `candidate vs baseline`; unavailable note when either run has no metrics | `run compare` |
| Packs | `PacksPanel.svelte` | Packs/Signals tabs, filters, create, lifecycle, detail, download, signal create | `packs-table`; `pack-detail`; `pack-create`; `pack-validate`; `pack-freeze`; `pack-retire`; `pack-fetch`; `signal-table`; `signal-detail`; `signal-create`; `signal-fetch` | `definition · not evidence` on packs; `computed alpha · not evidence` on signals; signal create is disabled with the service message when the strategy service is unavailable | `pack create`, `pack list`, `pack show`, `pack validate`, `pack freeze`, `pack retire`, `pack fetch`, `signal create`, `signal list`, `signal show`, `signal fetch` |
| Programme | `ProgrammePanel.svelte` | Premise, rationale, tier, frozen inputs, partitions, budget/holdout, pre-registered cells, and linked runs/baselines | `programme`; `programme-budget`; `programme-partitions`; `programme-cells`; `programme-links` | Read-only programme record; the Markdown charter is a reference path | `programme` |
| Research | `ResearchPanel.svelte`, `ResearchComparison.svelte` | Create form, structured criteria editor, read-only preflight with checks/coverage/costs, tier/state/limit filters, improvement table with timestamps, manifest detail, comparison with baseline override plus verified server Download PDF (`research-export-pdf`) and browser Print (`research-compare-print`), comparison self-email and preview (`research-email`, `research-email-preview`), decision with a report-email action for the linked run, baselines, invalidations | `research-create`; `research-preflight`; `research-preflight-checks`; `criteria-editor`; `research-table`; `research-detail`; `research-submit`; `research-compare`; `research-export-pdf`; `research-compare-print`; `research-export`; `research-email`; `research-email-preview`; `research-decide`; `report-email`; `baseline-table`; `baseline-detail`; `invalidation-list` | State and decision labels; `ready`/`blocked` preflight; the record is governed evidence; the human decision starts empty and an accepted result needs confirmation; comparison PDF is a presentation copy | `research validate`, `research create`, `research submit`, `research list`, `research show`, `research compare`, `research export`, `research email`, `research email preview`, `research decide`, `run email`, `baseline list`, `baseline show`, `invalidation list` |
| Operations | `OperationsPanel.svelte` | Health, product, API, image digest, profile, token presence, retention, run verification | `operations-health`; `operations-profile`; `operations-retention`; `operations-verify`; `operations-verify-digest` | None; it states that only diagnostic stages expire and runs, research records, and evidence are permanent | `health`, `operations`, `verify`; active profile shown read-only |
| Inspect | `InspectPanel.svelte` | Dataset picker, candles, timeframe ladder with a picker derived from it, coverage/partition report with styled warnings, and a filtered, paged event batch labeled from the generated table | `inspect-candles`; `inspect-timeframes`; `inspect-coverage`; `inspect-events`; `inspect-event-table` | `read-only` badge; coverage is diagnostic, never evidence | `inspect candles`, `inspect timeframes`, `inspect coverage`, `inspect events` |
| Simulation | `SimulationRunsPanel.svelte` | Simulation rows, status/limit filters, create form, retry | `simulation-table`; `simulation-create`; `simulation-refresh`; `simulation-retry`; `simulation-empty` | Simulation status badge; research plane, never evidence | `simulation list`, `simulation create` |
| Simulation run | `SimulationRunDetail.svelte` | Meta, windows, chart, Focus chart action, visible shortcut legend, bar/time/OHLC readout, candle/context controls, numbered dark chart download, verified server Download PDF (`simulation-export-pdf`) and browser Print (`simulation-print`), review self-email and preview (`simulation-email`, `simulation-email-preview`), candle table and JSON, marks with origin filter, oracle, stored check, exit lab, meta panel, decision | `simulation-run`; `sim-back`; `sim-status`; `sim-run-meta`; `sim-run-timeframe`; `sim-windows`; `sim-window-<n>`; `sim-timeframe`; `chart-focus`; `chart-shortcuts`; `bar-readout`; `chart-readout`; `sim-display-controls`; `sim-apply-window`; `simulation-chart-download`; `simulation-export-pdf`; `simulation-print`; `simulation-email`; `simulation-email-preview`; `simulation-candles`; `candle-json`; `simulation-meta`; `sim-mark`; `sim-marks`; `sim-oracle`; `sim-review`; `sim-check`; `simulation-exit-lab`; `sim-decision`; `sim-lock` | Status badge; timeframe; marking/context ranges; locking notice after a decision; never evidence; the PDF and printed header state `Research plane — never evidence.` and invent no run id or canonical digest | `simulation show`, `simulation windows`, `simulation mark`, `simulation marks`, `simulation oracle`, `simulation check`, `simulation exit-lab`, `simulation decide`, `simulation series`, `simulation chart`, `simulation export`, `simulation email`, `simulation email preview`, `simulation meta`, `simulation unmark`, `simulation check show` |
| History | `HistoryPanel.svelte` | Five kind tabs, archived filter, archive, typed-confirmation erase including stage delete | `history-table`; `history-tab-<kind>`; `history-include-archived`; `history-archive`; `history-erase`; `history-confirm-input`; `history-confirm-erase` | Active or archived state; a protected record refuses erase; a profile switch reloads the table | `history list`, `history archive`, `history erase` |
| Help | `HelpPanel.svelte` | Commands, panels, metric dictionary, chart dictionary, colour legend, glossary, and workflows; search, screen links, and repository manual links | `help-table`; `help-panels`; `help-metrics`; `help-charts`; `help-colors`; open-by-id | `111 commands` badge; documentation surface | `help` |
| Command palette | `CommandPalette.svelte` | Search every command and the recent records; arrow keys and Enter | `command-palette`; `command-palette-open`; `command-palette-search`; `command-palette-item` | Presentation only; no local command execution | `completion` (shell script), and the screen that owns each command |

## Print and PDF

- **Download PDF** fetches server-generated tagged PDF bytes from the run report, research comparison, or simulation review endpoint; before saving, the browser verifies HTTP success, `application/pdf`, PDF magic bytes, expected document schema, renderer version, fixed filename, and SHA-256 with Web Crypto. A failed check saves nothing and shows an alert with a stable code where available and a **Try again** recovery action. The receipt shows server-derived values, with the PDF document checksum separate from the canonical run digest or comparison digests; a simulation states that it has no run id or canonical digest. Print remains the separate browser-native action registered as presentation-only; print media hides the complete action surface and surrounding application chrome.
- **Print** opens the browser print dialog only (`printDocument.ts`). The print stylesheet hides the masthead, navigation, topbar, toasts, dialogs, and all controls/forms; keeps printed headers for the three surfaces; avoids splitting tables, figures, and rows; repeats table headers; and switches chart tokens to a light high-contrast palette.
- The three document surfaces share a `DocumentOutputActions` action surface: **Document output** with **Export** (dominant **Download PDF**, separated **Print**, and secondary **Markdown**/**CSV** on run report) and **Email a copy** (verified recipient, **Preview email**, and document-specific self-email). The email actions are **Email report to me**, **Email comparison to me**, and **Email review to me**, with adjacent **Preview email** actions. Preview uses the server attachment planner and is read-only; the dialog is titled **Email preview** with a **Not sent** badge, dedicated attachment audit rows, expandable technical details, a message-size block, a collapsible message body, and a persistent footer. A preview failure shows **Preview not available** with a **Try preview again** action; a send failure keeps the preview open and shows **Email not accepted** inside the dialog with nothing sent and the footer send action available to retry. A direct send from the action surface shows **Email not accepted** with **Try sending again**. Every button and disclosure summary in the action surface and wide preview dialog meets a 44 px minimum target; each dialog label has a unique title ID. The receipt says whether the mail transport accepted the message (not delivery or read), shows message bytes plus every included/omitted attachment with its reason, and renders a repeated request as **Already accepted — no new email sent** without implying zero attachments were sent. Email is always sent only to the signed-in verified account; no arbitrary recipient or share link exists.

## Presentation and workflow refinements (2026-12-22)

- Overview prioritizes failed runs and pending decisions in `overview-next-action` and renders the presentation-only Research Desk orientation strip `research-desk` (`research-desk-step-*`) from published overview fields; it invents no readiness.
- Navigation keeps all seven groups and sixteen destinations, uses compact horizontal scroll strips at narrow widths, reveals the active destination, and exposes `density-toggle` plus compact menu actions for guide, commands, theme, and table density. Density is a persisted presentation preference; values and evidence are unchanged.
- Dashboard keeps the context-first order and adds `dashboard-decision-band` (period, sample, published cost assumptions, assumptions). Run Report leads with `run-report-lead`, moves provenance after the published results/costs, and Analysis adds `analysis-family-*`, `analysis-unavailable-summary`, and visible unavailable reasons. Charts expose `chart-source-<id>` CLI discovery, Trades emphasize side/net/return/exit reason, Equity adds `run-equity-summary`, and Compare adds `run-compare-context` links to both run contexts.
- Configs groups upload in a disclosure (`config-upload`) and advanced diff in a second disclosure; ordinary form CLI previews are collapsible (`command-preview`) while confirmation dialogs keep the preview visible. Research moves preflight before the editable form in the preflight step, groups advanced seed/baseline/analytics behind `Advanced options`, and keeps the pre-registration summary visible.
- Diagnostics adds `stage-pipeline`; Inspect adds `inspect-modes` / `inspect-mode-*`; Datasets adds `dataset-quality-warning`; Programme adds `programme-summary`; Simulation exposes `simulation-cli-source`; History adds `history-search`; Help adds `help-intentions`. All existing controls, test ids, commands, defaults, validation, and evidence boundaries remain.

## Reference lookups

A reference field is a generated combobox: it fetches the dataset, config,
stage artifact, pack, baseline, signal, run, stage, or simulation-bundle choices
and still accepts a typed id. The shell prints the same source as a `lookup:`
hint in `help <command>`.

## Screen rules

| Rule | Meaning |
|---|---|
| One owner | Each screen is owned by one component |
| Same contract | No screen computes an indicator, a strategy decision, a fill, or a metric |
| Stable ids | A control that mirrors a command carries the test id in this table |
| No stale rows | A profile switch or disconnection clears profile-scoped rows |
| Numbers, then labels | The gateway returns codes; the client maps them in one generated table |
| Evidence boundary | A diagnostic stage never renders as evidence, a baseline, or a canonical digest; a pack is a definition, a signal is computed alpha, and lineage is a reference set, never evidence |

## Workbench tab behavior

| Tab | Evidence badge | What it never shows | Primary commands |
|---|---|---|---|
| Data | None; upload is preparation | A model reading, a decision, or a fill | `dataset list`, `dataset show`, `dataset upload` |
| Model | `Evidence: false`; diagnostic | A strategy decision, a fill, or P&L | `stage run model`, `stage events`, `stage fetch` |
| Strategy | `diagnostic · not evidence` | Execution feedback, cash, P&L, drawdown | `stage run strategy`, `stage explain`, `stage fetch` |
| Portfolio | `diagnostic · not evidence` | An accepted result or a canonical digest | `stage run portfolio`, `stage show`, `stage fetch` |

A tab switch clears the selected stage so a model detail cannot appear under the
Strategy tab, and a portfolio detail cannot appear under Model.

## Profile scope and disconnection

| Event | Browser behavior |
|---|---|
| Profile switch | Clears datasets, configs, runs, simulations, stages, research, history, packs, and signal rows before the next read |
| Gateway unreachable | Shows `disconnected` or `unreachable`; does not show the previous profile's rows |
| Token required | Shows `token required`; submission is disabled |
| Version mismatch | Shows the expected and observed API versions; does not use the connection |
| Slow response | A generation counter drops a read that started under the previous scope |

The browser holds UI state only. The server is the record for a run, a stage, a
research decision, and a simulation decision.

## Test id rules

| Rule | Meaning |
|---|---|
| One stable id per mirrored control | The capability table, the component, and the Playwright test use the same string |
| Dynamic rows use a stable prefix | A window row is `sim-window-<n>`; the prefix is stable, the index is the row identity |
| An id is not a label | The visible text may change; the id is the contract for the test |
| A missing id is a defect | The capability table and the browser test that drives the control must use the same string; a drift fails that test |

## What not to expect

| Expectation | Reality |
|---|---|
| The browser computes a result | It renders the gateway response |
| A chart library draws the simulation | The client renders a deterministic interactive SVG; the server renders the canonical numbered download |
| A diagnostic stage shows a digest | It has no canonical digest |
| A profile is a security boundary | It is organisational only; the token is the network gate |
| A hidden future bar is available | The chart is hindsight by design, but no model or run reads it |

