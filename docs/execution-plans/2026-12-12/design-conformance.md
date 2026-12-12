# Cross-Interface Design Conformance

- Date: 2026-12-12 (UTC)
- Status: In Review
- Issue: none; direct human-approved programme
- Claim type: Behaviour Claim
- Owner: Orchestrator, Implementation, Test Engineer
- Workflow: [Requirements & Design](../../workflows/requirements-design.md) then [Execution Plan](../../workflows/execution-plan.md)
- AI log: [`docs/ai-transparency-log/2026-12-12/design-conformance.md`](../../ai-transparency-log/2026-12-12/design-conformance.md)
- Records: [`docs/design.md`](../../design.md); no audit, refactor, run, programme, data, release, or deprecation ID

## Intent

Close the remaining structural gaps between the cross-interface design contract and the implementation: one authoritative contract with recorded deviations, explicit command effects, generated GUI command previews, a shared semantic token vocabulary, a CLI overview navigation strip, and a structural parity checker. The programme proves the conformance mechanism on representative features without claiming a manual audit of all 101 commands.

## Current state

- `docs/design.md` is a 324-line adapted contract; it records the design but not the approved deviations from the original brief.
- `contracts/client-surface.json` has 101 commands with usage, output, notes, operations, errors, browser binding, related commands, example, and docs, but no explicit `effect`.
- The shell has a breadcrumb header and `help groups`; it has no compact navigation strip.
- The browser has command discovery and command examples in Help, but forms do not show the equivalent CLI command.
- GUI tokens live in `apps/web/src/app.css`; CLI semantic ANSI roles live in `crates/quantrule-shell/src/output/layout.rs`; there is no shared role vocabulary.
- `apps/web/src/lib/conformance.test.ts`, `navigation.test.ts`, and the e2e suites cover command bindings, screens, navigation, accessibility, and visual layout.

## Scope

Included:

- Approved deviations in `docs/design.md`.
- `effect` metadata for every command and generated help exposure.
- Generated command previews on mutating forms and confirmations.
- Canonical command accessible descriptions on GUI actions.
- Shared semantic token vocabulary and a checker.
- CLI navigation strip on `overview` only.
- Structural parity checker and representative feature sweep.
- Tests, docs, changelog, AI log, and verification evidence.

Excluded:

- No full-screen TUI, TTY auto-color, or second JSON envelope.
- No renaming GUI labels to raw command ids.
- No manual certification of all 101 commands.
- No model, strategy, execution, portfolio, analytics, API, or data behavior change.
- No new dependency.

## Assumptions and uncertainty

- The generated contract remains the single command source.
- Effect classification is the command's primary effect; the ops list remains the HTTP source of truth.
- Command previews use identifiers and placeholders, never a real client filesystem path for a server object.
- The shared token file owns semantic roles, not exact RGB-to-ANSI equality.
- A governance checker change forces the full gate; the plan budgets for it.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Keep the adapted `docs/design.md` as the single authority and record deviations | One contract; no second design document | Approved |
| D2 | Add one `effect` per command and validate it against the operations | Agent-readable mutation semantics | Approved |
| D3 | Keep human GUI labels; add generated previews and accessible command descriptions | Consistent interaction without robotic labels | Approved |
| D4 | Add a shared semantic token vocabulary, not generated CSS/ANSI values | Cross-renderer role consistency without a rewrite | Approved |
| D5 | Render the CLI navigation strip only on `overview` | Orientation without changing every command | Approved |
| D6 | Add a structural parity checker; keep visual and research judgment manual | Automated drift detection without false confidence | Approved |
| D7 | Prove the mechanism on representative features | Honest scope; no 101-command certification claim | Approved |
| D8 | No new dependency | Existing Rust, Svelte, and Playwright tooling is sufficient | Approved |

## Acceptance criteria

- [x] One authoritative design document records every approved deviation.
- [x] All 101 commands have one effect and one preview classification, and read/mutate consistency passes.
- [x] Shell help and help JSON expose the effect.
- [x] Every mutating GUI form/confirmation shows a generated command preview; direct actions are classified `none`.
- [x] Canonical command names are available to agents and assistive technology.
- [x] Both renderers use the shared semantic token vocabulary.
- [x] `overview` shows the seven-group strip; `--plain` is ASCII; `--json` is unchanged.
- [x] A seeded missing effect, binding, guide, docs, or preview flag fails the design-conformance checker.
- [x] Representative features pass the manual conformance checklist.
- [x] Docs, changelog, AI log, and gates pass.

## Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output |
|---|---|---|---|---|---|
| 1 | Authority and deviations | Orchestrator, Implementation | — | `docs/design.md`, `CHANGELOG.md` | One contract with deviations |
| 2 | Effect metadata and help | Implementation, Test | 1 | `contracts/client-surface.json`, generated shell/browser tables, shell help, HelpPanel | Effect coverage 101/101 |
| 3 | Command previews and accessible descriptions | Implementation, Test | 2 | `apps/web/src/lib/*.svelte`, preview builder/tests | Preview on mutating forms |
| 4 | Shared token vocabulary | Implementation, Test | 1 | `contracts/design-tokens.json`, `app.css`, `layout.rs`, governance checker | One role vocabulary |
| 5 | CLI overview strip | Implementation, Test | 1 | `crates/quantrule-shell/src/output/*`, `overview` golden | Overview navigation strip |
| 6 | Parity checker and feature sweep | Test, Implementation | 2–5 | governance checker, e2e, docs | Structural gate + representative sweep |
| 7 | Verification and PR | Orchestrator, Test | 1–6 | plan, AI log, changelog | Green gate + review |

