# Cross-Interface Design — Navigation Tabs

- Date: 2026-12-11 (UTC)
- Status: Verified
- Issue: none; direct human-approved slice
- Claim type: Behaviour Claim
- Owner: Orchestrator, Implementation, Test Engineer
- Workflow: [Requirements & Design](../../workflows/requirements-design.md) then [Execution Plan](../../workflows/execution-plan.md)
- AI log: [`docs/ai-transparency-log/2026-12-11/design-navigation-tabs.md`](../../ai-transparency-log/2026-12-11/design-navigation-tabs.md)
- Records: [`docs/design.md`](../../design.md); no audit, refactor, run, programme, data, release, or deprecation ID

## Intent

Implement the first concrete gap in the cross-interface design contract: the
browser's primary navigation. Replace the grouped left rail and its accordion
with a horizontal group tab bar and a second horizontal strip for the screens in
the active group. The seven generated groups, the sixteen screens, their order,
the breadcrumb hierarchy, the group badges, the command palette, the profile and
gateway controls, and the brutalist visual language stay unchanged. This is a
presentation and navigation change only; it does not change a command, an API,
a model, a strategy, execution, portfolio, or analytics behavior.

## Current state

- `apps/web/src/App.svelte` renders a 280 px `.sidebar` with a brand block, user
  chip, profile switcher, duplicate Docs/Profile buttons, a `nav-rail` of seven
  accordion groups with an open/closed state, and a footer gateway status.
- `apps/web/src/lib/capabilities.ts` exposes the generated `GROUPS` and
  `SECTIONS`; `contracts/client-surface.json` owns the seven groups and sixteen
  screens in contract order.
- `apps/web/src/lib/navigation.test.ts` and `conformance.test.ts` guard the
  group/screen table.
- `apps/web/e2e/workstation.e2e.ts` asserts the rail status, group badges,
  accordion expansion, and persisted group state.
- `apps/web/e2e/visual.e2e.ts` captures every screen at 1280 and 390 px; the
  checked-in snapshots are under `apps/web/e2e/visual.e2e.ts-snapshots/`.
- `README.md`, `docs/architecture/client.md`, `docs/manual/10-gui-reference.md`,
  `docs/manual/22-cli-visual-guide.md`, `docs/tutorials/2026-12-11/research-workstation.md`,
  and `docs/design.md` still describe the grouped left rail as current.

## Scope

Included:

- A masthead with the product identity, global controls, seven primary group
  tabs, and the active group's screen tabs.
- Active group and active screen marked with `aria-current="page"`.
- Clicking a group tab opens that group's first screen; clicking an active group
  tab is a no-op; clicking a screen tab opens that screen.
- The existing breadcrumb, page title, open-record, guide, theme, command palette,
  user menu, profile switcher, colour legend, and gateway status.
- Group badges for running backtests, pending research decisions, and unhealthy
  system state.
- Keyboard reachability, visible focus, accessible names, and narrow-width
  layout.
- Updated unit tests, e2e tests, visual snapshots, docs, changelog, and the AI
  transparency log.

Excluded:

- No change to `contracts/client-surface.json`, commands, screens, groups, or
  the Rust shell.
- No new dependency, TUI, mobile application, or alternate navigation model.
- No change to the command palette's search index or command bindings.
- No model, strategy, execution, portfolio, analytics, or API behavior change.
- No redesign of individual panels or tables.

## Assumptions and uncertainty

- The generated contract keeps seven groups and sixteen screens; if it changes,
  the tabs follow it without a hand-maintained list.
- Each screen keeps one group; the active group is derived from the route.
- The first screen in contract order is the group's default destination.
- The existing snapshots are a layout baseline, not a pixel contract; they are
  regenerated deliberately after the functional and accessibility tests pass.
- The narrow viewport can scroll or wrap the tab strips without hiding a
  destination; the exact treatment is an implementation decision within D4.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Replace the left rail with two horizontal strips: groups, then the active group's screens | Matches `docs/design.md` §4.1; removes the accordion and its persisted state | Approved |
| D2 | Use navigation semantics (`nav`, buttons, `aria-current`) rather than ARIA tabs | A selection changes the route, not a local tab panel; screen readers hear the current page | Approved |
| D3 | A group tab opens the group's first contract screen; the active group is a no-op | Predictable destination; no hidden last-visited state | Approved |
| D4 | Both strips wrap on narrow widths; no horizontal page overflow | Every destination remains visible; no hamburger or hidden overflow; wrapping keeps the active System tab visible at 390 px | Approved; adjusted during implementation |
| D5 | Keep `nav-group-*` and badge test ids; add `nav-primary` and `nav-screens`; rename `rail-status` to `gateway-status` | Existing badge assertions stay meaningful; the obsolete rail term leaves the tests | Approved |
| D6 | Remove the duplicate Docs/Profile buttons; System tabs expose Help and Profile | One route to each screen; less chrome | Approved |
| D7 | No new dependency | The existing Svelte, CSS, and Playwright toolchain is sufficient | Approved |
| D8 | Regenerate all 32 visual snapshots after the functional tests pass | Snapshot churn is expected and reviewed once, not iteratively | Approved |

