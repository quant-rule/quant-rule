# Web Client

- Status: Current; product 2.8.0, current tag `v2.8.0`; approved 2026-11-12
- Part of: [`README.md`](README.md)
- Decision: [`ADR-2026-11-12-05`](../adr/2026-11-12/05-svelte-only-web-client.md)
- Claim type: Behaviour Claim
The client is a Svelte 5 single-page application served by the gateway at the same origin as the API; it holds no domain logic and no source of truth.
The gateway serves the built assets from `QR_STATIC_DIR`; a path outside that root is refused, an unknown page falls back to `index.html`, an `/assets/` path returns 404, and an `/api/*` path never falls back to the client.
## 1. Screens

| Screen | Component | Shows | Empty state |
|---|---|---|---|
| Overview | `OverviewPanel.svelte` | Counts, a next-action card, and the latest active runs, recent results with published return/drawdown/trades/profit factor, pending decisions, baselines, and datasets from one server read model; every row opens its record and the newest result carries a published-equity sparkline | "No queued or running backtests." |
| Sign in | `LoginPanel.svelte` | Two-step passwordless sign-in: email request, verification code, explicit link confirmation, and errors; the generated CLI equivalent is a collapsible disclosure and no password field exists | A signed-out account deployment |
| Connection | `ConnectionPanel.svelte` | Gateway state, version, image digest, service health, account mode | `unreachable` or `token required` with a retry |
| Profile | `ProfileHubPanel.svelte` | Five tabs: Account identity (`AccountPanel.svelte`), Sessions, Agent access, Notifications, and Research profiles (`ProfilesPanel.svelte`); the masthead user chip and profile switcher open it; `#/account` and `#/profiles` redirect here | Signed-out or single-user mode |
| Diagnostics | `WorkbenchPanel.svelte` | Diagnostic stage tabs: Data, Model, Strategy, and Portfolio, with a URL-backed tab; labelled and filtered events, readable strategy evidence and one-bar explanations, typed portfolio tables and a published-equity chart, and a confirmation on every destructive action | "No stage runs. Submit a model stage above." |
| Datasets | `DatasetsPanel.svelte` | `data_version`, candles, first and last bar, upload with indeterminate file/size progress, coverage and quality inline, record detail with object key, hash, quality, every skipped row, and created time | "No datasets. Upload a CSV." |
| Configs | `ConfigsPanel.svelte` | Search, validity filter, paging, origin, parser message, a structured section view, a diff between two configs, bundle upload for files or a directory, and a submit card that names the dataset and its published partition windows | "No configs on the server." |
| Backtests | `RunsPanel.svelte` | Published metrics per run, status, config, data version, submitted, duration, a live-poll indicator with pause, bulk archive progress, an explicit candidate and baseline, and cancel | "No runs. Submit one from Configs." |
| Dashboard | `DashboardPanel.svelte` | Latest succeeded result or a chosen run: 12 KPI tiles, equity/drawdown, trade-P&L/return distributions, the benchmark chart, monthly returns, and the robustness checklist from the derived analysis | "No succeeded result is available." |
| Run detail | `RunDetail.svelte` | A compact header with the canonical digest, copy, permalink, two-run verify, and run again; URL-backed tabs; a stage timeline; provenance; lineage references that link to their pack; an artifact table with one verified download and a manifest; and notes | Only for a known run |
| Run report | `RunReport.svelte` | Published portfolio metrics, a published-cost card, a year-by-month heatmap, Markdown/CSV export, verified server Download PDF (`documentExport.ts`) with a server-derived checksum/evidence receipt and retry, browser-native Print (`printDocument.ts`) with the printed run id, canonical digest, and image digest, and an Email a copy group (`DocumentOutputActions.svelte`) with verified recipient, Email report to me, read-only Preview email with phase-specific error recovery, structured attachment receipt, and compact verified PDF receipt; the run detail also owns the Analysis, Charts, Trades, and Equity tabs (`RunAnalysisPanel.svelte`, `RunChartsPanel.svelte`, `RunTrades.svelte`, `RunEquity.svelte`) | Only for a known run |
| Run chart | `RunChart.svelte` | Two deterministic panels from the published series: equity with a date axis, gridlines, and units, and an underwater drawdown panel with its own axis; entry/exit markers with a keyboard order, a legend and title inside the exported SVG, and a selected-trade evidence card | Only for a known run with an equity series |
| Packs | `PacksPanel.svelte` | Packs and Signals tabs: pack list/filter/create/validate/freeze/retire/download, signal metadata/create/download; signal create is disabled with the service message when the strategy service is unavailable | "No packs. Register one above." / "No signals. Create one above." |
| Programme | `ProgrammePanel.svelte` | Read-only programme record: premise, rationale, tier, frozen inputs, partitions, budget/holdout, cells, and profile-scoped links | No programme record is configured |
| Research | `ResearchPanel.svelte` | Improvement-run table, v3 create form, structured criteria editor, read-only preflight with coverage/costs, detail, submit, comparison (`ResearchComparison.svelte`) with baseline override plus verified server Download PDF, browser Print, comparison self-email/preview in the shared Email a copy surface, and structured attachment receipts, explicit decision with confirmation, a report-email action for the linked run, baseline table/detail, and invalidation list | "No improvement runs." |
| Operations | `OperationsPanel.svelte` | Connection, product, API, health, image digest, active profile, token presence, retention days, last cleanup counts and error, and the run verification form | "Retention status is unavailable." |
| Inspect | `InspectPanel.svelte` | A dataset picker, candles, timeframe ladder with a picker derived from it, coverage/partition context with styled warnings, and a filtered, paged event batch; read-only | "No datasets to inspect." |
| Simulation | `SimulationRunsPanel.svelte` | `sim_id`, premise, bundle, windows, marked/unmarked, status | "No simulation runs." |
| Simulation run | `SimulationRunDetail.svelte` | Run state and requests from `simulationRun.svelte.ts`; window navigator, chart, review, verified server Download PDF, browser Print with the research-plane never-evidence header, review self-email/preview in the shared Email a copy surface and attachment receipt, and the marks, check, exit-lab, and decision panels | Only for a known run |
| History | `HistoryPanel.svelte` | Kind tabs, archived filter, archive, and typed-confirmation erase | "No run records." |
| Help | `HelpPanel.svelte` | Tabbed reference: Commands, Panels, Metrics, Charts, Colours, Glossary, Workflows, CLI layout, and Shortcuts, all generated from the client contract; guide search and links | — |

