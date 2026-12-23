# QuantRule — Cross-Interface Design System

- Status: Current design contract; conformance is tracked by the parity checklist in section 13.
- Applies to: the `quantrule` command shell and the Svelte browser client.
- Related: [Browser client](architecture/client.md), [command surface](architecture/command-surface.md), [CLI visual guide](manual/22-cli-visual-guide.md), [metric dictionary](manual/21-metric-dictionary.md).
- Primary objective: one research workstation with two interfaces, equally usable by people and software agents.

**Approved deviations:** run states use the actual lifecycle (`queued`, `running`, `succeeded`, `failed`, `cancelled`; `ready`, `warning`, and `no data` for validation and availability); `--json` prints the gateway `quantrule.api/v1` payload with no second envelope; color is explicit (`--color`/`--plain`), never TTY-detected; the seven generated navigation groups are authoritative; the CLI strip is limited to `overview`; GUI labels stay human-readable with a generated command preview. The conformance unit is one feature checked in both interfaces, not a whole-product claim.
## 1. Design intent

QuantRule is one research workstation with two interfaces, not two products that happen to share functionality. The CLI and GUI share the same information architecture, domain terminology, command and action vocabulary, navigation hierarchy, information priorities, metric definitions, status meanings, validation rules, capabilities, and visual character.

> **One product. One interaction model. Two interfaces.**

The CLI is agent-first without looking like raw debug output. The GUI is visually rich without behaving like a GUI-only application. Both feel direct, explicit, structured, inspectable, and predictable. This design is not a persistent full-screen TUI, a separate agent interface, a capability that bypasses the domain layer, or a source of AI, machine-learning, live-trading, or paper-trading concepts. A rich CLI remains command-oriented; a GUI uses visual controls; both expose the same operations.

## 2. Product language and domain hierarchy

Use one vocabulary everywhere: command names, GUI labels, help, breadcrumbs, tables, documentation, and agent-readable output.

| Layer | Responsibility |
|---|---|
| Market data | Historical OHLCV candles, source, instrument, timeframe, and covered period |
| Model | Deterministic calculations and rule-based measurements; it does not execute a strategy |
| Strategy | Consumes model outputs and applies explicit research rules |
| Portfolio rules | Exposure and risk constraints applied to strategy activity |
| Backtest | Evaluates the configured research system over historical data |
| Results and analysis | Performance, risk, trades or events, and diagnostics |

Keep the layers separate. Do not collapse model, strategy, and portfolio into an “algorithm” or “trading bot”; their inputs, outputs, and parameters must remain identifiable. Use research language: **run backtest**, **evaluate**, **inspect**, **compare**, **analyze**, **export**. Do not say “trade”, “go live”, “paper trade”, or “execute order” when the action evaluates historical data. Do not present a model output as certainty; show the measured value, rule, condition, threshold, timeframe, and context.

## 3. Shared visual language

### 3.1 Brutalist, technical, information-dense

The Svelte application establishes the brutalist direction: zero border radius, no elevation, no gradients, high contrast, visible rules, and compact data tables. The CLI adopts the same character through fixed-width alignment, uppercase headings, explicit labels, and restrained semantic colour.

The shared character is strong alignment and deliberate grids; clear rectangular regions and visible boundaries; high-contrast typography and restrained colour; compact but readable density; explicit labels, values, units, and states; minimal decoration; consistent spacing and hierarchy; and charts and tables treated as working instruments. Avoid gradients, decorative shadows, excessive rounding, floating ornamental cards, playful illustrations, and animation that does not communicate a state. Do not decorate merely to look modern.

The reference implementation is `apps/web/src/app.css` for the GUI and `crates/quantrule-shell/src/output/layout.rs` for the CLI. `apps/web/src/lib/brutalist.test.ts` rejects a decorative radius, shadow, or gradient. Do not invent a second terminal palette: define semantic roles once and map them to each renderer.

