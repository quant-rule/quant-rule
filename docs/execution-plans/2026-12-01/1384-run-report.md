# Execution Plan — Run Report Summary

- Status: **Verified**
- Proposed: 2026-12-01 (UTC)
- Approved: 2026-12-01 (UTC); the human approved the Run Report slice and asked to proceed
- Verified: 2026-12-01 (UTC); every verification row is Pass; implementer self-check
- Claim type: Behaviour Claim
- Owner: Human
- Workflow: [Requirements & Design](../../workflows/requirements-design.md), [Execution Plan](../../workflows/execution-plan.md)
- Issue: [#1384](https://github.com/quant-rule/quant-rule/issues/1384)
- Branch / worktree: `feat/1384-run-report` in `../quant-rule--1384-run-report`
- Baseline: `main` at `4a77ae98`

## 1. Intent

A trader can submit a backtest and read its identity, stages, provenance, artifacts, and digest, but the evidence screen shows no performance. The diagnostic portfolio stage already displays published P&L, while the evidence run does not. The result is that the operator must download `portfolio/metrics.json` and read it outside the product to answer the first question of the research loop: did the strategy make money after costs?

This slice makes a succeeded run's published portfolio metrics readable in both clients, from one generated contract, without recomputing anything.

## 2. Current state

| Area | Current behaviour |
|---|---|
| `RunDetail` | `run_id`, status, owner, stages, model artifact, provenance, artifacts, digest, error, actions; no performance fields |
| Browser portfolio stage | `PortfolioStagePanel.svelte` parses `portfolio/metrics.json` and the published CSVs for a **diagnostic** stage only |
| Evidence artifacts | `get_run_artifact` reads the object by the hash the run recorded and verifies size and SHA-256 |
| Gateway | `/runs/{id}`, `/runs/{id}/cancel`, `/runs/{id}/digest`, `/runs/{id}/lineage`, and `/runs/{id}/artifacts/{*name}` are proxied; `/report` is not |
| Contract | Before this slice: 67 commands, 78 views, 37 errors; the generated shell table, browser bindings, docs, and conformance gate are current |

The portfolio artifact already contains every field this slice presents: return, P&L, costs, drawdown, trade counts, win rate, profit factor, average trade, average hold, exposure, halt flag, and monthly returns. The missing piece is a read model and two renderers.

## 3. Scope

Included:

- One new command, `run report <run_id>`, returning a `RunReport`.
- One evidence route, `GET /runs/{id}/report`, reading `portfolio/metrics.json` from the run's recorded artifact set.
- Three contract views: `RunReport`, `RunMetrics`, `MonthlyReturn`.
- Shell text and `--json` output; browser Report section in the Run detail screen.
- Generated command tables/docs, conformance and parity fixtures, E2E coverage, changelog, and AI log.

Explicit non-goals:

- Trades table, equity/drawdown series or chart, and run-to-run comparison. Those are the next slices.
- Config upload or config content inspection.
- Navigation reordering, Overview, research preflight, pickers, and formatting metadata.
- Any model, strategy, execution, portfolio, or analytics behaviour change.
- Any schema migration, new dependency, or new service.

## 4. Decisions

| Decision | Choice | Consequence |
|---|---|---|
| Command shape | Add `run report`; do not change `run status` | The new capability is a new command, as required; the existing evidence contract stays stable |
| Where the report is assembled | Evidence service read model over the recorded artifact | No client computes a metric; the shell and browser render the same fields |
| Artifact identity | Find `portfolio/metrics.json` in the run record; read the blob by its recorded hash; verify size and digest | A report cannot read a name outside the run's artifact set, and a changed blob is refused |
| Availability | `available=false` with a note for non-succeeded runs and runs without the metrics artifact | The command is useful before completion and on old runs; it does not invent zeros |
| Malformed metrics | Return `internal` 500 | The artifact is the published evidence; a schema failure is a defect, not a missing result |
| Fields | Publish the metrics JSON fields except `open_position`; include `monthly_returns` | The summary is complete for the first question; the open-position object is a later detail |
| Numeric formatting | Publish raw numbers; labels and units are presentation | No new format metadata in this slice; the same values appear in both clients |
| Chart | None in this slice | No new presentation-only exception is needed |

## 5. Contract additions

Command:

```text
run report <run_id>
GET /runs/{run_id}/report
response RunReport
```

Views:

- `RunReport`: `run_id`, `status`, `data_version`, `config_hash`, `model_artifact_id`, `digest`, `available`, `note`, `metrics`.
- `RunMetrics`: the portfolio metrics fields and `monthly_returns`.
- `MonthlyReturn`: `year`, `month`, `return_fraction`.

Browser binding: section `runs`, component `RunReport.svelte`, control `Run report`, test id `run-report`.

Errors: `run.not_found`, `run.invalid`, `profile.not_found`, `service.unavailable`, `internal`.

## 6. Work breakdown

| # | Work | Paths | Role |
|---|---|---|---|
| 1 | Add the command and three views to the contract | `contracts/client-surface.json` | Architect |
| 2 | Regenerate the shell table, browser bindings, hash, and generated docs | `qr-governance contract generate --write` | Architect |
| 3 | Add the report types and serde tests | `crates/quantrule-api/src/report.rs`, `lib.rs` | Implementation |
| 4 | Add the evidence route and metrics parser | `crates/quantrule-evidence-service/src/routes/runs/report.rs`, `runs.rs`, `routes/mod.rs` | Implementation |
| 5 | Add the gateway proxy route and deadline test | `crates/quantrule-gateway/src/server/routes.rs`, `proxy/evidence.rs`, tests | Implementation |
| 6 | Add the shell command variant, parser, dispatch, renderer, tests | `crates/quantrule-shell/src/command/**` | Implementation |
| 7 | Add the browser report component, binding, types, and Run detail integration | `apps/web/src/lib/RunReport.svelte`, `RunDetail.svelte`, `screens.ts`, `types.ts` | Implementation |
| 8 | Update conformance/parity counts and fixtures | `conformance.test.ts`, `clientParity.test.ts`, `tests/fixtures/client-parity/view.json` | Test Engineer |
| 9 | Add E2E coverage | `apps/web/e2e/run-detail.e2e.ts` | Test Engineer |
| 10 | Update living docs, changelog, AI log, and the plan verification table | `docs/**`, `CHANGELOG.md` | Code Reviewer |

## 7. Acceptance criteria

- `run report <run_id>` prints the run identity, availability, metrics, and monthly returns; `--json` prints the `RunReport` object.
- The browser Run detail has a Report control that shows the same metrics and monthly returns.
- A succeeded run with `portfolio/metrics.json` reports `available=true`.
- A queued, running, failed, or cancelled run reports `available=false` with a note.
- A succeeded run without the metrics artifact reports `available=false` with a note.
- A missing run returns `run.not_found`; a malformed metrics artifact returns `internal`.
- No client recomputes a return, a drawdown, a trade statistic, or a monthly return.
- Contract generation/check, governance, shell tests, web tests, E2E, and the full gate pass.
- The parity fixture and conformance counts name the new command and views.

## 8. Verification

| Check | Command | Expected |
|---|---|---|
| Contract | `qr-governance contract check` | 68 commands, 81 views, 37 errors |
| API | `cargo test -p quantrule-api` | serde and nullable-field tests pass |
| Evidence | `cargo test -p quantrule-evidence-service` | report route tests pass |
| Gateway | `cargo test -p quantrule-gateway` | `/runs/{id}/report` route and deadline pass |
| Shell | `cargo test -p quantrule-shell` | parser, text, and `--json` tests pass |
| Web | `cd apps/web && bun run check && bun test` | 0/0; all tests pass |
| E2E | `cd apps/web && bun run e2e` | Chromium passes, including the report section |
| Conformance | `qr-governance check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full` |

## 9. Risks and recovery

- The artifact name may differ on older runs. The route treats a missing artifact as `available=false`, not an error.
- A metrics schema change can make the parser reject a valid new artifact. The route returns `internal` and the defect is fixed in the reader; the artifact is never rewritten.
- The report adds a command count and a contract hash change. Every hard-coded count and fixture is updated deliberately; generated tables are not hand-edited.
- The browser report fetch adds a second request on Run detail. A failure shows an error with a retry; it does not clear the run record.
- Rollback is a revert of the slice; no migration or artifact change is involved.

## 10. Stop conditions

- A report needs a value that is not in `portfolio/metrics.json`; stop and scope the next slice rather than recomputing in a client.
- A change would alter a model, strategy, execution, portfolio, or analytics value; stop; this is a read-only slice.
- The contract generator or conformance gate cannot express the view without a new exception; stop and request a decision.
- A test requires weakening an existing guarantee; stop.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R01 | Contract command | `run report` is declared with a route, response, errors, and browser binding | `contracts/client-surface.json`; `qr-governance contract check` | Present; no duplicate | contract ok: 68 commands, 81 views, 37 errors | Pass | Architect | 2026-12-01 | Implementer self-check  |
| R02 | Contract views | `RunReport`, `RunMetrics`, `MonthlyReturn` resolve and every field is typed | Contract check; conformance | All fields resolve | views resolve; 81 views pass conformance | Pass | Architect | 2026-12-01 | Implementer self-check  |
| R03 | Generation | Generated Rust, TypeScript, hash, surface, and docs are current | `qr-governance contract generate --write`; second `check` | No stale artifact | generated artifacts current; second check clean | Pass | Architect | 2026-12-01 | Implementer self-check  |
| R04 | API | Report types serialize and deserialize nullable metrics and monthly returns | `cargo test -p quantrule-api` | Pass | 9 API tests pass | Pass | Implementation | 2026-12-01 | Implementer self-check  |
| R05 | Evidence success | A succeeded run with the metrics artifact returns the published fields | `cargo test -p quantrule-evidence-service` | `available=true`; values match | 6 evidence report tests pass | Pass | Implementation | 2026-12-01 | Implementer self-check  |
| R06 | Evidence unavailable | A queued/running/failed run and a metrics-less run return a note | Evidence tests | `available=false`; no error | queued and metrics-less runs return available=false | Pass | Implementation | 2026-12-01 | Implementer self-check  |
| R07 | Evidence integrity | A blob that does not match the run record is refused | Evidence test | `internal`; no fields | changed blob refused with internal | Pass | Implementation | 2026-12-01 | Implementer self-check  |
| R08 | Gateway | `/runs/{id}/report` proxies with the normal deadline | Gateway tests | 200 route; timeout rule | 11 gateway surface tests pass | Pass | Implementation | 2026-12-01 | Implementer self-check  |
| R09 | Shell parser | `run report <id>` parses; a missing id is usage | Shell tests | Same as contract | run report parses; all contract options accepted | Pass | Test Engineer | 2026-12-01 | Implementer self-check  |
| R10 | Shell text | Text prints identity, availability, metrics, monthly returns | Shell test | Same values as JSON | shell text test passes | Pass | Code Reviewer | 2026-12-01 | Implementer self-check  |
| R11 | Shell JSON | `--json` prints the `RunReport` object | Shell test | Contract shape | shell --json test passes | Pass | Code Reviewer | 2026-12-01 | Implementer self-check  |
| R12 | Browser binding | Every command still has one screen binding | `bun run check`; conformance | 68/68 | bun run check 0/0; 68 bindings | Pass | Code Reviewer | 2026-12-01 | Implementer self-check  |
| R13 | Browser report | Run detail shows the Report control and the published metrics | Playwright | Same values as shell | 90 Chromium E2E pass, including report | Pass | Test Engineer | 2026-12-01 | Implementer self-check  |
| R14 | Browser unavailable | A non-succeeded run shows the note, not zeros | Playwright | No fabricated metric | non-succeeded note E2E passes | Pass | Test Engineer | 2026-12-01 | Implementer self-check  |
| R15 | Parity fixture | The client parity command list includes `run report` | Shell and browser parity tests | Equal | shell and browser parity tests pass | Pass | Test Engineer | 2026-12-01 | Implementer self-check  |
| R16 | Governance | `qr-governance check --all` | Command | `governance check ok` | governance check ok | Pass | Release Verifier | 2026-12-01 | Implementer self-check  |
| R17 | Full gate | `tools/gate.sh` | Command | `gate passed: full` | gate passed: full | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| R18 | Docs | README, command surface, manual, client reference, changelog, AI log | Doc review; generated check | Current; no stale count | docs/changelog/AI log updated; governance ok | Pass | Code Reviewer | 2026-12-01 | Implementer self-check  |
