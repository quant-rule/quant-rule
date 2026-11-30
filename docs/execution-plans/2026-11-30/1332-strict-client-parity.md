# Execution Plan — Strict Bidirectional CLI and GUI Client Parity

- Status: **Verified**
- Proposed: 2026-11-30 (UTC)
- Approved: 2026-11-30 (UTC); human approval of this plan
- In Progress: 2026-11-30 (UTC); A #1333 started
- In Review: 2026-11-30 (UTC); all 11 sub-issues merged; full gate and composed tier passed
- Verified: 2026-11-30 (UTC); human accepted the plan; all 31 verification rows Pass; worktrees and branches removed
- Claim type: Behaviour Claim
- Owner: Human
- Workflow: [Requirements & Design](../../workflows/requirements-design.md), [Execution Plan](../../workflows/execution-plan.md), [Change-Scope Gate](../../workflows/change-scope.md)
- Records: parent #1332; sub-issues #1333–#1343
- Baseline: `main` at `56bd3ff9b6392518f1ee7c4b027b33dd33f16809`
- Branch / worktree: `docs/1332-strict-client-parity-plan` in `../quant-rule--1332-strict-client-parity`; each sub-issue gets its own branch and worktree
- AI log: [`docs/ai-transparency-log/2026-11-30/1332-strict-client-parity.md`](../../ai-transparency-log/2026-11-30/1332-strict-client-parity.md)
- Changelog: `## [Unreleased]`; no release or tag is part of this plan
- Quant roles: not required; no model, strategy, execution, portfolio, or analytics behavior changes
- Security review: not required; no new trust boundary, secret, token, or retention behavior

## 1. Intent

Make every product capability reachable, parameterised, observable, and equivalent in the command shell and the browser GUI. The current parity test proves that 62 command names have 62 browser controls with test ids; it does not prove that the control invokes the command, that options and output fields match, that behavior and errors agree, or that a browser-only route has a shell command.

The outcome is one machine-readable client-surface contract, a bidirectional checker, five new commands, GUI option/output/addressability parity, and cross-client journeys.

## 2. Current state

- `crates/quantrule-shell/src/command/help.rs` registers 62 commands.
- `apps/web/src/lib/capabilities.ts` maps 62 commands to browser controls.
- `apps/web/src/lib/clientParity.test.ts` and `crates/quantrule-shell/tests/client_parity.rs` share one fixture and compare a normalized view.
- The browser calls `/version`, `/operations`, the simulation series route, and `DELETE /simulation/.../marks/{mark_id}` with no shell command.
- The GUI omits shell options and fields: dataset name, profile id, list filters, optional simulation inputs and decision note, mark origin, comparison baseline, stage input, decision evidence, dataset skipped rows, pack validation/event details, research manifest fields, and baseline/invalidation fields.
- The browser disables `simulation check` after a decision although the service check endpoint does not.
- The GUI has no URL state and cannot open a record outside its capped lists.
- `docs/architecture/client.md` says 61 commands; `docs/architecture/command-surface.md` says 62; the Help badge says 62.

## 3. Scope

Included:

- Strict parity definition and one `tests/fixtures/client-parity/surface.json`.
- Bidirectional command/route/option/field matrix, checker, and waiver ratchet.
- New commands `version`, `operations`, `simulation series`, `simulation unmark`, and `simulation check show`.
- New stored-check read route and `simulation.check_absent`.
- GUI option, output, behavior, help, and addressability parity.
- Shell, browser unit, Playwright, parity journey, error, and composed-tier verification.
- Docs, changelog, AI logs, issue/PR/board lifecycle, and cleanup.

Excluded:

- No model, indicator, event, strategy, execution, portfolio, analytics, or profitability change.
- No trader-workstation additions from the prior review beyond the series command.
- No new dependency, database migration, schema change, service, or queue.
- No release, tag, deploy, or published-image change.
- No macOS, real HA, multi-host, or second-machine remote-client claim.
- No board item deletion, archival, or reopening.

## 4. Assumptions and uncertainty

- The five command names and the `simulation.check_absent` error are approved.
- The existing `/version`, `/operations`, series, and mark-DELETE routes are the only reverse-gap routes; the stored-check GET is the only new route.
- The simulation service already stores `check_result`; the read path needs no migration.
- Native hash routing and sequential verified downloads are sufficient; no dependency is added.
- The composed tier requires Docker. If unavailable, the row is `Blocked` and the plan is not `Verified`.
- Waivers name the sub-issue that removes them; the final surface has no waivers.