### 3.2 Design tokens

One semantic token specification, owned by `apps/web/src/app.css`, maps the same roles to CLI colour codes.

| Role | Tokens |
|---|---|
| Surfaces | `--bg`, `--surface-sunken`, `--panel`, `--surface-raised`, `--field` |
| Text | `--text`, `--muted`, `--text-faint` |
| Borders, focus, selection | `--line`, `--line-strong`, `--focus`, `--accent`, `--accent-2` |
| Status | `--ok`, `--warn`, `--error`, `--info` |
| Metric movement and domain roles | `--positive`, `--negative`, `--caution`, `--cost`, `--evaluation` |
| Charts | `--chart-surface`, `--chart-text`, `--chart-muted`, `--chart-faint`, `--chart-equity`, `--chart-drawdown`, `--chart-good`, `--chart-bad`, `--chart-entry`, `--chart-exit`, `--chart-level`, `--chart-event`, `--chart-signal`, `--chart-grid`, `--chart-axis` |
| Spacing, type, shape, motion | `--space-1` … `--space-8`, `--font-sans`, `--mono`, `--text-*`, `--leading-*`, `--radius-*` at `0px`, `--shadow-*` at `none`, `--motion-*`, `--ease` |

Use semantic tokens, not raw values scattered through Svelte components or Rust renderers. The same role must mean the same thing in both interfaces. Colour is never the only signal: pair it with a label, sign, glyph, or status word. The CLI remains understandable without colour. Chart tokens are theme-invariant: every plot and standalone SVG export uses the dark chart surface and chart text roles in both Ink and Paper themes.

The shared role vocabulary is `contracts/design-tokens.json`; values remain renderer-specific, and `check --checker design-tokens` fails when a role is missing from either renderer.

### 3.3 Typography and symbols

The terminal uses a monospace font; the GUI uses strong alignment, tabular figures where appropriate, and consistent column rhythm. Use `✓`, `✗`, `●`, `·`, and `×` consistently, with `succeeded`, `failed`, `running`, `queued`, and `cancelled` beside them. Unicode box drawing is allowed when supported, but every important layout has an ASCII fallback. The `--plain` flag maps glyphs and typographic punctuation to ASCII; JSON never contains ANSI. Never require emoji or special glyphs to understand a result.

## 4. Shared navigation model

### 4.1 Primary navigation

The primary navigation is the same seven groups in the same order:

```text
HOME  DATA  DESIGN  BACKTEST  RESULTS*  RESEARCH  SYSTEM
```

The GUI expresses these groups as a horizontal group tab bar, with a second strip for the screens in the active group. The CLI expresses the same groups in its breadcrumb and `quantrule help groups`; `overview` renders the compact strip, and every other command uses the breadcrumb. The tab strips wrap on desktop and become compact horizontally scrollable strips at narrow widths, automatically keeping the active destination in view; they never hide a destination. Show only real destinations, and always make the active section identifiable without relying on colour.

### 4.2 Breadcrumbs

Breadcrumbs answer **Where am I?** and use the same labels in both interfaces.

```text
GUI:  QuantRule / Results / Backtests / 1a2b3c4d / analysis
CLI:  QUANTRULE / RESULTS / RUN 1a2b3c4d / ANALYSIS
```

The active navigation section answers **Which part of the workstation am I in?** An agent discovers the same context through command help and structured output, never by inferring visual styling.

### 4.3 Command discovery and palette

The GUI command palette (`Cmd/Ctrl+K`) discovers commands, panels, metrics, and recent records; Help starts with task intentions (`help-intentions`) linking to the owning screen. The CLI provides the same discoverability through `quantrule help`, `quantrule help groups`, `quantrule help <command>`, and `quantrule help <command> --json`. Use consistent action names. A command in a GUI action menu corresponds to a real CLI operation with the same meaning and validation. The generated contract names the browser control and test id for each command; do not hand-maintain a second mapping. Do not make navigation depend on a persistent interactive session: every important CLI operation is invocable directly with a complete command and arguments.

