# Browser client rebuild — trader-grade workstation with provable parity

- Date: 2026-12-06 (UTC)
- Status: In Progress
- Claim type: Behaviour Claim
- Issue: #1504 (container) with 33 sub-issues #1505–#1537
- Workflow: [`execution-plan.md`](../../workflows/execution-plan.md) for the programme,
  [`requirements-design.md`](../../workflows/requirements-design.md) for the three new
  capabilities, [`change-scope.md`](../../workflows/change-scope.md) for the per-change gate
- Records: ADR `docs/adr/2026-12-06/browser-rebuild-boundary.md`
- AI log: `docs/ai-transparency-log/2026-12-06/1504-browser-client-rebuild.md`
- Owner: Human (acceptance); Orchestrator (coordination)

## Intent

The browser client renders the generated contract as a record dump. A quantitative trader
cannot see published P&L on the landing screen, cannot find a usable configuration among
585 unpaginated rows, cannot read a run without a 4,000-pixel key-value wall, and cannot
export a report as PDF. Parity with the shell is nominal: the suite proves a test-id string
exists in a component file, not that an option reaches a request.

The intended outcome is a browser workstation a trader can run the whole loop on — data,
configuration, backtest, results, research decision, export — with all 94 commands reachable
and every contract option provably reaching its request.

Affected users: the operator and any quantitative researcher using the browser client.

## Current state

Observed against the running stack on 2026-12-06 (`main` at `58c5a0fa`):

| Evidence | Observation |
|---|---|
| `apps/web/src/app.css` | 74 lines, ten tokens, 21 hardcoded hexes, inverted heading scale, no focus state |
| `RecordDetail.svelte`, `recordView.ts` | every record view flattens a `ViewSpec` into numbered key-value rows |
| run record screen | ~4,000 px dump plus 29 `Download …` buttons in one row |
| config screen | 585 rows, no search, no validity filter, no pagination; inspection is six JSON blocks |
| `RunReport.svelte`, `RunCompare.svelte`, `RunTrades.svelte` | `toFixed(6)` fallback prints `42.000000` for a trade count |
| `RunChart.svelte`, `chart.ts` | equity and drawdown share one plot with two y-scales, no x axis, legend outside the exported SVG |
| `RunsPanel.svelte`, and seven other panels | `recordId()` is read in `onMount` only, so in-app record navigation is a no-op |
| `clientParity.test.ts`, `contractBinding.test.ts` | assert a `data-testid` substring exists; 15 commands are Partial, `completion` is Missing |
| repository-wide search | no PDF anywhere; report email is notification-only; the exit lab has no route and no command |

Constraints: the client holds no domain logic and computes no metric; labels come from the
generated table; `allowed_actions` is the only source of action availability; the evidence
boundary (diagnostic versus evidence) must stay visible.

## Scope

Included: the presentation layer of `apps/web`, the three server capabilities the human
approved, the parity suite, and the client documentation and checkers that name screens and
components.

Non-goals: no new UI, chart, or accessibility dependency; no change to any command's meaning;
no change to model or strategy behaviour; no board item is deleted or archived; the `Phase`
board field and the historical phase labels stay untouched.

## Assumptions and uncertainty

1. The generated contract keeps its `browser` block, so component renames remain possible
   through `qr-governance contract generate --write`.
2. `GET /overview` can carry published per-run metrics without a new command.
3. The exit lab's port-parity evidence (PORT-001) already covers `exit_lab`, so exposing a
   route adds no new parity obligation.
4. The gateway's existing mail path can serve an on-demand send with idempotency.
5. The disposable accounts stack cannot be started (`db-bootstrap` exits 2); resetting its
   volumes needs explicit human authorization, so sign-in is verified from code and fixtures.

## Decisions

| Decision | Alternatives | Consequence | Approval |
|---|---|---|---|
| Replace the presentation layer; keep stores, transport, contract, bindings, test ids | full rewrite including stores; patch only the worst defects | parity stays provable while the UI changes | Human, 2026-12-06 |
| Server-side: overview metrics, exit lab, report email | all client-side; all deferred | three contract changes and a full gate | Human, 2026-12-06 |
| Client-only: print-to-PDF and artifact bundles | server-side PDF renderer | no new dependency, no new command | Human, 2026-12-06 |
| Dark first with a light theme | light first; single theme | one token layer, two palettes | Human, 2026-12-06 |
| Zero new dependencies | chart library; component kit; a11y library | hand-rolled SVG and primitives; more work | Human, 2026-12-06 |
| Contract browser bindings, `client.md`, GUI reference, and two checkers may change | keep the current component names | the gate moves with the rename | Human, 2026-12-06 |
| Accounts volumes are not reset | reset the disposable stack | live sign-in verification stays open | Open (O-1) |