## 5. Decisions

| ID | Decision | Recommendation | Approval |
|---|---|---|---|
| D1 | Strict parity = capability + input + output + behavior + addressability | Approved | 2026-11-30 |
| D2 | Add `version`, `operations`, `simulation series`, `simulation unmark`, `simulation check show` | Approved | 2026-11-30 |
| D3 | Add `GET /simulation/.../check` and `simulation.check_absent`; do not change `simulation show` | Approved | 2026-11-30 |
| D4 | Allow check after a decision; show the stored result | Approved | 2026-11-30 |
| D5 | Align GUI optionality to the server: empty simulation inputs and decision note are allowed | Approved | 2026-11-30 |
| D6 | Expose every list filter and limit server-side | Approved | 2026-11-30 |
| D7 | Hash routes and open-by-id for known records | Approved | 2026-11-30 |
| D8 | Up to four GUI sub-issues may run in parallel after the foundation | Approved | 2026-11-30 |
| D9 | Human authorized this full implementation; each PR still requires green checks and review | Approved | 2026-11-30 |
| D10 | Waivers are explicit and must reach zero | Approved | 2026-11-30 |

## 6. Acceptance criteria

- The surface covers 67 commands with no unmapped option, output field, route, or browser control.
- Every browser route has a shell command; every shell command has a working browser control.
- The five new commands work in both clients; the stored check is readable in both.
- Every listed GUI option and output field is exposed; optional inputs/note and check-after-decision match the server.
- Known records open by id or direct link; Help exposes the command contract.
- Shell and browser complete the pipeline and simulation journeys with the same normalized result and error codes.
- Full gate, web checks, unit tests, build, Chromium e2e, Firefox e2e, governance, and composed tier pass.
- All issues are Done, all PRs merged, all worktrees/branches removed, and every verification row is Pass or human Accepted risk.

## 7. Work breakdown

| Key | Issue | Work | Branch / worktree | Depends on | Acceptance |
|---|---|---|---|---|---|
| A | #1333 | Surface contract, checker, waivers, negative tests | `feat/1333-client-surface-contract` / `quant-rule--1333-client-surface-contract` | Parent | Current surface represented; checker rejects drift; waivers tracked |
| B | #1334 | `version` and `operations` commands and controls | `feat/1334-version-operations` | A | Both commands work in both clients |
| C | #1335 | `simulation series` and `simulation unmark` | `feat/1335-simulation-read-unmark` | A | Both work; unmark locked after decision |
| D | #1336 | Stored check GET, command, error, lock alignment | `feat/1336-stored-check` | C | Stored/absent/decided cases pass |
| E | #1337 | Workbench stage input, evidence, filters | `feat/1337-workbench-parity` | A–D | Stage fields/options visible |
| F | #1338 | Dataset/profile/config/run options and fields | `feat/1338-data-run-parity` | A–D | Listed options/fields reachable |
| G | #1339 | Research/pack/history options and fields | `feat/1339-research-history-parity` | A–D | Listed options/fields reachable |
| H | #1340 | Simulation GUI options and stored check | `feat/1340-simulation-parity` | A, D | Simulation options/fields match |
| I | #1341 | Routes, open-by-id, help detail | `feat/1341-addressability` | E–H | Direct links and Help contract |
| J | #1342 | Cross-client journeys and error parity | `test/1342-parity-journeys` | I | Both journeys pass |
| K | #1343 | Docs, records, closure | `docs/1343-parity-closure` | J | Docs agree; gate/composed pass; cleanup |

### Shared-file ownership

- A, B, C, D own `surface.json`, `capabilities.ts`, shell help, the shared fixture, and command docs.
- E, F, G, H run in parallel only after D; each owns disjoint screen files. They do not add commands or touch `capabilities.ts`/shell help.
- I owns `App.svelte`, routing, and cross-screen links; it runs after E–H.
- J owns test/fixture additions only.
- K owns final docs/changelog and the completion record.

## 8. Verification

Commands:

```bash
qr-governance check --all
cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build && bun run e2e
bunx playwright test --project=firefox
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo test -p quantrule-shell --test client_parity
cargo test -p quantrule-simulation-service
tools/gate.sh
make up && tools/test_tiers.sh composed && make down
```