## 5. Shared page and output structure

A major GUI view and its CLI equivalent follow the same information order:

1. **Product / workspace identity** — QuantRule and the active research area.
2. **Primary navigation** — the active section is identifiable.
3. **Breadcrumb** — the current object or nested view.
4. **Page or operation title** — a clear, action-oriented name.
5. **Context** — instrument, timeframe, date range, data source, model, strategy, portfolio rule, or backtest as applicable.
6. **Primary information** — the most important metrics, configuration, or results.
7. **Supporting detail** — tables, charts, diagnostics, and explanatory metadata.
8. **Available actions** — relevant next operations, with no hidden GUI-only dependency.
9. **Status and feedback** — validation, progress, completion, warnings, and errors.

The CLI `run analysis` view is the reference shape:

```text
QUANTRULE / RESULTS / RUN 1a2b3c4d / ANALYSIS
────────────────────────────────────────────────────────────
  STATUS               ✓ succeeded
  PERIOD               2025-01-01..2025-12-31 (365 days, 252 points)
  SOURCE               sha256:…
  ASSUMPTIONS          rf=0.00%  confidence=95%  resamples=5000  seed=0

HEADLINE
  TOTAL RETURN         +12.40%
  WIN RATE             54.80%
  MAX DRAWDOWN         8.40%

VIEWS
  charts  trades  equity  compare
NEXT    quantrule run charts 1a2b3c4d ./charts
HELP    help metrics
```

The GUI equivalent uses the same labels, order, grouping, and emphasis. It may use panels, charts, and tables, but must not reorganize the concepts or rename them.

## 6. CLI presentation and interaction rules

### 6.1 Rich output, not mandatory TUI

The CLI is visually composed: clear section headings, consistent separators and alignment, readable tables with stable column names, compact metric groups, explicit status labels, concise hints, useful progress and completion feedback, and clear validation and error messages. Do not require a continuously running TUI, cursor positioning, mouse support, arrow-key navigation, or interactive menus. Direct command execution is the primary interaction model. Optional conveniences are never the only way to reach an operation. The shell uses a fixed content width and never queries the terminal width.

### 6.2 Human-readable output

For ordinary terminal use, render a rich presentation following section 5. The colour contract is explicit: `--color` emits ANSI semantic colour; `--plain` forces ASCII and no colour; `--json` prints the gateway JSON and no ANSI. The default human output is deterministic. TTY detection may control presentation only when the documented flags permit it, and must not silently change meaning or schema. Make the important result visible first; avoid excessive banners, repeated help, unnecessary borders, and output that pushes the result off screen.

### 6.3 Agent-readable output

`--json` is the stable machine-readable form. The payload is the versioned `quantrule.api/v1` contract; the shell adds no second envelope and does not reformat the gateway bytes. A command with a local JSON view, such as `help --json`, documents that view centrally and keeps it stable. Machine-readable output must:

- be valid JSON with a documented, versioned schema;
- use stable field names and types, with units, timeframes, and run context where applicable;
- separate data, status, warnings, and errors;
- avoid ANSI, box-drawing characters, prose banners, and progress animation;
- keep field names and nesting independent of terminal width;
- keep standard output parseable and send diagnostics and progress to standard error;
- return meaningful process exit codes.

Do not let each command invent a response shape. The client contract is the single source for names, parameters, output fields, errors, and browser bindings.

### 6.4 Predictable command behavior