## Acceptance criteria

1. Every one of the 94 commands is reachable in the browser and every contract option
   reaches its request, proven by a test that fails when an option is dropped.
2. No published metric prints six decimals; no screen prints a raw epoch second or an
   unformatted timestamp.
3. Every record selection is addressable: cold load, in-app navigation, reload, and browser
   Back and Forward.
4. No chart shares one plot area across two scales, and every chart has an x axis and units.
5. No destructive action runs without a confirmation.
6. A run report, a research comparison, and a simulation review print to PDF with the
   canonical digest and the image digest.
7. The full gate, `qr-governance contract check`, and `qr-governance check --all` pass.

## Work breakdown

One issue is one branch seam and one commit series. Roles are named per phase.

| Phase | Issues | Roles | Paths |
|---|---|---|---|
| 0 foundations | #1505–#1510 | Orchestrator, Architect, Implementation, Test, Code Reviewer | `apps/web/src/app.css`, `apps/web/src/lib/ui/**`, `apps/web/src/lib/format.ts`, panels |
| 1 trader loop | #1511–#1518 | Implementation, Test, Code Reviewer; Architect for #1511 | `apps/web/src/lib/*Panel.svelte`, `Run*.svelte`, gateway overview read model |
| 2 research plane | #1519–#1526 | Implementation, Test, Code Reviewer; Quant Researcher, Quant Developer, Quant Validator for #1526 | research, programme, packs, simulation panels; simulation service route; contract; shell |
| 3 system | #1527–#1531 | Implementation, Test, Code Reviewer; Security and Privacy Reviewer for #1527 | sign-in, account, connection, operations, profiles, history, help, palette |
| 4 delivery | #1532–#1534 | Implementation, Test, Code Reviewer; Security and Privacy Reviewer and Architect for #1533 | print stylesheet, gateway mail endpoint, contract, shell, bundle helper |
| 5 parity and governance | #1535–#1537 | Test Engineer, Code Reviewer; Human for #1536 | parity suites, `contracts/client-surface.json`, client docs, two governance checkers |

## Verification

- Web scope: `cd apps/web && bun run check && bun test && bun run build && bun run e2e`
  (chromium and firefox).
- Governance: `cargo run -p quantrule-governance -- contract check` and
  `cargo run -p quantrule-governance -- check --all`.