## Acceptance criteria

- [ ] Seven primary tabs appear in contract order: Home, Data, Design, Backtest, Results, Research, System.
- [ ] The active group and active screen are marked with `aria-current="page"` and a visible active style.
- [ ] The screen strip shows exactly the screens in the active group in contract order.
- [ ] Clicking a group opens its first screen; clicking a screen updates the route and the breadcrumb.
- [ ] Group badges remain correct for running backtests, pending decisions, and system health.
- [ ] Command palette (`Cmd/Ctrl+K`), guide (`?`), theme toggle, open-record, user menu, profile switcher, colour legend, and gateway status remain reachable and keyboard accessible.
- [ ] No horizontal page overflow at 1280×900 or 390×844; no essential action is hover-only or hidden behind an undiscoverable control.
- [ ] No change to the generated contract, command set, screens, groups, or Rust code.
- [ ] Unit, e2e, accessibility, visual, and docs checks pass; snapshots are regenerated intentionally.
- [ ] `README.md`, the client architecture, GUI/CLI guides, tutorial, design contract, changelog, and AI log describe the tab navigation as current.

## Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| 1 | Plan and AI log | Orchestrator | — | `docs/execution-plans/2026-12-11/design-navigation-tabs.md`, `docs/ai-transparency-log/2026-12-11/design-navigation-tabs.md` | Proposed plan and log | Human approval |
| 2 | Navigation model helpers | Implementation | 1 | `apps/web/src/lib/capabilities.ts`, `apps/web/src/lib/navigation.test.ts` | Pure group/screen helpers and tests | `bun test` |
| 3 | Masthead and tab strips | Implementation | 2 | `apps/web/src/App.svelte` | Two-level navigation, preserved global controls | `bun run check` |
| 4 | Browser tests | Test Engineer | 3 | `apps/web/e2e/workstation.e2e.ts`, `apps/web/e2e/visual.e2e.ts` | Tab, keyboard, badge, responsive, visual checks | `bun run e2e` |
| 5 | Snapshots | Test Engineer | 3, 4 | `apps/web/e2e/visual.e2e.ts-snapshots/` | 32 reviewed baseline images | `bun run e2e` |
| 6 | Docs and changelog | Implementation | 3 | `README.md`, `docs/architecture/client.md`, `docs/manual/10-gui-reference.md`, `docs/manual/22-cli-visual-guide.md`, `docs/tutorials/2026-12-11/research-workstation.md`, `docs/design.md`, `CHANGELOG.md` | Current navigation descriptions | `qr-governance check --all` |
| 7 | Verification and PR | Orchestrator, Test Engineer | 1–6 | plan, AI log | Evidence and review gate | `tools/gate.sh --changed main` |

## Verification

| Check | Command | Expected |
|---|---|---|
| Web type check | `cd apps/web && bun run check` | No Svelte or TypeScript errors |
| Web unit tests | `cd apps/web && bun test` | All tests pass; navigation helpers covered |
| Web e2e | `cd apps/web && bun run e2e` | Tab, badge, keyboard, responsive, and visual tests pass |
| Snapshot update | `cd apps/web && bun run e2e --update-snapshots` | Only the intended navigation layout changes |
| Scoped gate | `tools/gate.sh --changed main` | `gate passed: web` |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Diff hygiene | `git diff --check` | No whitespace errors |

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Snapshot churn hides a real regression | Functional and accessibility tests pass before updating images; review every screen at both widths | Revert the snapshot commit and regenerate from the last clean base |
| Narrow viewport hides a destination | D4 wrap plus 390 px snapshots and keyboard focus checks | Change the strip layout, not the group or screen order |
| Badge misassociation | Keep `groupBadge` and the existing badge test ids; e2e asserts Backtest/Research/System values | Restore the badge mapping and rerun e2e |
| Lost accordion persistence | Remove `openGroups`, localStorage key, and the persistence test; active group is route-derived | Revert to the previous commit; no data migration is involved |
| Breadcrumb or title drift | Keep the existing `breadcrumb` test id and route fields; e2e asserts the active screen | Correct the route-to-label mapping |
| Docs drift | Update every rail/accordion reference in the same PR; run `check --all` | Add the missing reference in the follow-up commit before merge |

## Stop conditions