- Every operation has a direct, discoverable command form; use explicit arguments and flags, not hidden interactive state.
- The contract names the command's effect (`read`, `create`, `modify`, `delete`), and help exposes it.
- The contract classifies the GUI preview as `none`, `form`, or `confirmation`; a mutating form or confirmation shows the equivalent command.
- Help describes required and optional inputs, defaults, valid values, and side effects.
- Validation matches the GUI; a command never silently substitutes an important parameter.
- Non-interactive execution never blocks on a prompt; require the argument or return a structured, actionable error.
- Provide a documented non-interactive mode and a colour-off mode.
- Use stable exit codes and error identifiers.
- Read operations are safe to repeat; operations that create, overwrite, or delete artifacts are documented.
- Suggestions are deterministic, based on command structure or validation, never presented as AI insight.

### 6.5 Useful errors

An error states what failed, which input or condition caused it, how to correct it, and where to find detail. Avoid vague messages and raw stack traces as the only feedback. Detailed diagnostics may exist separately, but the primary message is understandable by a person and an agent.

## 7. GUI presentation and interaction rules

The Svelte GUI is a visual expression of the same command-oriented workstation, not a conventional dashboard that hides operations behind ambiguous icons, nested dialogs, or unrelated patterns.

### 7.1 Visible structure

- Use the shared primary navigation and breadcrumb hierarchy.
- Use clear page titles, explicit field labels, and strong section boundaries.
- Prefer aligned data tables for comparable values; use panels for coherent groups, not decoration; offer presentation-only compact/comfortable table density (`density-toggle`) without changing values.
- Keep controls close to the object or data they affect; keep status and feedback in predictable locations and the current instrument, timeframe, period, and research configuration visible when they materially affect the result.
- Keep authentication passwordless: the sign-in screen presents email and verification as two explicit steps, keeps the one-time link confirmation, and places the generated CLI equivalent behind a secondary disclosure. The account hub separates account identity, sessions, agent access, notifications, and research profiles. Never invent a current-session badge when the API does not report one; render server UTC timestamps verbatim.

Use the shared primitives: `DataTable.svelte`, `DescriptionList.svelte`, `StatTile`, `StatusBadge.svelte`, `Card.svelte`, `Tabs.svelte`, `Dialog.svelte`, `ConfirmDialog.svelte`, `EmptyState.svelte`, `CommandPalette.svelte`, and `Toasts`. A new panel uses these before adding a pattern.

### 7.2 Command equivalence

Every GUI domain action maps to the same operation available through the CLI. Where useful, show a **command preview** generated from the same command definition used by the CLI; `CommandPreview.svelte` uses identifiers and placeholders, never a client path. A user can inspect or copy the equivalent command without reverse-engineering the form. Parameter names, defaults, validation, and error semantics match the CLI; a form never silently applies different defaults.

### 7.3 Agent operability and accessibility

Agents and assistive technologies discover and operate the GUI through semantic structure, not visual guesswork.

- Use semantic buttons, links, inputs, selects, tables, and headings.
- Give every control a stable, meaningful accessible name; associate labels, descriptions, units, and validation messages with their controls.
- Expose selected, expanded, disabled, busy, and error states semantically.
- Support keyboard navigation and visible focus.
- Never make essential actions hover-only, colour-only, or drag-and-drop-only.
- Use explicit text labels for consequential actions; avoid icon-only controls.
- Keep accessible names aligned with canonical CLI action names.

The accessibility tree communicates the same hierarchy visible on screen: section, page, selected object, data, status, and available actions.

## 8. Shared components and semantic equivalents

| Shared concept | CLI expression | GUI expression |
|---|---|---|
| Primary navigation | Compact group strip and breadcrumb | Horizontal tabs / navigation bar |
| Secondary navigation | Breadcrumb line | Breadcrumb component |
| Page title | Uppercase heading | Page heading |
| Section | Label and separator | Section heading and panel boundary |
| Metric group | Aligned metric block or fixed-width table | Metric grid or aligned panel |
| Data table | Fixed, labelled terminal table | Accessible data table |
| Status | Text label, glyph, optional colour | Text label, glyph, and status indicator |
| Validation | Field-specific text message | Inline field validation |
| Progress | Plain progress text or bar | Progress indicator with text |
| Command/action | Command syntax and arguments | Labelled control with equivalent operation |
| Help/discovery | `help`, `help groups`, `help <command> --json` | Help view and searchable command palette |
| Logs/diagnostics | Structured terminal output | Inspectable log or diagnostic panel |
| Empty state | Explicit no-results message and next action | Empty-state panel with equivalent next action |

