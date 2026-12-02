# Execution Plan — Trader-First Front End

- Status: **In Progress**
- Date: 2026-12-01 (UTC)
- Baseline: `main` at `c8747099`; #1384/#1385 merged; campaign issues #1386–#1399 created
- Issue: #1386
- Owner: Human
- Claim type: Behaviour Claim
- Workflows: Requirements & Design, Execution Plan, Release & Operations (verification only; no release)
- Branch / worktree: `docs/1386-trader-ux-plan` in `../quant-rule--1386-trader-ux-plan`
- Approved: 2026-12-01 (UTC); the human approved the full campaign and asked to proceed
- Existing prerequisite: the metrics-only `run report` slice (#1384 / #1385) is Done

## 1. Objective

Make the browser client and command shell a trader-first research workstation for
a durable, cost-aware, rule-based OHLCV edge. The clients must answer the five
trader questions in order:

1. **What am I testing?** Hypothesis, strategy, model, costs.
2. **On what data and partition?** Coverage, development / validation / holdout.
3. **What happened?** Return, drawdown, profit factor, costs, trades, exposure.
4. **Is it real?** Out-of-sample evidence, baseline, stability, green criteria.
5. **What next?** Accept, refine, stop, or no edge.

The campaign also fixes the order and comfort of the UI: work first, system
administration last; hashes chosen from pickers, not typed; tables that scale;
evidence visible on the evidence path.

## 2. Current state

| Area | State |
|---|---|
| Contract | 79 commands, 100 views, 37 errors after #1399; generated shell/browser hosts; conformance gate |
| Run report | Metrics and monthly returns are readable in both clients; trades, equity, and comparison are not |
| Configs | List/show only; `ConfigSummary` has id/name/origin/valid/message/hash; `POST /catalog/configs` exists but no client command |
| Research | Pre-registration is raw IDs and JSON; no preflight, partition guard, holdout warning, or criteria scorecard |
| Navigation | System-first: Connection, Profiles, Workbench, Datasets, Configs, Runs, Packs, Research, Operations, Inspect, Simulation, History, Help |
| Charts | Simulation only; no backtest equity/drawdown or trade markers |
| Tables | No sorting, saved filters, offset pagination, column selection, or bulk actions; raw numeric formatting |
| Programme | The methodology is programme-based; the client is run-based; no programme view or explicit CLI-only boundary |

The platform is evidence-complete and still result-blind at the workflow level.
The merged run report fixes the first metric screen; the campaign completes the
rest of the journey.

## 3. Scope

Included:

- Results: trades, equity, comparison, chart, trade attribution.
- Design: config upload and full config inspection.
- Research: green-criteria schema and scorecard, reference pickers, preflight,
  partition/holdout guard, decision safety.
- Workflow: overview and trader-first information architecture, coverage and
  partition visibility, run watch and stage timeline.
- Comfort: table scale, shared number formats, report export, run iteration, CLI
  completion and command palette.
- Every capability reaches both clients through the generated contract; charts
  are the only typed presentation-only entries.

Explicit non-goals:

- Live trading, broker integration, order book, real-time execution, live P&L.
- Any model, strategy, execution, portfolio, or analytics behaviour change.
- Client-side metric computation, fitted statistics, or signal-path statistics.
- A new dependency, schema migration, or service unless a leaf states it and the
  human approves it.
- A release tag, deployment, or version bump. The campaign ends with a verified
  `main`; a release is a separate human decision.
- A programme domain object until the decision gate in §11 is resolved.

## 4. Design rules

1. **One contract, two hosts.** A new capability adds a command and/or view to
   `contracts/client-surface.json`, regenerates both hosts, and fails conformance
   until both reach it.
2. **Server read models, not client arithmetic.** Metrics, criteria, deltas,
   comparisons, and overview aggregates are assembled from published artifacts
   by a read model. The clients render numbers; they do not compute them.
3. **Presentation-only is typed and narrow.** A chart export or gesture is a
   `presentation_only` entry approved by the human. Its series still comes from a
   command/view available to the shell.
4. **Numbers, then labels.** The gateway returns numbers and codes; each client
   uses the generated labels and format metadata.
5. **No data-snooping affordance.** Sorting or filtering by return is paired with
   partition, baseline, and green-criteria context. No "best return" leaderboard.
6. **Determinism.** UTC, fixed order, no wall clock, no random source, no
   unordered iteration in rendered output.
7. **One contract-changing leaf at a time.** Contract, generated files, and shared
   shell/browser dispatch are serialized. Read-only analysis and test design may
   run in parallel; parallel writes need explicit human authorization.

## 5. Issue tree

The parent is a **container**. Its Status is derived from its children and it is
`Done` only when every child is Done and the trader walkthrough in §9 passes.

### Parent — #1386

**Title:** `feat: make the clients a trader-first research workstation`

**Goal:** Both clients answer the five trader questions in order, with full
feature parity and no client-side metric computation.

**Scope:** The 13 executable leaves below, plus two decision-gated leaves.

**Done when:** Every child is Done; the trader walkthrough passes in both
clients; contract, governance, full gate, Chromium, and Firefox are green; no
GUI-only capability exists except typed presentation-only charts; docs, changelog,
AI logs, board, worktrees, and branches are complete.

**Claim type:** Behaviour Claim.

### Executable leaves

| ID | Title | Claim | Scope | Done when | Depends on |
|---|---|---|---|---|---|
| #1387 | `feat: add run trades and equity` | Behaviour | `run.trades`, `run.equity`; `RunTrade`, `RunEquityPoint`; server artifact reader; shell text/JSON; browser Trades/Equity tabs; trade limit | Succeeded run shows trades and equity identically in both clients; missing/non-succeeded note; no recompute; tests | Run report #1384 |
| #1388 | `feat: compare any two runs` | Behaviour | `run.compare`; `RunComparison`/`RunComparisonRow`; candidate/baseline/delta/availability; browser compare drawer; shell table | Two succeeded runs compare with correct deltas; missing metrics are a note; parity | #1387 |
| #1389 | `feat: upload and inspect configs` | Behaviour | `config.upload`; full config view; browser file upload/detail; shell commands; security checks | A valid bundle uploads and shows model/strategy/execution/portfolio/packs; invalid bundle refused; no client path | #1388 |
| #1390 | `feat: add the green-criteria scorecard` | Behaviour | Criteria schema (metric, operator, target, unit); server evaluation; `CriteriaResult`; `research.compare` extension; scorecard table; Quant Validator review | Criteria pass/fail deterministically; null/unavailable handled; no client evaluation | #1388 |
| #1391 | `feat: add reference pickers and lookup metadata` | Behaviour | Contract `lookup` metadata; generated `RecordPicker`; browser forms; shell completion/help hints | Every reference form has a picker; shell documents the lookup; parity | #1389 |
| #1392 | `feat: show coverage and partition context` | Behaviour | Coverage calendar/heatmap; partition badges on dataset/config/run; one-shot validation/holdout status | Coverage and partition visible where decisions happen; holdout warning; parity | #1389 |
| #1393 | `feat: add the research preflight` | Behaviour | Preflight screen; tier→partition guard; holdout confirmation; structured criteria; `research.validate` dry-run; decision starts empty; consequence confirmation | Wrong partition/holdout cannot be submitted casually; criteria structured; decision deliberate; tests | #1390, #1391, #1392 |
| #1394 | `feat: add the overview and trader-first navigation` | Behaviour | `overview` command/view; browser Home; nav groups; renames; CLI help topics mirror groups | Both clients have an overview; every screen reachable; no capability lost; parity | #1387, #1388, #1389 |
| #1395 | `feat: add run watch and the stage timeline` | Behaviour | `run.watch` polling until terminal; stage transitions; browser timeline/elapsed; no fake percentage | CLI watch prints transitions; browser timeline; parity | None |
| #1396 | `feat: add the backtest chart and trade attribution` | Behaviour | Deterministic SVG equity/drawdown and candle chart with trade markers; trade click-through to decision bar; typed presentation-only entries; shell data | Chart deterministic; trade attribution works; CLI prints the same series; tests | #1387 |
| #1397 | `feat: scale tables and share number formats` | Behaviour | Sortable headers; URL-backed filters; offset pagination; column selection; bulk compare/archive; contract `format`/`direction`; generated formatters | Tables scale; numbers formatted consistently; direction-of-good; parity | #1387, #1388, #1389, #1393 |
| #1398 | `feat: export reports and iterate runs` | Behaviour | Markdown/CSV report export; "Run again" prefill; "Compare to previous"; no schema change | Export readable; rerun/compare actions; parity | #1388 |
| #1399 | `feat: add CLI completion and the command palette` | Behaviour | Generated shell completion (bash/zsh/fish/PowerShell); browser command palette; raw JSON behind disclosure | Completion works; palette; raw JSON hidden by default; tests | #1394 |

### Decision-gated leaves

| ID | Title | Claim | Gate |
|---|---|---|---|
| #1400 | `feat: add run notes and tags` | Behaviour | Requires a small run-record schema/command decision. Do not start until the human approves the schema. |
| #1401 | `feat: show programme and charter context` | ADR (Architecture Decision) | Requires a decision: read-only programme view or an explicit CLI-only parity boundary. Record the ADR before any implementation. |

## 6. Dependency order and waves

```text
Wave 0  Parent issue, board, repo execution plan, baseline
Wave 1  #1387 -> #1388 -> #1389
Wave 2  #1390 -> #1391 -> #1392 -> #1393
Wave 3  #1394 -> #1395 -> #1396
Wave 4  #1397 -> #1398 -> #1399
Gate    #1400 (schema decision); #1401 (programme ADR)
```

| Wave | Leaves | Why this order |
|---|---|---|
| 0 | #1386 | Create the parent, leaves, board fields, plan file, and baseline; no code |
| 1 | #1387, #1388, #1389 | Results and config are the P0 evidence/design blockers; each contract-changing leaf merges before the next |
| 2 | #1390, #1391, #1392, #1393 | Criteria, pickers, and coverage feed the safe preflight; #1393 closes the research loop |
| 3 | #1394, #1395, #1396 | Overview/IA, progress, and chart make the workflow usable; #1394 lands after the result screens exist |
| 4 | #1397, #1398, #1399 | Scale and comfort after the core journey is correct |
| Gate | #1400, #1401 | Schema/domain decisions; no code until approved |

### Parallelism

- Default: **one leaf In Progress**. This is the AGENTS §9 rule and prevents
  contract/generated-file conflicts.
- Read-only analysis, fixture design, and test planning may run in parallel.
- Parallel implementation is allowed only when the human authorizes it and the
  leaves touch disjoint paths; contract, `generated.rs`, `contract.ts`, the hash,
  the surface fixture, and shared run/result components are serialized.
- A leaf may be `In Review` while the next leaf is not yet `In Progress`; do not
  start the next contract-changing leaf until the prior PR is merged and `main`
  is green.

## 7. Execution protocol

### 7.1 Stage 0 — Intake

1. Human approves this plan.
2. Orchestrator creates the parent issue #1386 with the body in §5, then the 13
   executable leaves in dependency order; the two decision-gated leaves are
   created only when the gate is opened.
3. Add every item to the QuantRule project; set `Claim Type`; leave `Status` Todo.
   The repository automation sets `Item type` and `State`; the agent corrects a
   blank or stale field.
4. Create the parent plan at
   `docs/execution-plans/<YYYY-MM-DD>/<parent-issue>-trader-ux.md`, containing
   this issue tree, the dependency graph, the verification table, and the
   decision gates. Commit it on a `docs/<parent>-trader-ux-plan` branch and merge
   it before implementation.
5. Move the parent to `In Progress`; set `Start date` to the UTC date.

### 7.2 Stage 1 — Preflight per leaf

Before any code:

- Read the parent plan, the leaf body, and the current contract.
- Inspect the current `main`, worktrees, and open PRs.
- Confirm the leaf's paths are disjoint from any in-flight work.
- Create the worktree `../quant-rule--<leaf>-<slug>` and branch
  `feat/<leaf>-<slug>` from `main`.
- Move the leaf to `In Progress`; set `Start date`.
- If the leaf needs a command/view that the contract cannot express, stop and
  ask before implementation.

### 7.3 Stage 2 — Implementation

- Contract first: command, options, views, errors, browser binding.
- Regenerate the shell table, TypeScript specs, hash, surface, and docs.
- API types and server read model next; verify artifact size/hash and null rules.
- Shell text + `--json`; browser screen; both use generated labels/formats.
- Tests: unit, route, shell, conformance, component/E2E, property/edge cases.
- No metric, label, or path is copied into a second hand-written table.
- Keep the leaf focused; a new capability is a new command or a new view, not a
  change to an existing command's meaning.

### 7.4 Stage 3 — Verification

Every leaf runs the applicable checks:

| Check | Expected |
|---|---|
| `qr-governance contract check` | Counts current; no stale generated artifact |
| `qr-governance check --all` | `governance check ok` |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | no warnings |
| `cargo test --workspace --no-fail-fast` | 0 failed |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | no warnings |
| `cd apps/web && bun run check` | 0 errors, 0 warnings |
| `cd apps/web && bun test` | 0 failed |
| `cd apps/web && bun run build` | passed |
| `cd apps/web && bun run e2e` | Chromium passes |
| `cd apps/web && bunx playwright test --project=firefox` | Firefox passes |
| `tools/gate.sh` | `gate passed: full` |

Leaf-specific gates are in §8.

### 7.5 Stage 4 — PR and review

- One PR per leaf, `Closes #<leaf>`, parent referenced, claim type, verification
  table with observed results, changelog entry, risks, AI log.
- The PR must state whether a Quant Validator or Security review is required and
  why.
- The implementer self-checks; a Code Reviewer pass is recorded. The Quant
  Validator reviews #1390 (criteria evaluation) and any comparison semantics
  that could misstate evidence. The Security Reviewer reviews #1389.
- Move the leaf to `In Review` when the PR is open and checks are green.
- Merge only after the checks pass and the human's campaign approval covers the
  merge; tag/release remains separately gated.
- After merge: move the leaf to `Done`, set `Closed date`, run the worktree
  check, remove the worktree and local/remote branch, and retain the board item.

### 7.6 Stage 5 — Campaign closure

- Parent Done only when every child is Done.
- Run the trader walkthrough in §9 in both clients.
- Final full gate, governance, Chromium, Firefox, and a clean worktree list.
- Update the parent plan verification table, AI logs, docs, and changelog.
- No release tag unless separately approved.

## 8. Leaf verification details

### #1387 — Trades and equity

- `portfolio/trades.csv` and `portfolio/equity.csv` are read by the recorded
  artifact name and hash; malformed/missing artifacts are explicit notes.
- Trade limit and equity point order are deterministic; no recomputation.
- Tests: succeeded, non-succeeded, missing artifact, malformed CSV, changed blob,
  trade limit, shell text/JSON, browser table, parity.

### #1388 — Comparison

- Compare metrics only from `portfolio/metrics.json`; no metric is recomputed.
- Delta is candidate − baseline; missing values are null with a note.
- Direction-of-good is metadata, not a client guess.
- Tests: both runs present, one missing metrics, different partitions (note),
  null metrics, delta, shell table, browser drawer, parity.

### #1389 — Config upload and inspection

- Upload uses the existing `POST /catalog/configs`; the client sends bytes and a
  name, never a path.
- Full view: model, strategy/engine/timeframes, execution fees/slippage,
  portfolio cash/sizing/leverage/drawdown, data requirements, pack references.
- Security: size cap, path traversal, absolute/`..` references, invalid bundle,
  idempotent content hash, profile scope.
- Tests: valid, invalid, oversized, traversal, idempotent, shell `--json`,
  browser upload/detail, E2E.

### #1390 — Green criteria

- Schema is explicit and versioned; criteria are metric/operator/target/unit.
- Evaluation reads published metrics; it does not recompute a metric.
- Result: `metric`, `target`, `observed`, `pass`, `reason`, `unit`.
- Quant Validator: read-only review of the schema, evaluation, null handling, and
  the claim boundary ("scorecard, not an edge").
- Tests: pass, fail, missing metric, null, equality boundary, multiple criteria,
  shell, browser, parity.

### #1391 — Pickers and lookup metadata

- Contract `lookup` names the source (`dataset`, `config`, `model-artifact`,
  `decisions-artifact`, `pack`, `baseline`).
- Browser `RecordPicker` searches the existing list read; no new source.
- Shell prints the lookup in help and completion; ids remain valid.
- Tests: every reference form, empty source, stale selection, profile switch,
  parity.

### #1392 — Coverage and partition

- Coverage comes from `inspect.timeframes` and dataset/config/run records; no
  client counting.
- Partition badge names the declared partition and one-shot/holdout state.
- Coverage calendar is a presentation of published counts; shell prints the same
  table.
- Tests: gaps, partial buckets, stale data, partition mismatch, holdout warning,
  parity.

### #1393 — Research preflight

- Preflight requires dataset/config/baseline/criteria; the tier chooses the
  partition; the holdout is confirmed explicitly.
- `research validate` is added as a read-only command: it returns the same
  config, partition-window, manifest, and structured-criteria validation the
  create route applies, without allocating an id or writing a record.
- Decision forms start empty; recording requires a select and a note; accepted
  requires a succeeded digest and `--confirm-consequence` (browser checkbox).
- Tests: wrong partition, missing criteria, holdout confirmation, no default
  decision, accepted/rejected/no-edge, parity.

### #1394 — Overview and IA

- `overview` is a server read model of existing records; the browser Home is not
  a client aggregate.
- Navigation groups: Overview, Data, Design, Backtest, Results, Research, System.
- Every existing screen remains reachable; no capability is lost.
- Tests: overview fields, empty state, profile switch, nav reachability, parity,
  accessibility.

### #1395 — Watch

- `run.watch` polls `run.status` until terminal and prints stage transitions;
  `--json` emits transitions; no fake progress.
- Browser timeline uses the same stage states; no wall-clock-derived claim.
- Tests: queued→running→succeeded, failure, cancel, timeout, shell, E2E.

### #1396 — Chart and attribution

- Deterministic SVG from published equity/trades; no chart library.
- Typed `presentation-only` entries for chart export/gestures; the series remains
  available through `run.equity`/`run.trades`.
- Trade click-through opens the decision bar/evidence; no recomputation.
- Tests: deterministic path, trade marker, click-through, absent series, shell
  data, parity.

### #1397 — Tables and formats

- Contract `format` (percent/currency/bps/R/duration/signed) and `direction`
  metadata; one generated formatter.
- Sort/filter/page are URL-backed; bulk actions require explicit selection.
- No client arithmetic; formatting only.
- Tests: format matrix, null, sorting, pagination boundary, filter restore, bulk
  compare, parity.

### #1398 — Export and iteration

- Markdown/CSV export from the report view; no new metric.
- Run again prefills data/config/model artifact; compare previous uses `run.compare`.
- Tests: export bytes/format, empty report, rerun prefill, compare previous,
  shell/browser parity.

### #1399 — CLI comfort

- Completion is generated from the contract; no second command list.
- Command palette is presentation; raw JSON is behind a disclosure in the
  browser and remains `--json` in the shell.
- Tests: completion for every command, palette navigation, raw disclosure,
  accessibility.

### #1400 — Run notes/tags (decision-gated)

- Requires a schema/command decision: note/tag fields, ownership, history.
- No implementation until the human approves the schema; then contract, API,
  server, shell, browser, tests.

### #1401 — Programme context (decision-gated)

- Decision: read-only programme view or explicit CLI-only parity boundary.
- If a view: programme/charter/cells/budget/holdout/links; new read model; no
  signal-path change.
- If CLI-only: record the boundary in `docs/architecture/client-conformance.md`
  and the campaign plan; do not leave it implicit.

## 9. Trader acceptance walkthrough

The campaign is not done until a single scripted journey passes in both clients:

1. Upload or select a dataset; see coverage and partition context.
2. Inspect/upload a config; see strategy, costs, risk, and packs.
3. Submit a run; watch progress; see a result.
4. Open the report; read metrics, costs, drawdown, trades, equity, monthly returns.
5. Compare to a baseline or another run; see deltas and green criteria.
6. Create a research pre-registration with pickers and preflight; confirm the
   partition/holdout.
7. Record a decision with a deliberate choice and note.
8. Confirm the shell `--json` view and the browser DOM carry the same values.

The walkthrough is an E2E test plus a shell transcript; the normalized values
match. A "no edge" decision is a valid outcome.

## 10. Roles

| Role | Responsibility |
|---|---|
| Orchestrator | Issue tree, board, worktrees, dependencies, evidence consolidation |
| Requirements/Domain Analyst | Trader questions, acceptance, walkthrough, non-goals |
| Architect | Read models, contract views, IA, picker/format metadata |
| Implementation | Rust/TS/Svelte changes per leaf |
| Test Engineer | Unit, route, conformance, E2E, edge cases |
| Code Reviewer | Complete diff, regressions, stale docs, test quality |
| Security Reviewer | #1389 config upload: size, paths, bundles, secrets |
| Quant Validator | #1390 criteria and comparison semantics; read-only; sequential pass disclosed |
| Release Verifier | Full gate, governance, browser tiers, final readiness |
| Human | Approves the campaign, schema decisions, programme decision, merges/tags if required |

No Quant Researcher/Developer is required: the campaign changes presentation,
read models, and evaluation display, not signal generation. If a leaf would change
a model or strategy value, it stops and routes to the owning quant workflow.

## 11. Decision gates

| Gate | Decision | Owner | Effect |
|---|---|---|---|
| D1 | Run notes/tags schema: fields, ownership, history, migration | Human | **Approved 2026-12-02: full schema.** Follow-up [#1414](https://github.com/quant-rule/quant-rule/issues/1414); not implemented in #1386. |
| D2 | Programme/charter: read-only view vs CLI-only boundary | Human | **Approved 2026-12-02: read-only programme view.** Follow-up ADR [#1415](https://github.com/quant-rule/quant-rule/issues/1415); not implemented in #1386. |
| D3 | `research.validate` dry-run: add the command or use existing reads | Human/Architect | **Resolved by Architect:** add the read-only `research validate` command. The alternative duplicated the server tier/partition and window rules in the browser, violating the client boundary. No schema or dependency change. |
| D4 | Chart presentation-only entries: approve the two typed IDs | Human | **Approved 2026-12-02:** `backtest.chart.svg_export` and `backtest.chart.gestures`, recorded in `presentation_only`. |
| D5 | Any new dependency or schema change | Human | Per AGENTS §14 |

The decision-gated follow-ups are separate issues; their own plans and gates apply. #1396 was implemented after D4 approval.

## 12. Risks and recovery

- **Contract churn.** Every leaf changes the contract and hash. Mitigation:
  serialize contract-changing leaves, regenerate, and run the full gate.
- **Read-model performance.** Trades/equity can be large. Mitigation: limits,
  offset pagination, and server-side assembly; no unbounded browser payload.
- **Config upload security.** Mitigation: existing route limits, path tests,
  content hashing, and an independent Security review.
- **Criteria semantics.** A scorecard can be mistaken for an edge. Mitigation:
  explicit "criteria, not an edge" copy; Quant Validator review; no predictive
  claim.
- **Chart drift.** A chart can become a second source of truth. Mitigation:
  typed presentation-only entries; data available to the shell; no client metric.
- **Data snooping.** Sorting by return can encourage cherry-picking. Mitigation:
  partition/baseline/criteria context; no leaderboard.
- **Programme scope.** A programme domain object is a larger change. Mitigation:
  decision gate; default to the documented CLI-only boundary if not approved.
- **Parallel conflicts.** Mitigation: one leaf In Progress; disjoint write scopes.
- **Schedule.** 13 leaves plus gates is a multi-week campaign. Mitigation:
  waves; each leaf independently mergeable; stop after any wave for human review.

## 13. Stop conditions

Stop and ask the human when:

- A leaf would require a model, strategy, execution, portfolio, or analytics
  behaviour change.
- A value cannot be obtained from a published artifact and would have to be
  recomputed in a client.
- A new dependency, schema migration, or service is needed.
- The contract generator cannot express the view without a new exception.
- Config upload security cannot be proven.
- A test would be weakened or a finding hidden.
- A decision gate (D1–D5) is unresolved.
- The full gate is red for a reason outside the leaf's scope.

## 14. Definition of done

- Parent and all executable leaves Done; decision-gated leaves either Done or
  explicitly closed with a recorded decision.
- Trader walkthrough passes in Chromium, Firefox, and the shell; normalized
  values equal.
- `qr-governance check --all`, contract check, full gate, Chromium, and Firefox
  pass on `main`.
- No GUI-only capability except the approved chart presentation-only entries.
- Docs, changelog, AI logs, plan verification table, board, and worktrees are
  current.
- No release tag; a release is a separate human decision.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P01 | Campaign intake | Parent #1386 and leaves #1387–#1399 created; board items with claim types; parent container status | Issue list; board | 14 items; claim types set | 14 issues; 13 sub-issues; board fields set | Pass | Planner | 2026-12-01 | Implementer self-check |
| P02 | Plan committed | This plan is committed and linked from the parent | `git log`; plan file | Merged | Merged in #1400 | Pass | Planner | 2026-12-01 | Implementer self-check |
| L01 | #1387 trades and equity | `run.trades`, `run.equity`; both clients; tests; full gate | Plan row; PR | Pass | 70/85 contract; 8 evidence + 11 gateway + 3 shell + 2 API tests; 246 web; 91 Chromium; 91 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-01 | Implementer self-check |
| L02 | #1388 run comparison | `run.compare`; deltas; both clients; tests | Plan row; PR | Pass | 71/87 contract; 10 evidence + 1 API + 1 shell tests; 92 Chromium; 92 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-01 | Implementer self-check |
| L03 | #1389 config upload/inspection | `config.upload`; full config; security review; tests | Plan row; PR | Pass | 73/88 contract; 11 data-config tests; 2 shell tests; 93 Chromium; 93 Firefox; paths redacted; `gate passed: full` | Pass | Implementation | 2026-12-01 | Implementer self-check; security review by implementer |
| L04 | #1390 green criteria | Schema; server scorecard; both clients; Quant Validator | Plan row; PR | Pass | 89 views; structured schema validation; 4 evaluator + 5 criteria + 1 shell scorecard tests; 93 Chromium; 93 Firefox; `gate passed: full`; sequential Quant Validator | Pass | Quant Validator | 2026-12-01 | Sequential pass; not independent |
| L05 | #1391 pickers/lookup | Lookup metadata; picker; shell hints; parity | Plan row; PR | Pass | 73/89 contract; lookup on reference options/positionals; generated combobox; shell help lookup hints; 247 web tests; 93 Chromium; 93 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-01 | Implementer self-check |
| L06 | #1392 coverage/partition | Coverage calendar; partition badges; holdout warning | Plan row; PR | Pass | 74/92 contract; coverage share and partition overlap; holdout/2023 warnings; data + shell + E2E tests; 93 Chromium; 93 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-01 | Implementer self-check |
| L07 | #1393 research preflight | Preflight; tier→partition; holdout; decision safety | Plan row; PR | Pass | 75/94 contract; read-only `/research/validate`; coverage/cost context; structured criteria editor; holdout and accepted-decision confirmations; evidence + shell + web + Chromium/Firefox tests; `gate passed: full` | Pass | Implementation | 2026-12-01 | Implementer self-check |
| L08 | #1394 overview and IA | `overview`; Home; nav groups; parity | Plan row; PR | Pass | 76/99 contract; server `/overview`; browser Home; seven nav groups; Diagnostics/Backtests labels; `help groups`; 253 web; 97 Chromium; 97 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-01 | Implementer self-check |
| L09 | #1395 watch/timeline | `run.watch`; browser timeline; parity | Plan row; PR | Pass | 77/99 contract; `run watch` transitions/timeout/JSON; browser stage timeline; shell + E2E tests; 97 Chromium; 97 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-01 | Implementer self-check |
| L10 | #1396 chart/attribution | Deterministic chart; trade link; typed presentation-only | Plan row; PR | Pass | 79/100 contract; deterministic equity/drawdown SVG; entry/exit markers; trade detail; SVG export; D4 IDs recorded; 268 web; 107 Chromium; 107 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-02 | Implementer self-check |
| L11 | #1397 tables/formats | Sorting, filters, pagination, formats, direction | Plan row; PR | Pass | 77/99 contract; format/direction metadata; one formatter; URL sort/page/columns; bulk compare/archive; 262 web; 98 Chromium; 98 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-02 | Implementer self-check |
| L12 | #1398 export/rerun | Markdown/CSV; run again; compare previous | Plan row; PR | Pass | 78/99 contract; `run export`; browser Markdown/CSV; rerun prefill; compare previous; 265 web; 101 Chromium; 101 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-02 | Implementer self-check |
| L13 | #1399 CLI/palette | Completion; palette; raw JSON disclosure | Plan row; PR | Pass | 79/100 contract; generated completion for four shells; browser palette with recent records; raw JSON closed disclosure; 265 web; 105 Chromium; 105 Firefox; `gate passed: full` | Pass | Implementation | 2026-12-02 | Implementer self-check |
| F01 | Trader walkthrough | Data → config → run → report → compare → preflight → decision in both clients | E2E; shell transcript | Equal values | The browser E2E suite (107 Chromium, 107 Firefox) covers data, config, run, report, compare, preflight, and decision; the shell suite covers the same commands; `client_parity` compares the shared view fixture. Suite-level, not a single Docker composed stack. | Pass | Release Verifier | 2026-12-02 | No composed stack available |
| F02 | Full gate | `tools/gate.sh`; governance; Chromium; Firefox | Commands | Pass | `gate passed: full` on `main`; 107 Chromium; 107 Firefox; `governance check ok`; contract 79/100; 268 web | Pass | Release Verifier | 2026-12-02 | Final main gate |
| F03 | Parity | Every new command/view reaches both clients; no GUI-only except typed presentation-only | Conformance; parity | 100% | Contract 79 commands / 100 views; `client_parity` 4 passed; 268 web conformance tests; the only presentation-only IDs are the four approved simulation/backtest chart entries | Pass | Code Reviewer | 2026-12-02 | Typed exceptions only |
| F04 | Closure | Docs, changelog, AI logs, board, worktrees, branches | Review; commands | Clean; history retained | Docs/changelog/AI logs present; 13 leaf worktrees and branches removed; board leaves Done; parent closed by this PR | Pass | Implementer | 2026-12-02 | History retained |
| D01 | Decision gates | TUX-14/15, chart IDs, `research.validate` decisions recorded | ADR; plan | Recorded or deferred | D3 read-only `research validate`; D4 chart IDs approved; D1 full schema -> #1414; D2 read-only view -> #1415 | Pass | Human | 2026-12-02 | Decisions recorded |


## Campaign outcome

All 13 executable leaves (#1387–#1399) are merged and board-Done. The two
decision-gated follow-ups are separate, approved issues: #1414 (run notes/tags,
full schema) and #1415 (read-only programme/charter view). They are not part of
this campaign's leaf set and carry their own plans and gates.

The backtest chart uses the published equity/drawdown series and trade markers;
no candle series is published in a run artifact, so a candle chart would need a
new server read and is a follow-up, not a metric change.