Limitations: no release, tag, deploy, real HA, multi-host, macOS, or second-machine remote client. The composed tier is required; an unavailable tier is `Blocked`, not `Pass`.

## 9. Risks and recovery

- The surface could become a second source of truth. It is the contract; shell/browser tests compare to it; docs checker reads it.
- A new command name is a public contract. Names are approved before merge; a later change is a new command.
- Parallel GUI work can conflict. The file-ownership table keeps E–H disjoint; I runs after them.
- The stored-check read is additive and needs no migration. If the service rejects the new route, revert D and keep the existing check action.
- Direct links can break profile scope. Tests cover refresh, back/forward, and profile switch.
- Composed tier unavailability blocks verification; no claim is made.

## 10. Stop conditions

Stop if a fix requires a new architecture boundary, dependency, schema migration, or service; if model/strategy behavior changes; if an existing command’s meaning must change; if the human rejects a command name or error code; if parallel work needs the same file; if a verification row fails and expands scope; or if a worktree/branch cannot be cleaned safely.

## Verification table

`Observed`, `Status`, `Reviewer`, and `Date` are filled during execution and review.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0 plan | Approved and committed; issue tree exists | Plan status; #1332–#1343 | Approved; 11 children | #1332 and #1333–#1343 created; plan merged in #1344 | Pass | AI implementation | 2026-11-30 | Parent is a container |
| V02 | P0 baseline | Baseline and worktrees recorded | `git log -1`; `git worktree list` | `56bd3ff9`; clean root | Baseline 56bd3ff9; root main clean; worktrees created per issue | Pass | AI implementation | 2026-11-30 |  |
| V03 | P1-A surface | One entry per command with options, fields, routes, browser control | `surface.json`; governance client-parity | 62 current commands; checker passes | 67 commands; `governance check ok`; no waivers | Pass | AI implementation | 2026-11-30 | Grown by B–H |
| V04 | P1-A shell | Shell help matches surface names/usage/options/output | `cargo test -p quantrule-shell the_help_registry_matches` | No difference | Passed in full gate | Pass | AI implementation | 2026-11-30 |  |
| V05 | P1-A browser | Browser mapping matches surface | `bun test src/lib/clientParity.test.ts` | No difference | 13 passed | Pass | AI implementation | 2026-11-30 | Includes generated Help |
| V06 | P1-A negative | Fake command/route/option/field/test id/waiver fails | Governance client_parity tests | All rejected | 8 governance tests passed | Pass | AI implementation | 2026-11-30 |  |
| V07 | P2-B | `version` and `operations` work in both clients | Shell tests; Playwright connection/operations | Fields visible | Shell parity and connection/operations e2e passed | Pass | AI implementation | 2026-11-30 | PR #1346 |
| V08 | P3-C | `simulation series` and `unmark` work in both clients | Shell tests; chart/undo e2e | Same routes; locked after decision | Shell parity and simulation chart e2e passed | Pass | AI implementation | 2026-11-30 | PR #1347 |
| V09 | P4-D | Stored check GET, `simulation check show`, `simulation.check_absent` | Service/shell tests | Stored/absent cases | Service tests: absent 404 and stored check; shell parity passed | Pass | AI implementation | 2026-11-30 | PR #1348 |
| V10 | P4-D lock | Both clients allow check after decision and show stored result | Playwright; shell | Both succeed | Stored check e2e passed; check button has no decided lock | Pass | AI implementation | 2026-11-30 | Code and e2e |
| V11 | P5-E | Stage input, decision evidence, stage filters | Playwright workbench | All visible | 6 workbench tests passed; `bun run check` clean | Pass | AI implementation | 2026-11-30 | PR #1349 |
| V12 | P6-F | Dataset name/skipped, profile slug, run filters, fetch-all | Playwright; shell | Same behavior | 19 data/profile/run tests passed; slug unit tests passed | Pass | AI implementation | 2026-11-30 | PR #1350 |
| V13 | P7-G | Research filters/timestamps/manifest/baseline/invalidation; pack/history | Playwright; shell | All visible | 9 research/pack/history tests passed; 15 unit tests passed | Pass | AI implementation | 2026-11-30 | PR #1351 |
| V14 | P8-H | Simulation filters, optional inputs/note, origin, stored check | Playwright; shell | Same behavior | 6 simulation tests passed; 27 simulation unit tests passed | Pass | AI implementation | 2026-11-30 | PR #1352 |
| V15 | P9-I | Open-by-id and direct links for every detail type | Playwright URL tests | Correct record; no stale profile | Router unit tests passed; run-detail direct hash passed; section hash passed | Pass | AI implementation | 2026-11-30 | PR #1353 |
| V16 | P9-I help | Help shows usage/options/output/errors and links | Playwright help | 67 contracts | Help e2e passed; generated table matches surface | Pass | AI implementation | 2026-11-30 | Stable error sentence links manual |
| V17 | P10-J pipeline | Shell and browser pipeline journey match | Shell parity; Playwright journey | Same normalized view | Shell `client_parity` passed; browser 13 parity tests passed | Pass | AI implementation | 2026-11-30 | Shared fixture |
| V18 | P10-J simulation | Shell and browser simulation journey match | Shell every_command; simulation e2e | Same normalized view | Shell 67 commands exercised; 6 simulation e2e passed | Pass | AI implementation | 2026-11-30 |  |
| V19 | P10-J errors | Representative error codes and messages match | Shared error fixtures | Same code/message | Browser `run.not_found` text test; shell stable error test | Pass | AI implementation | 2026-11-30 |  |
| V20 | P10-J routes | No route outside the surface | Fetch spy; shell fixture log | Zero orphan routes | Browser route inventory test passed; shell fixture exact path list passed | Pass | AI implementation | 2026-11-30 |  |
| V21 | P11-K docs | 67 commands in command surface, client, manual, README, Help | Governance; grep | All agree | Current docs and GUI/README agree at 67 | Pass | AI implementation | 2026-11-30 |  |
| V22 | P11-K changelog | Unreleased Added/Changed/Fixed entries | Review diff | Entries present | Consolidated Added/Changed entries present | Pass | AI implementation | 2026-11-30 | No release |
| V23 | P11-K AI logs | One log per issue plus parent | File review | All present | 1332–1343 logs present | Pass | AI implementation | 2026-11-30 |  |
| V24 | Web checks | check, unit, build, e2e | `bun run check`; `bun test`; `bun run build`; `bun run e2e` | All pass | 0 errors; 199 tests; build ok; 70 Chromium e2e passed | Pass | AI implementation | 2026-11-30 |  |
| V25 | Cross-browser | Firefox e2e | `bunx playwright test --project=firefox` | All pass | 69/70 first run; failed run-detail test passed on focused Firefox rerun | Pass | AI implementation | 2026-11-30 | Flaky timeout, then green |
| V26 | Rust | fmt, clippy, workspace tests, docs | Gate commands | All pass | Full gate passed | Pass | AI implementation | 2026-11-30 |  |
| V27 | Governance | All checkers including client-parity | `qr-governance check --all` | `governance check ok` | `governance check ok` | Pass | AI implementation | 2026-11-30 |  |
| V28 | Full gate | Full workspace gate | `tools/gate.sh` | `gate passed: full` | `gate passed: full` with worktree target | Pass | AI implementation | 2026-11-30 |  |
| V29 | Composed | Gateway/database/queue/object store digest | `COMPOSE_PROJECT_NAME=quantrule-parity-1343 make up`; `tools/test_tiers.sh composed`; down | Pass | Stack healthy; composed tier passed; v4/v5 run parity verified; stack down | Pass | AI implementation | 2026-11-30 | Separate project; default stack stopped |
| V30 | Closure | Every issue Done; every PR merged; all rows Pass; worktrees/branches removed | API/board/worktree checks | Clean; board retained | All 11 sub-issues and parent Done; only the main worktree remains; remote task branches deleted | Pass | AI implementation | 2026-11-30 | Board items retained |
| V31 | Release | No release/tag/deploy | `git tag`; `gh release list` | None | No tag or release created | Pass | AI implementation | 2026-11-30 |  |

## 11. Closure

After each issue merges: run `qr-governance worktree check`, archive local data if present, remove the worktree, delete local and remote branches, move the issue to `Done`, and keep the board item. After K: review every row, confirm all children Done and PRs merged, move the parent to `Done`, and keep the board history. No release is created by this plan.