Do not create a GUI-only concept without deciding its CLI representation. Do not create a CLI-only operation unreachable from the GUI unless it is explicitly a developer or diagnostic facility.

## 9. Research data, metrics, and charts

### 9.1 Metric context

A metric never appears as an isolated number when its meaning depends on context. Include unit and scale; instrument and timeframe; evaluation period; data source or dataset identity; model, strategy, and portfolio configuration; sample size or observations; and the calculation or convention when ambiguity is possible. Use consistent precision and formatting across both interfaces. Do not round the same value differently unless the compact form is explicitly display-only and the full value remains inspectable. Define metric semantics once in the generated contract and the [metric dictionary](manual/21-metric-dictionary.md). Maximum drawdown, for example, has one documented calculation and sign convention; individual screens do not redefine it.

### 9.2 Price and OHLCV data

Keep candle data explicit: open, high, low, close, and volume. Display the instrument, timeframe, timestamp convention, and covered period when relevant. Do not imply that candle data contains information it does not contain.

### 9.3 Chart behavior

Charts answer research questions; they do not decorate. Use consistent terminology, scales, axes, legends, colours, and interactions in both renderers. Preserve the relationship between price and volume, model measurements, strategy events, portfolio constraints and their effects, and backtest performance and risk. Each series has a persistent legend or label. Never communicate an event, risk condition, or result solely through colour. Any GUI interaction that reveals exact values has a CLI-equivalent way to inspect the underlying data or event. Canonical chart ids are defined once in the generated contract; the browser Charts tab and `run charts` use the same ids.

### 9.4 Avoid misleading emphasis

Do not prioritize return while hiding drawdown, risk, sample size, or evaluation period. Present performance and risk as related evidence. Do not imply that historical backtest results guarantee future outcomes.

## 10. State, status, and feedback

| State | Meaning |
|---|---|
| `ready` | Configured and available, not started |
| `queued` | Accepted and waiting |
| `running` | An operation is in progress |
| `succeeded` | Finished successfully |
| `warning` | Completed or available with a condition that needs attention |
| `failed` | Did not complete successfully |
| `cancelled` | Explicitly cancelled |
| `no data` | No qualifying data for the requested view or operation |

The run lifecycle uses `queued`, `running`, `succeeded`, `failed`, and `cancelled`; validation and availability add `ready`, `warning`, and `no data`. Use the same labels in CLI, GUI, logs, and structured output. Do not invent near-synonyms such as “done”, “finished”, and “complete”. A missing measurement is null with a stable unavailable reason, never zero; a valid zero is a value. Progress feedback is useful and truthful. Do not show a fabricated percentage. In non-interactive output, progress must not corrupt machine-readable standard output. After an operation, state the outcome and identify the resulting artifact or next operation.

## 11. Interaction principles

- **Explicit over implicit:** show the parameters and context that determine a result.
- **Discoverable over hidden:** expose actions and valid inputs through help, labels, and guidance.
- **Consistent over clever:** the same verb, parameter, status, and metric mean the same everywhere.
- **Inspectable over opaque:** configurations, model outputs, strategy decisions, portfolio constraints, and backtest results are independently inspectable.
- **Reversible where practical:** configuration changes are clear and users can inspect what changed.
- **No surprise side effects:** viewing results does not mutate configurations; a backtest does not imply live execution.
- **Keyboard-friendly:** common GUI actions are reachable without a mouse; CLI operations are directly invocable.
- **Context-preserving:** moving between a backtest, its configuration, and its results retains the relevant identity and parameters.