Every screen is owned by one component. The browser and the command shell reach one HTTP contract; the generated contract, the explicit screen binding, and the conformance tests enforce one command source and one browser control per command.
## 2. Stores
| Store | Holds | Polling |
|---|---|---|
| `connection.svelte.ts` | gateway state, version, health, token presence | on demand |
| `auth.svelte.ts` | mode, signed-in user, login request, sign-out | on demand |
| `profiles.svelte.ts` | profile list and active id | on demand |
| `datasets.svelte.ts` | profile datasets | on demand |
| `configs.svelte.ts` | profile configs and the last submission | on demand |
| `runs.svelte.ts` | profile run list, selected run, and detail | 2 s active, 30 s idle |
| `packs.svelte.ts` | profile pack list, filter, selected pack, and the last registration | on demand |
| `signals.svelte.ts` | profile signal metadata, selected signal, and the last computation | on demand |
| `simulation.svelte.ts` | profile simulation summaries | on demand |
| `simulationRun.svelte.ts` | one run's windows, series, marks, and action state | on demand |
| `stages.svelte.ts` | profile stage list, selected stage detail, the event/coverage view, the strategy decision explain view, and the published portfolio bundles | on demand |
| `research.svelte.ts` | profile improvement runs, selected detail, comparison, baselines, and invalidations | on demand |
| `operations.svelte.ts` | retention days, last cleanup, stage-store presence, and load state | on demand |
| `profileScope.svelte.ts` | the switch, clear, and reload boundary for the profile stores | — |
| `labels.generated.ts` | numeric code → word | static, generated |
Each store has one server resource. No store caches a result for offline use.
## 3. Transport

One function keeps the existing shape:

```ts
call<T>(path: string, init?: RequestInit): Promise<T>
```

`callVoid` covers a `204`, and `fetchBytes` returns an artifact body after the
same error-envelope check. The profile header is attached in one place.

- Production: `fetch` against `/api/v1`.
- Test: an HTTP fixture router keyed by path and method; no socket.
- The mock backend is the only test seam and must not diverge from the contract.

Retries are client-local and GET-only. The shell uses 3 attempts, a 200 ms base,
factor 4, a 5 s per-delay cap, and a 900 s per-attempt deadline; the browser uses
3 attempts, a 250 ms base, factor 4, and a 4 s cap. Artifact downloads use the
same three attempts, backoff, and 900 s per-attempt deadline as a shell GET. A transport
error, `408`, `429`, `502`, `503` and `504` retry; `401`, `403`, `404`, other
`4xx`, invalid response, and POST/PUT/DELETE/streaming uploads do not. There is
no jitter or random source; a retry never changes run identity, server
idempotency, or canonical digest. The shell prints `cannot reach the gateway
after N attempts`, with no URL, token or body; `transport.ts` holds the browser's `reconnecting` flag and last transport message; `App.svelte` shows one banner until a read succeeds.
## 4. Disconnection and profile scope