## Verification

| Check | Command | Expected |
|---|---|---|
| HTML/TS check | `cd apps/web && bun run check` | 0 errors, 0 warnings |
| Web unit | `cd apps/web && bun test` | All pass |
| Web e2e | `cd apps/web && bun run e2e` | All pass; updated snapshots reviewed |
| Contract | `qr-governance contract check` | 101 commands; effects complete |
| Generated artifacts | `qr-governance contract generate --write`; no diff | Current |
| Shell | `cargo test -p quantrule-shell` | Pass |
| Governance | `cargo test -p quantrule-governance`; `check --all` | Pass |
| Full gate | `tools/gate.sh` | Pass (governance changed) |
| Docs | `check --checker doc-length`; `--checker links` | Pass |
| Diff | `git diff --check` | Clean |

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Preview work becomes a mega-PR | Land the builder and component first; require previews on mutating forms; verify a representative e2e subset | Split the remaining forms into a follow-up before merge |
| Snapshot churn | Regenerate only affected screens and review wide/narrow | Revert the snapshot commit |
| Token checker overreaches | Validate role vocabulary and presence, not exact values | Narrow the checker |
| CLI strip pollutes commands | Restrict to `overview`; golden-test only that command | Remove the strip and keep breadcrumbs |
| Effect ambiguity | Resolve the primary effect in the contract; stop on an unclassifiable command | Escalate the command |
| A preview implies a path is sent | Use `<csv-path>` placeholders and identifiers | Correct the preview template |
| Governance full gate | Budget time; keep the checker focused | Split the checker into a follow-up |

## Stop conditions

- A new dependency is required.
- A command's effect cannot be classified without changing its meaning.
- A token role has no meaningful mapping in one renderer.
- A preview would require sending a filesystem path to the gateway.
- The full gate fails for a reason outside this scope.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Phase 1 / authority | One contract with deviations | `check --all`; `doc-length` | Pass | `docs/design.md` records the deviations and the cross-interface unit; `doc-length` passes | Pass | Orchestrator | 2026-12-12 |  |
| V2 | Phase 2 / effects | 101/101 effects and previews; read/mutate consistency | contract check | Pass | 101/101 effects and previews; contract check passes with seeded failure tests | Pass | Test Engineer | 2026-12-12 |  |
| V3 | Phase 2 / help | Effect in help text and JSON | shell help tests | Pass | Shell help text, help JSON, and the browser Help table expose the effect | Pass | Test Engineer | 2026-12-12 |  |
| V4 | Phase 3 / preview builder | Quoting and placeholders | `bun test` | Pass | 4 preview tests pass; 330 web unit tests pass | Pass | Test Engineer | 2026-12-12 |  |
| V5 | Phase 3 / preview UX | Mutating forms show preview; copy/accessibility | `bun run e2e` | Pass | Config upload, annotations, login, account, stage, history, simulation, research archive/erase, and profile previews tested; 181 pass, 1 skipped | Pass | Test Engineer | 2026-12-12 | Representative sweep |
| V6 | Phase 4 / tokens | Both renderers map every role | governance + web tests | Pass | `design-tokens` checker and 3 fixture tests pass | Pass | Test Engineer | 2026-12-12 |  |
| V7 | Phase 5 / CLI strip | Overview only; plain ASCII; JSON unchanged | shell golden | Pass | Overview strip test and ASCII/width unit test pass | Pass | Test Engineer | 2026-12-12 |  |
| V8 | Phase 6 / parity | Seeded missing field fails | governance tests | Pass | `design-conformance` rejects missing effect, browser binding, panel guide, docs, and preview; 8 fixture tests pass | Pass | Test Engineer | 2026-12-12 |  |
| V9 | Phase 6 / sweep | Representative features pass checklist | manual + e2e | Pass | Representative mutating paths show preview and effect; no 101-command manual audit claimed | Pass | Orchestrator | 2026-12-12 |  |
| V10 | Phase 7 / web | Check, unit, e2e | web commands | Pass | 0 errors/warnings; 330 unit; 181 e2e pass, 1 skipped | Pass | Test Engineer | 2026-12-12 |  |
| V11 | Phase 7 / gate | Full gate | `tools/gate.sh` | Pass | `gate passed: full` | Pass | Orchestrator | 2026-12-12 |  |
| V12 | Phase 7 / docs | Docs, changelog, AI log | `check --all` | Pass | `governance check ok`; docs, changelog, and AI log updated | Pass | Orchestrator | 2026-12-12 |  |
| V13 | Closure / PR | PR opened with evidence | `gh pr view` | Green | PR #1632; plan_and_check, rust, web, web-e2e, web-cross-browser, and Gate pass | Pass | Orchestrator | 2026-12-12 | Review gate requested |
| V14 | Closure / cleanup | Worktree and branch removed | `qr-governance worktree check <worktree>` | Clean |  | Pending |  |  |  |

## Related documents

- [`docs/design.md`](../../design.md)
- [`docs/workflows/requirements-design.md`](../../workflows/requirements-design.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