Do not add conversational or anthropomorphic language to system output. Use precise operational language.

## 12. Architecture and implementation guidance

### 12.1 Shared domain operations

Both interfaces call the same `quantrule.api/v1` gateway operations and validation logic. The Svelte GUI does not reimplement business rules that exist in the Rust layer. The CLI has no separate interpretation of a model, strategy, portfolio rule, or backtest. Neither client sends a server filesystem path; domain requests carry identifiers, while local import/export paths are client-native adapters around shared operations.

### 12.2 Shared command and capability definitions

One central definition in `contracts/client-surface.json` is generated into the shell and browser. It defines canonical operation names, required and optional parameters, defaults and valid values, validation, output and status semantics, whether an operation reads, creates, modifies, or deletes an artifact, its GUI preview surface, the browser control or view, related commands, an example, a documentation link, and stable error codes. Use it for CLI help, structured output, GUI previews, and agent documentation. Do not hand-maintain copies of syntax and defaults. `check --checker design-conformance` proves the cross-interface fields: effect and preview coverage, a real panel guide and browser component, an example, docs, and a preview surface for a form or confirmation.

### 12.3 Shared design tokens and component contracts

Document tokens and component behavior independently of rendering technology and map them to Svelte styles and Rust terminal styles. Review a semantic-role change in both interfaces.

### 12.4 Avoid renderer-specific business logic

Renderers handle presentation and input only. They do not calculate independent research metrics, apply different validation, or make domain decisions. Domain results come from shared Rust logic. The gateway returns codes; each client maps codes to words through the generated label table.

## 13. Quality and parity checklist

A feature is not complete until its CLI and GUI experiences are checked together.

### Product and behavior

- [ ] Available in both interfaces, or the exclusion is documented as developer-only.
- [ ] Both interfaces invoke the same gateway operation.
- [ ] Parameter names, defaults, and validation match.
- [ ] Result and state transitions match.
- [ ] No GUI-only or CLI-only domain behavior exists.
- [ ] The command effect and preview classification are present, and a mutating form or confirmation shows the equivalent command.

### Visual and navigation

- [ ] The active primary section is clear.
- [ ] Breadcrumbs identify the same location in both interfaces.
- [ ] Labels, terminology, ordering, and information priority match.
- [ ] The brutalist visual language and shared token roles are recognizable in both.
- [ ] Tables and metrics are aligned, legible, and consistently formatted.
- [ ] Colour is not the sole carrier of meaning.
- [ ] CLI output degrades cleanly without colour or Unicode.

### Agent and accessibility

- [ ] The CLI operation is invocable without interactive prompts.
- [ ] Machine-readable output is valid, versioned, and documented.
- [ ] Standard output remains parseable in machine mode.
- [ ] Errors identify the cause and a corrective action.
- [ ] GUI controls have semantic roles, accessible names, and exposed states.
- [ ] Essential GUI actions are keyboard accessible and not hover-only.
- [ ] GUI action labels correspond to canonical operation names.

### Research correctness

- [ ] Instrument, timeframe, period, and relevant configuration are visible.
- [ ] Metric definitions and display conventions are consistent.
- [ ] Model, strategy, and portfolio responsibilities remain separate.
- [ ] Charts identify series and expose exact values where relevant.
- [ ] The interface describes historical research, not live or paper trading.

## 14. Definition of done

A researcher can move between the CLI and GUI without relearning QuantRule: the same sections, terms, context, parameters, metrics, statuses, and actions are recognizable in both. A human understands the CLI at a glance without parsing raw debug output. An agent operates the same CLI deterministically without relying on colour, layout, prompts, or visual navigation. A human or agent using the GUI encounters the same operation model, with semantic controls and an inspectable relationship to the corresponding command.

**The goal is not to make the CLI imitate a browser or the GUI imitate a terminal literally. The goal is to make both feel like two precise, visual expressions of the same QuantRule research workstation.**