Selecting a profile, or losing the gateway, clears every profile-scoped row
before the next read: datasets, configs, runs, simulations, stages, research,
packs, signal artifacts, and the history table.

- The connection pill turns red on `unreachable`, `unauthorized`, or `mismatch`.
- The runs list shows `disconnected`, not stale rows.
- An open run detail, simulation, stage, or research selection is cleared.
- Submission is disabled.
- No result is read from local storage.

Every store and panel read carries a generation or scope revision, so a read
under the previous profile or stage is dropped; only connection settings persist.
## 5. Numbers, not labels

The gateway returns codes. The client maps them using
`labels.generated.ts`, produced from the Rust registry and checked by the gate.
A code with no mapping renders as `unknown(<code>)`, never as a guess.
## 6. Chart and marking

The simulation chart is a **client-side SVG renderer**, not a library and not a server PNG. The run chart gallery is different: the evidence service renders canonical SVGs from the published artifacts and the browser fetches those bytes.

| Element | Source |
|---|---|
| Candles, volume | `series` |
| EMA 20/50/200 | `series` |
| One indicator panel | `series`, chosen from the run premise |
| Event markers, confirmed levels | `series` |
| Marks | `marks`, human and oracle |

- Pointer position maps to a bar through the rendered scale; no geometry manifest
  and no pixel detection.
- Keys `1`–`8` select the eight mark classes: entry/exit × good/bad × long/short.
- `Z` undoes the last mark in the session; the server is the record.
- A note is optional and capped at 500 characters.
- The chart is deterministic for a fixed series: the same window draws the same
  path data. Marks add to it; they never change it.

The evidence service renders the run chart gallery and the simulation chart is
rendered by the client; both are presentation, not evidence.
## 7. Config origin and upload

The list merges the read-only repository mount with uploaded configs; the origin
is a label, never a path, and a repository config is not editable in the client.
The client streams a CSV to `POST /catalog/datasets` and shows an indeterminate file/size progress bar without a byte percentage; "Skip bad
rows" uses `POST /catalog/datasets/tolerant`. The server owns the limit, the
hash, and the catalog row, and the client never constructs a `data_version`.
## 8. Platforms

| Client | Windows | Linux | macOS |
|---|---|---|---|
| Browser GUI | Yes | Yes | **No** |
| `quantrule` CLI | Yes | Yes | **No** |

The browser is the only GUI; the CLI is the agent client. There is no desktop
app, installer, or browser console, and macOS is unsupported. The shell reads
`QUANTRULE_API_URL`, `QUANTRULE_PROFILE`, `QUANTRULE_CA_CERT`, and the token
variables; `QUANTRULE_HOME`, `USERPROFILE`, or `HOMEDRIVE` + `HOMEPATH` names its
state directory. The lab-gated remote suite asserts load, auth, `/version`, and a gated route
([reference topologies](../config/2026-11-24/reference-topologies.md)).
## 9. Accessibility and determinism

- Every action is reachable by keyboard and announced by role.
- Status is text plus colour, never colour alone.
- Rendered order is fixed; no timestamp is rendered from the client clock.
- The same fixture produces the same DOM in Playwright.
## 10. Design system

The cross-interface design contract is [`docs/design.md`](../design.md); this section records the browser implementation.
One token sheet (`src/app.css`) owns every colour role, space, radius, type size,
focus ring, elevation, and motion value, with a dark default and a light theme;
`tokens.test.ts` fails on a colour literal or a re-declared shared class.
| Primitive | Role |
|---|---|
| `DataTable.svelte`, `DescriptionList.svelte` | Scroll container, sticky header, empty state, numeric alignment, declared array paths; a record as a definition list with real tables for arrays |
| `StatTile`, `StatusBadge`, `Card` | A headline number, a status with a tone, and a titled section |
| `Tabs`, `Dialog`, `ConfirmDialog`, `Toasts` | ARIA tabs, a modal focus trap, a destructive-action confirmation, and one live region |
| `RecordPicker.svelte`, `format.ts` | A reference combobox with human labels; the one type-aware formatter |
## 11. Toolchain

| Concern | Choice |
|---|---|
| Package manager | **Bun** — `bun install` |
| Build | `bun run build` (Vite) |
| Dev server | `bun run dev`, proxying `/api` to `localhost:8080` |
| Unit tests | the Vite test runner under Bun |
| End-to-end | Playwright; the remote lab suite is gated by `QR_REMOTE_BROWSER=1` |

Bun is the client toolchain only; the built assets are static and no Bun runtime exists in the image.
## 12. Out of scope
No offline mode, no native shell, no local file access beyond upload, no charting library, and no client-side model value or check arithmetic.