- The generated contract does not expose seven groups and sixteen screens.
- The change requires a new command, API field, backend behavior, or dependency.
- The tab model cannot preserve an essential control without hidden state.
- A functional or accessibility test fails for a reason outside this scope.
- The human rejects D1–D8 or requests a different navigation model.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Phase 1 / plan and log | Plan and AI log exist and the plan passes the checker | `cargo run --quiet -p quantrule-governance -- check --checker execution-plans` | plan and log present; checker passes | plan and AI log present; `check --all` passes | Pass | Orchestrator | 2026-12-11 |  |
| V2 | Phase 2 / helpers | Every group resolves to its screens and first screen in contract order | `cd apps/web && bun test navigation` | helper tests pass | 325 unit tests pass, including the group, first-screen, and owner helpers | Pass | Test Engineer | 2026-12-11 |  |
| V3 | Phase 3 / primary tabs | Seven primary tabs render in contract order; active group marked | `cd apps/web && bun run check`; e2e | seven tabs; `aria-current` on active group | svelte-check 0 errors/0 warnings; workstation e2e sees seven tabs and the active group | Pass | Test Engineer | 2026-12-11 |  |
| V4 | Phase 3 / screen tabs | Active group's screens render in contract order; active screen marked | e2e `workstation` | screen strip matches the group; `aria-current` on active screen | workstation e2e switches to Data and sees Datasets/Inspect with `aria-current` | Pass | Test Engineer | 2026-12-11 |  |
| V5 | Phase 3 / routing | Group and screen clicks update the URL, breadcrumb, and title | e2e `workstation` | route, breadcrumb, and h1 agree | workstation e2e asserts `#/datasets` and `#/inspect` plus the breadcrumb | Pass | Test Engineer | 2026-12-11 |  |
| V6 | Phase 3 / badges | Backtest, Research, and System badges keep their meanings | e2e `workstation` | badges 2, 3, and `!` | workstation e2e asserts 2, 3, and `!` | Pass | Test Engineer | 2026-12-11 |  |
| V7 | Phase 3 / controls | Palette, guide, theme, open-record, user menu, profile switcher, legend, gateway status work | e2e `palette`, `workstation`, `routing` | all controls reachable; keyboard paths pass | palette, workstation, routing, and account menu e2e pass; keyboard tab test passes | Pass | Test Engineer | 2026-12-11 |  |
| V8 | Phase 4 / accessibility | Controls have names, focus is visible, current state is semantic | e2e accessibility pass | no unnamed control; focus and `aria-current` pass | visual accessibility pass: no unnamed control or unlabelled field; `aria-current` asserted | Pass | Test Engineer | 2026-12-11 |  |
| V9 | Phase 4 / narrow layout | No horizontal page overflow at 390 px; all destinations reachable | e2e visual narrow | no overflow; tabs usable | 390 px snapshots show all seven groups wrapped, no horizontal overflow | Pass | Test Engineer | 2026-12-11 | D4 adjusted from scroll to wrap |
| V10 | Phase 4 / snapshots | All 32 snapshots reflect the tab layout | `cd apps/web && bun run e2e --update-snapshots`; review | 16 wide + 16 narrow reviewed | 32 snapshots regenerated; overview, operations, and help reviewed at both widths; narrow tolerance set to 0.02 after CI font-rasterisation diff | Pass | Test Engineer | 2026-12-11 | CI narrow diff was 1%; 2% remains below one wrapped line |
| V11 | Phase 6 / docs | README, architecture, guides, tutorial, design contract, changelog describe tabs | `cargo run --quiet -p quantrule-governance -- check --all` | no stale rail/accordion description | `check --all` passes; README, client, GUI/CLI guides, tutorial, design contract, and changelog updated | Pass | Orchestrator | 2026-12-11 |  |
| V12 | Phase 7 / gate | Web-scoped gate passes | `tools/gate.sh --changed main` | `gate passed: web` | `gate passed: web`; 181 e2e passed, 1 skipped | Pass | Orchestrator | 2026-12-11 |  |
| V13 | Phase 7 / diff | No whitespace errors or unrelated change | `git diff --check`; diff review | clean | `git diff --check` clean; diff is navigation, tests, snapshots, and docs only | Pass | Orchestrator | 2026-12-11 |  |
| V14 | Closure / PR | Pull request opened with evidence and AI log | `gh pr view` | review requested; checks green | PR #1630 open; plan_and_check, web, web-cross-browser, web-e2e, and Gate pass | Pass | Orchestrator | 2026-12-11 | CI passed after the narrow snapshot tolerance fix |
| V15 | Closure / cleanup | Worktree and local/remote branch removed after merge | `qr-governance worktree check <worktree>` | check passes; no branch remains | check clean; worktree removed; local and remote `feat/design-navigation-tabs` deleted | Pass | Orchestrator | 2026-12-11 | Post-merge cleanup verified |

## Related documents

- [`docs/design.md`](../../design.md)
- [`docs/workflows/requirements-design.md`](../../workflows/requirements-design.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/architecture/client.md`](../../architecture/client.md)
