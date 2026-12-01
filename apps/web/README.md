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
| `src/lib/router.ts` | Pure hash parser |
| `src/lib/router.svelte.ts` | Browser hash route state |
| `src/lib/api.ts` | The only transport seam |
| `src/lib/types.ts` | Contract types |
| `src/lib/capabilities.ts` | The browser command map |
| `src/lib/commandHelp.generated.ts` | Generated usage, options, and output for Help |
| `src/lib/ConnectionPanel.svelte` | Connection screen |
| `src/lib/ProfilesPanel.svelte`, `ProfileSwitcher.svelte` | Profiles |
| `src/lib/DatasetsPanel.svelte` | Datasets and CSV upload |
| `src/lib/ConfigsPanel.svelte` | Configs and run submission |
| `src/lib/RunsPanel.svelte`, `RunDetail.svelte` | Runs, artifacts, digest, lineage |
| `src/lib/WorkbenchPanel.svelte`, stage panels | Data, model, strategy, portfolio |
| `src/lib/PacksPanel.svelte` | Packs and signals |
| `src/lib/ResearchPanel.svelte` | Improvement runs, baselines, decisions |
| `src/lib/Simulation*` | Research-plane marking and checks |
| `src/lib/InspectPanel.svelte` | Read-only candles, ladder, events |
| `src/lib/HistoryPanel.svelte` | Archive and typed-confirmation erase |
| `src/lib/HelpPanel.svelte` | The 74-command contract |

The browser and shell share one client-surface fixture; the parity tests fail
when a command, route, option, output, or browser control drifts.

## Development gate

`apps/web/**` is the `web` change scope: the pull-request gate runs the Bun
type check, unit tests, build, Chromium e2e, and Firefox e2e, and skips the Rust
engine gate. The governance checker still runs. See
[`docs/workflows/change-scope.md`](../../docs/workflows/change-scope.md).
