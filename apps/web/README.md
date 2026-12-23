# Quant Rule — browser client

Svelte 5 single-page application. It talks to the gateway over
`quantrule.api/v1` and holds no domain logic.

## Run

```bash
bun install
bun run dev      # proxies /api to localhost:8080
```

## Check

```bash
bun run check    # svelte-check
bun test         # unit tests
bun run build    # static assets in dist/
bunx playwright install chromium
bun run e2e      # browser tests against the built client, with a mocked API
```

The built assets are served by the gateway at the same origin as the API; no
Bun runtime exists in the image.

## Layout

| Path | Role |
|---|---|
| `src/App.svelte` | Shell, navigation, and the open-by-id control |
| `src/lib/router.ts`, `src/lib/router.svelte.ts` | Pure hash parser and browser route state |
| `src/lib/api.ts`, `src/lib/transport.ts`, `src/lib/token.ts` | The only transport seam and bearer-token handling |
| `src/lib/types.ts`, `src/lib/generated/*` | Contract types and the generated command contract |
| `src/lib/capabilities.ts`, `src/lib/screens.ts` | The browser command map and the screen binding for every command |
| `src/lib/generated/contract.ts`, `src/lib/labels.generated.ts` | Generated Help output, views, and the numeric-code label table |
| `src/lib/ConnectionPanel.svelte` | Connection, health, and version reports |
| `src/lib/OverviewPanel.svelte` | Trader overview |
| `src/lib/ProgrammePanel.svelte` | Programme and charter context |
| `src/lib/ProfilesPanel.svelte`, `ProfileSwitcher.svelte` | Profiles |
| `src/lib/DatasetsPanel.svelte` | Datasets and CSV upload |
| `src/lib/ConfigsPanel.svelte` | Configs and run submission |
| `src/lib/RunsPanel.svelte`, `RunDetail.svelte`, `RunTimeline.svelte`, `RunAnnotations.svelte` | Runs, artifacts, digest, lineage, stage timeline, notes and tags |
| `src/lib/RunReport.svelte`, `RunTrades.svelte`, `RunEquity.svelte`, `RunCompare.svelte`, `RunChart.svelte` | Published report, trades, equity, comparison, and charts |
| `src/lib/WorkbenchPanel.svelte`, `ModelStagePanel.svelte`, `StrategyStagePanel.svelte`, `PortfolioStagePanel.svelte`, `StageFilters.svelte` | Data, model, strategy, and portfolio stages |
| `src/lib/PacksPanel.svelte` | Packs and signals |
| `src/lib/ResearchPanel.svelte` | Improvement runs, baselines, decisions |
| `src/lib/SimulationRunsPanel.svelte`, `SimulationRunDetail.svelte`, `SimulationChart.svelte`, `SimulationChartHarness.svelte`, `SimulationMarksTable.svelte`, `SimulationCheckPanel.svelte`, `SimulationDecisionPanel.svelte` | Research-plane selection, marking, series, exact verdicts, side checks, and decisions |
| `src/lib/InspectPanel.svelte` | Read-only candles, ladder, coverage, and events labeled from the generated table |
| `src/lib/HistoryPanel.svelte` | Profile-scoped archive and typed-confirmation erase for runs, stages, research, simulations, and datasets |
| `src/lib/OperationsPanel.svelte` | Retention and the last cleanup |
| `src/lib/HelpPanel.svelte`, `CommandPalette.svelte` | The 111-command contract and the command palette |
| `src/lib/documentExport.ts`, `printDocument.ts` | Server PDF download helpers and browser-native Print (never a PDF renderer) |
| `src/lib/DocumentOutputActions.svelte`, `DocumentExportAction.svelte`, `DocumentExportReceipt.svelte`, `DocumentEmailAction.svelte`, `EmailPreviewDialog.svelte`, `EmailAttachmentTable.svelte`, `ReportEmailReceipt.svelte`, `Dialog.svelte` | Shared Document output export and Email a copy surface, unique accessible dialog labels, phase-specific preview/send error recovery with in-dialog send failures, wide email preview with attachment audit rows, 44 px targets and structured PDF/email receipts; covered by `e2e/export-sharing.e2e.ts` plus the opt-in live `e2e/accounts-live.e2e.ts` Mailpit check |
| `src/lib/ActionButton.svelte`, `OptionsBar.svelte`, `OptionForm.svelte`, `RawJson.svelte`, `RecordDetail.svelte`, `RecordPicker.svelte`, `RecordTable.svelte`, `CriteriaEditor.svelte` | Shared record and form primitives |
| `src/lib/*.svelte.ts` | Per-screen reactive state: connection, profiles, datasets, configs, runs, stages, research, packs, signals, simulation, simulation run, operations, and profile scope |
| `src/lib/*.ts` (excluding the modules above) | Pure view, filter, chart, table, and review helpers |

The browser and shell share one client-surface fixture; the parity tests fail
when a command, route, option, output, or browser control drifts.

## Development gate

`apps/web/**` is the `web` change scope: the pull-request gate runs the Bun
type check, unit tests, build, Chromium e2e, and Firefox e2e, and skips the Rust
engine gate. The governance checker still runs. See
[`docs/workflows/change-scope.md`](../../docs/workflows/change-scope.md).