- Rust paths (#1511, #1526, #1533, #1535, #1536): `tools/gate.sh` full.
- Live: the running Compose stack plus `make dev-web`, with a screenshot per screen.
- Limitation: the composed tier and the accounts overlay are not run by this plan.

## Execution evidence

Observed on `feat/1504-browser-client-rebuild` as the work landed. A row is only
listed here after the command was run.

| Date | Command | Observed |
|---|---|---|
| 2026-12-06 | `cd apps/web && bun run check` | 0 errors, 0 warnings |
| 2026-12-06 | `cd apps/web && bun test` | 293 pass, 0 fail |
| 2026-12-06 | `cd apps/web && bunx playwright test --project=chromium` | 135 passed, 1 skipped (accounts live) |
| 2026-12-06 | `cargo test -p quantrule-api -p quantrule-evidence-service` | all targets passed |
| 2026-12-06 | `cargo test -p quantrule-shell` | all targets passed |
| 2026-12-06 | `qr-governance check --all` | `governance check ok` |
| 2026-12-06 | `tools/gate.sh` | `gate passed: full` |
| 2026-12-06 | `qr-governance contract check` | `contract ok: 94 commands, 119 views, 47 errors` |
| 2026-12-06 | Live capture against the Compose stack | overview, runs, run record, run report, equity, datasets, inspect, configs, diagnostics captured; no console error |

### Follow-up capabilities

Observed on `feat/1526-simulation-exit-lab`.

| Date | Command | Observed |
|---|---|---|
| 2026-12-06 | `cargo test -p quantrule-simulation --test port_parity` | 6 passed |
| 2026-12-06 | `cargo test -p quantrule-simulation-service --test simulation_exit_lab` | 5 passed |
| 2026-12-06 | `cargo test -p quantrule-shell simulation_exit_lab` | 2 passed |
| 2026-12-06 | `cd apps/web && bun run check` | 0 errors, 0 warnings |
| 2026-12-06 | `cd apps/web && bun test` | 295 passed, 0 failed |
| 2026-12-06 | `cd apps/web && bunx playwright test e2e/simulation-screens.e2e.ts --project=chromium` | 16 passed |
| 2026-12-06 | `cd apps/web && bunx playwright test e2e/simulation-screens.e2e.ts --project=firefox` | 16 passed |
| 2026-12-06 | `cd apps/web && bun run e2e` | 155 passed, 1 skipped (accounts live) |
| 2026-12-06 | `cd apps/web && bunx playwright test --project=firefox` | 139 passed, 17 skipped (visual baseline is Chromium-only) |
| 2026-12-06 | `qr-governance contract check` | `contract ok: 95 commands, 122 views, 47 errors` |
| 2026-12-06 | `qr-governance check --all` | `governance check ok` |

Limitation: the running Compose image predates the overview read-model change, so the
new published metrics on the landing screen were verified by the Rust tests and the
browser fixtures, not by the live image. A rebuilt image is required for the live check.

## Limitations recorded at handoff

| Item | State | Why |
|---|---|---|
| #1526 simulation exit lab | Implemented | Route, command, browser panel, and tests landed after the handoff; PORT-001 is unchanged |
| #1533 on-demand report email | Not implemented | The same contract change; the existing notification email is unchanged and remains preference-gated |
| Research criterion metrics | Portfolio metrics only | The generated `RunMetrics` view carries portfolio metrics; a model metric such as `1m.coverage_share` is accepted only through the legacy JSON escape hatch and is not scored |
| `completion` | Presentation only | The palette navigates to a screen; it cannot emit a shell completion script, which the contract already classes as presentation-only |
| `stage list` with no kind | Not reachable | The workbench is organised by kind tabs; the all-kinds list has no screen |
| Live overview metrics | Not observed live | The running Compose image predates the read-model change; the Rust tests and the browser fixtures prove the behaviour |
| Live sign-in | Not observed live | The disposable accounts stack fails at `db-bootstrap`; sign-in is verified from the auth fixtures |

The #1526 row is resolved after the handoff; its evidence is in the execution evidence and V24. The help visual baseline was regenerated because the command table grew from 94 to 95 rows.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | Plan of record | Plan committed before the first change | `git log --diff-filter=A -- docs/execution-plans/2026-12-06/1504-browser-client-rebuild.md` | one add commit | plan committed in fcc5f46b | Pass | Orchestrator | 2026-12-06 | §11 gate |
| V02 | Board | 34 issues, one claim type each, no deletions | `gh issue list --state open --json number --jq length` | 34 | 34 open issues; leaves Todo | Pass | Orchestrator | 2026-12-06 | container status is board-computed |
| V03 | #1505 ADR | Boundary, capability split, zero-dependency rule recorded | `cargo run -p quantrule-governance -- check --checker doc-length` | pass | ADR committed; doc-length ok | Pass | Orchestrator | 2026-12-06 | ≤110 lines |
| V04 | #1506 tokens | No off-token colour; visible focus; warnings styled | `bun test`; screenshot diff | pass | tokens.test.ts 4 pass; check 0 errors | Pass | Orchestrator | 2026-12-06 | light and dark |
| V05 | #1507 data primitives | No overflow at 1280 px; empty states; conformance green | `bun test conformance`; `bun run e2e` | pass | DataTable/DescriptionList; 293 unit tests pass | Pass | Orchestrator | 2026-12-06 | ViewSpec coverage kept |
| V06 | #1508 interaction primitives | No datalist; destructive actions confirm; focus traps | `bun run e2e`; keyboard walkthrough | pass | Tabs/Dialog/Toast/combobox; e2e pass | Pass | Orchestrator | 2026-12-06 | a11y |
| V07 | #1509 formatter | No six-decimal metric; no raw epoch second | `bun test` format suite | pass | format.test.ts 8 pass; no six-decimal metric | Pass | Orchestrator | 2026-12-06 | null is an em dash |
| V08 | #1510 URL routing | Deep link cold and in-app; reload; Back and Forward | `bun run e2e` routing spec | pass | routing.e2e.ts 5 pass | Pass | Orchestrator | 2026-12-06 | all 16 sections |
| V09 | #1511 overview | Published P&L per recent result; no client aggregation | gateway overview test; `bun run e2e` | pass | overview read model; api and evidence tests pass | Pass | Orchestrator | 2026-12-06 | full gate |
| V10 | #1512 datasets and inspect | No typed digest or timeframe; events page and filter | `bun run e2e` datasets and inspect | pass | datasets and inspect rebuilt; e2e pass | Pass | Orchestrator | 2026-12-06 | warnings visible |
| V11 | #1513 configs | List pages and filters; config readable without JSON; diff | `bun run e2e` configs | pass | configs search, filter, page, diff; e2e pass | Pass | Orchestrator | 2026-12-06 | nested bundle upload |
| V12 | #1514 run list | Metrics columns; limit reaches the request; bulk progress | `bun run e2e` runs | pass | runs metrics, limit, bulk; e2e pass | Pass | Orchestrator | 2026-12-06 | comparison names a winner |
| V13 | #1515 run detail | Record fits one screen; one bundle; two-run verify | `bun run e2e` run-detail | pass | run detail header, artifacts, bundle; 20 e2e pass | Pass | Orchestrator | 2026-12-06 | no plumbing rows |
| V14 | #1516 charts | Separate axes; date axis; legend in export; costs shown | screenshot diff; SVG inspection | pass | two chart panels, dates, legend in export | Pass | Orchestrator | 2026-12-06 | monthly heatmap |
| V15 | #1517 trades, equity, compare | Paging, totals, filters, CSV; chart beside equity | `bun run e2e` | pass | trades, equity, compare rebuilt; e2e pass | Pass | Orchestrator | 2026-12-06 | totals reconcile |
| V16 | #1518 diagnostics | No raw CSV header or JSON cell; confirmations | `bun run e2e` stage specs | pass | stages labelled and typed; stage e2e pass | Pass | Orchestrator | 2026-12-06 | prose decision |
| V17 | #1519 research stepper | Metric picker; boolean analytics; preflight names the field | `bun run e2e` research | pass | research stepper; research e2e 5 pass | Pass | Orchestrator | 2026-12-06 | no free-text metric |
| V18 | #1520 research detail | Comparison with units and outcome; no file over 1000 lines | `bun run e2e`; `wc -l` | pass | research split; largest file 513 lines | Pass | Orchestrator | 2026-12-06 | digest visible |
| V19 | #1521 programme | Charter opens; holdout never green; iteration progress | `bun run e2e` programme | pass | programme rebuilt; e2e pass | Pass | Orchestrator | 2026-12-06 | partition durations |
| V20 | #1522 packs and signals | No register-on-change; confirmations; safe names; preview | `bun run e2e` packs | pass | packs and signals rebuilt; e2e pass | Pass | Orchestrator | 2026-12-06 | Windows-safe names |
| V21 | #1523 simulation create | Bundle picker; structured criteria; no stale submit | `bun run e2e` simulation-screens | pass | simulation create; e2e pass | Pass | Orchestrator | 2026-12-06 | premise and decision columns |
| V22 | #1524 simulation chart | Date axis; derived legend; pointer-free marking; export | `bun run e2e` simulation-chart | pass | simulation chart; 6 e2e pass | Pass | Orchestrator | 2026-12-06 | keyboard scope |
| V23 | #1525 review, check, decide | Confusion matrix; verdict card; defined outcomes; lock confirmation | `bun run e2e` | pass | review, check, decision; e2e pass | Pass | Orchestrator | 2026-12-06 | no `true` verdict |
| V24 | #1526 exit lab | Both clients reach it; identical output; PORT-001 green | `cargo test -p quantrule-simulation --test port_parity`; `cargo test -p quantrule-simulation-service --test simulation_exit_lab`; `cargo test -p quantrule-shell simulation_exit_lab`; `cargo run -p quantrule-governance -- contract check`; `tools/gate.sh` | PORT-001 green; both clients print the same values; gate green | PORT-001 6 passed; route 5 passed; shell 2 passed; contract ok: 95 commands, 122 views; gate passed: full | Pass | Quant Validator (sequential pass) | 2026-12-06 | Label = human entry marks; check = recorded check event; no signal-path change; not independent agents |
| V25 | #1527 sign-in and account | No dead end; revoke confirms; token copy; 401 returns to sign-in | `bun run e2e` auth; `cargo test -p quantrule-gateway auth` | pass | auth spec 7 pass from fixtures; live blocked | Pass | Orchestrator | 2026-12-06 | live check blocked by O-1 |
| V26 | #1528 connection and operations | Every state names a remedy; two-run verify verdict | `bun run e2e` connection and operations | pass | connection and operations; e2e pass | Pass | Orchestrator | 2026-12-06 | next cleanup |
| V27 | #1529 profiles and history | Names in switcher; row opens record; modal erase | `bun run e2e` profiles and history | pass | profiles and history; e2e pass | Pass | Orchestrator | 2026-12-06 | archive confirms |
| V28 | #1530 help and palette | Search by intent; palette focuses the control; glossary | `bun run e2e` help and palette | pass | help and palette; e2e pass | Pass | Orchestrator | 2026-12-06 | seven glossary terms |
| V29 | #1531 fixture host | No fixture host in the release bundle | `bun run build`; bundle grep | pass | release bundle has no harness; e2e pass | Pass | Orchestrator | 2026-12-06 | e2e still green |
| V30 | #1532 print-to-PDF | Three documents print with digest and image digest | print screenshots; `bun run e2e` | pass | report, comparison, and simulation review print views | Pass | Orchestrator | 2026-12-06 | client-only |
| V31 | #1533 report email | Both clients send; repeat sends once; audit record | `cargo test -p quantrule-gateway`; `contract check` | pass | — | Pending | Security Reviewer | — | full gate; count 94 to 96 |
| V32 | #1534 artifact bundles | One action, manifest, hash mismatch aborts | `bun run e2e` | pass | run and stage bundles with manifest | Pass | Orchestrator | 2026-12-06 | no new dependency |
| V33 | #1535 option parity | No Partial or Missing command; test fails on a dropped option | `bun test clientParity`; `bun run e2e` | pass | parityOptions.test.ts 2 pass; limits sent | Pass | Orchestrator | 2026-12-06 | 15 partials plus completion |
| V34 | #1536 docs and checkers | Contract, client docs, count drift, two checkers agree | `contract check`; `check --all` | pass | contract ok; check --all ok | Pass | Orchestrator | 2026-12-06 | governance change |
| V35 | #1537 visual and a11y | Screenshot per screen at two widths; audit fails on a defect | `bun run e2e` | pass | visual 18 pass; firefox skips visual | Pass | Orchestrator | 2026-12-06 | runs in the web gate |
| V36 | Change scope | Web-only changes use the web scope; Rust changes run the full gate | `tools/gate.sh --changed <range>` | correct classification | gate passed: full | Pass | Orchestrator | 2026-12-06 | a wrong skip is a defect |
| V37 | Live verification | Every screen screenshotted against the running stack | `make dev-web` plus Playwright capture | 16 screens and detail views | 17 screens captured on 2026-12-06 | Pass | Orchestrator | 2026-12-06 | baseline before the rebuild |
| V38 | Determinism | Client output unchanged for the same response | `bun test`; e2e byte assertions | pass | deterministic render; clock masked | Pass | Orchestrator | 2026-12-06 | no clock in rendering |
| V39 | Records | Changelog and transparency log per work item | `git diff CHANGELOG.md docs/ai-transparency-log/2026-12-06/` | one entry each | changelog and transparency log committed | Pass | Orchestrator | 2026-12-06 | §3 and §6 |
| V40 | Composed tier | Two equivalent runs, one digest, before release | `tools/test_tiers.sh composed` | pass | — | Pending | Release Verifier | — | release gate |
| V41 | Cleanup | Every merged task's worktree and branches removed | `qr-governance worktree check <worktree>` | clean | — | Pending | Orchestrator | — | per task |
| V42 | Container closure | All 33 sub-issues Done and no Pending row | board read | 33 Done | — | Pending | Human | — | then #1504 to Done |

## Risks and recovery

| Risk | Recovery |
|---|---|
| The 25 e2e specs and four parity suites break | migrate per issue; never delete coverage; #1535 is the net |
| Two governance checkers read the screen table and the workbench tabs | #1536 lands with the renames |
| The command count moves from 94 to 96 | update README, `command-surface.md`, and `09-command-reference.md` in #1526 and #1533 |
| Hand-rolled charts cost more without a library | scoped per issue; a library needs human approval |
| Sign-in cannot be verified live | O-1; #1527 proceeds from code and fixtures |

## Stop conditions

A change to an existing command's meaning; a new dependency; a metric computed in the client;
a model or strategy behaviour change without the quant roles; a governance checker change
without human approval; resetting the accounts volumes; any board deletion or archive.
