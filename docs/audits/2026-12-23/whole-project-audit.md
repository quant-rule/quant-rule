# Whole-Project Audit — 2026-12-23

- Date: 2026-12-23 (UTC)
- Status: Published
- Claim type: Behaviour Claim
- Verification: 2026-12-24 — all 62 findings `Verified` by the Improvement Verifier closure pass; see [`improvement-verifier-closure.md`](../../reports/2026-12-24/improvement-verifier-closure.md) and [`quant-validator-remediation.md`](../../reports/2026-12-24/quant-validator-remediation.md)
- Baseline: `25b751b82b565869b2e8ee6c5c6c185f7989545d` (`feat: merge passwordless authentication UX redesign`)
- Branch: `docs/whole-project-audit-2026-12-23`
- Scope: whole repository plus local end-to-end application verification
- Roles: Audit Agent and Release/Operations Verifier, executed as sequential passes; this is not an independent human or external review
- Planner triage: 2026-12-24 — all 62 findings verified against the baseline; no Stale or Duplicate; mapped to 23 work packages in [`whole-project-audit-remediation.md`](../../execution-plans/2026-12-24/whole-project-audit-remediation.md)
- Evidence root: `/home/zantgo/quant-rule-data/evidence/2026-12-23/whole-project-audit/`

## 1. Scope and exclusions

The audit covers all 20 workspace crates, the Svelte browser client, contracts, Compose and deployment descriptors, governance and tool tooling, current living documentation, and the local application path.

Existing records under `docs/audits/`, `docs/reports/`, `docs/execution-plans/`, `docs/assessments/`, `docs/ai-transparency-log/`, and `docs/refactors/` were not used as evidence. Findings use fresh IDs and may duplicate historical work by design.

The baseline is the local tree, which is 4 commits ahead of and 6 commits behind `origin/main`; the `origin/main` v2.5.1/v2.5.2 release commits are excluded. This is not a release Full-Run: no published digest, release tag, or clean release candidate exists at this baseline.

## 2. Method and static verification

| Check | Result |
|---|---|
| Full workspace gate (`./tools/gate.sh`) | `gate passed: full` — fmt, clippy, workspace tests, rustdoc, governance checkers, Bun check/unit/build |
| Browser unit suite | 364 pass, 0 fail |
| Governance check | `governance check ok` |
| Client contract | `contract ok: 111 commands, 161 views, 50 errors` |
| Runtime platform | Rust 1.99.1, Bun 1.4.2, Docker 29.10.2, Compose 5.8.1 |
| Tracked Python files | 0 |
| Local E2E | Recorded in `docs/reports/2026-12-23/e2e-verification.md` and raw evidence under the evidence root |

Gate success did not catch the findings below; in particular, the command-count, doc-length, contract-error, and Python-guard findings are checker false negatives.

## 3. Coverage

| Lane | Areas examined |
|---|---|
| A1 Contracts/docs | AGENTS, README, architecture, workflows, manual, generated command surface, templates, crate inventories |
| A2 Data/model | `quantrule-data`, `quantrule-model`, registry/model contracts, readings/events/progression/spec/sessions, tests and golden fixtures |
| A3 Backtest/research/simulation | `quantrule-backtest`, `quantrule-research`, `quantrule-simulation`, strategy/execution/portfolio/research/simulation boundaries |
| A4 Services/API/security | app, api, service-api, runtime, gateway, six domain services, auth/session/profile isolation, storage, queue, retention, migrations |
| A5 Clients/document | shell, document/PDF engine, Svelte app, client parity, auth UX, exports/downloads, accessibility |
| A6 Deploy/tooling/governance | deploy validator, governance checkers, Compose, Dockerfiles, tools scripts, deploy/v3, CI workflows |
| A7 Tests/evidence | Required causality/determinism/golden/edge/security/boundary coverage and test fidelity |

## 4. Findings summary

| Severity | Count |
|---|---:|
| Critical | 1 |
| Major | 24 |
| Minor | 33 |
| Info | 4 |
| **Total** | **62** |

## 5. Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-23-01 | Critical | evidence-service | Deleting or expiring a shared stage destroys co-submitters' stage and artifacts | `stage/memory.rs:511-544`; `stage/postgres/delete.rs:88-117`; `stage/postgres_retention.rs:36-45,73-86` | Cross-profile data destruction and missing tombstones | A: delete only requester submission until last; B: refuse shared delete | A | Co-submitter memory/Postgres delete+TTL tests | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-02 | Major | deploy | Release validation accepts checked-in public fixture secrets | `deploy/v3/secrets/README.md:3-9`; `validate/v3.rs:202-226`; `validate/secrets/tests.rs:59-64` | Release gate can pass with publicly known credentials | A: fixture fingerprint denylist in release mode; B: separate provenance gate | A | Release-pinned descriptor with fixture secrets fails; lab opt-in still works | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-03 | Major | tooling | `tools/pki.sh --force` recursively deletes an unvalidated `--out` path | `tools/pki.sh:27-40,55-71` | Typo or bad env var can erase arbitrary directories | A: validate dedicated PKI marker and delete only generated children; B: temp sibling + atomic rename | A | `--force` with `/`, empty, home, unrelated files fails before deletion | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-04 | Major | deploy/DR | Scratch DR pgBackRest containers cannot reach S3 repository network | `deploy/v3/dr/target.sh:311-337,389-391`; `deploy/v3/dr/scratch.sh:148-168` | Scratch restore from lab S3 repository fails | A: attach pgBackRest containers to repository network; B: resolve host-reachable endpoint | A | Network trace and scratch DR restore against S3 repository | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-05 | Major | tooling | `tools/remote.sh` is broken for documented Podman path | `tools/remote.sh:58,64-75,143-145`; `Makefile:177-178`; `README.md:107` | `make remote COMPOSE="podman compose"` fails or inspects wrong runtime | A: derive inspect from selected runtime; B: declare remote Docker-only | A | Fake Podman runtime with no Docker on PATH | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-06 | Major | tooling/security | `secrets.sh` interpolates raw passwords into URLs without encoding | `tools/secrets.sh:72-81,93-110`; `docs/manual/08-operations.md:280-283` | Reserved characters produce malformed URLs and auth failure | A: percent-encode userinfo; B: reject non-URL-safe overrides | A | Reproduced with `a/b?c` and `r#1`; add round-trip test | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-07 | Major | deploy | Database URL validation discards host and never compares endpoint host | `validate/secrets.rs:652-681`; `:242-296` vs queue host check `:322-331` | Validator accepts database URLs pointing at unintended hosts | A: parse and compare host; B: typed shared endpoint validation | A | Mismatched host fails with stable error | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-08 | Major | governance/docs | Command counts are stale in README/AGENTS and checker misses them | `README.md:31` (106), `AGENTS.md:74` (104), `contracts/client-surface.json` (111), `checks/command_count.rs:45-97` | Public docs state two wrong counts; gate reports success | A: fix counts and scan root prose; B: generate count text centrally | A | `rg` finds no stale counts; synthetic stale count fails checker | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-09 | Major | research governance | Living docs contradict whether a model baseline is accepted | `README.md:29-30`; `docs/architecture/README.md:47,51` | Agents can make opposite gating decisions | A: make accepted-baseline statements consistent with ledger; B: reverse if ledger says none | A | Single search shows no contradictory present-tense claim | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-10 | Major | deploy/lab | `deploy/v3/lab.sh` provisions hosts without requiring `--confirm` | `deploy/v3/lab.sh:10-24,186-190,336-339,377-389` | Omitting documented flag still provisions hosts and services | A: require `--confirm` before provisioning; B: document and enforce narrower gate | A | `--reference lab` without confirm exits before SSH/Docker | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-11 | Major | model | DMI/ADX short-series gate breaks DI availability and causality | `readings/adx.rs:53-57`; `timeframe.rs:166-176`; registry `indicators.json:364-389` | Prefixes with `period+1..2*period-1` bars lose valid DI; appended bars change earlier output | A: reject only `len <= period` and gate ADX independently; B: split DI/ADX accumulators | A | Prefix equality tests for `period+1`, `2*period-1`, `2*period` | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-12 | Major | model | `volume_per_range` is incorrectly gated on 5-bar mean volume | `readings/extended/domain_extra.rs:237-250`; registry `indicators.json:2506-2524` | Missing valid readings at startup and after volume disruptions | A: separate branch from mean-volume guard; B: move outside shared block | A | Bar 0 with volume/range returns value; zero range/missing volume returns null | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-13 | Major | model | `signal.macd_zero_cross` suppressed until signal EMA exists | `events/signal.rs:334-348,369-388`; registry event 14 | Valid zero crosses during signal warm-up are not emitted | A: compute zero-cross from line first; B: split line-only and signal-dependent helpers | A | 27–32 bar crafted series emits zero cross without signal cross | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-14 | Major | model | Participation scope emits legacy absorption events 50–52 | `portfolio.rs:239-260`; `scope.rs:41-47`; `events/extended/participation.rs:145-201` | Unowned diagnostic events leak into scoped output | A: exclude absorption and filter events by scope ownership; B: gate legacy branches | A | Scoped participation output equals full filtered by owned codes | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-15 | Major | model | Volume scope suppresses owned `signal.profile_va_breakout`; dependency edges omitted | `events/extended/profile.rs:135-148`; `timeframe/scoped.rs:81-112`; registry `indicators.json:450-463,2333-2349` | Owned event missing in scoped artifact; fingerprints miss deps | A: add event-level deps (`rvol`, profile for POC) to registry/closure; B: special-case computation and provenance | A | Scoped vs filtered-full event 37 test; fingerprint changes with deps | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-16 | Major | model | Close-convention timestamps treated as open in spec as-of and sessions | `timeframe/scoped.rs:382`; `spec.rs:570-589`; `sessions.rs:189-195`; `canonical-ohlcv.md:82-101` | Wrong as-of selection and session membership for supported Close data | A: carry convention into model/session/spec APIs; B: normalize at app boundary with provenance | A | Same series under Open/Close picks same logical bar and session | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-17 | Major | backtest | Strategy availability compares context bar index with execution bar index | `strategy/claim.rs:250-253`; `config/strategy.rs:717-751` | Faster context measurements never match and silently all-Hold | A: rely on view-local causal check; B: compare timestamps/execution coordinates | A | 1h execution + 5m context can match; future context still rejected | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-18 | Major | backtest | Circular module dependency between execution and portfolio | `execution/engine/mod.rs:107`; `execution/engine/bracket_entry.rs:11`; `portfolio/ledger.rs:23` | Violates unidirectional decision stack and no-circular-dependency invariant | A: extract shared quantity module; B: duplicate rounding in execution | A | Boundary scan rejects `execution -> portfolio` import | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-19 | Major | research | `Builder::add` discards explicit unavailable reason when a finite value exists | `analysis/mod.rs:277-282`; call sites in `metrics_risk.rs:125-174`, `metrics_trade_return.rs:166-185,236-265` | Statistically invalid VaR/CVaR/sample metrics published as available | A: explicit reason makes metric unavailable; B: fix call sites to pass `None` | A | Low-sample VaR/CVaR and zero-trade tests assert unavailable reasons | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-20 | Major | research | Overlapping split and invalid costs bypass validation via serde/public fields | `split.rs:39-48,94-101`; `hypothesis.rs:50-65,102-130`; `routes/hypotheses.rs:24-32` | Sealed hypothesis can contain overlapping validation data or invalid costs | A: private validated fields + custom deserialize + seal validation; B: validate plus custom deserialize and fingerprint check | A | Overlap, empty range, negative cost, forged fingerprint all rejected | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-21 | Major | web/auth | Masthead sign-out ignores logout failure and shows signed-out UI | `apps/web/src/App.svelte:117-122,294-295`; `auth.svelte.ts:100-115`; test gap in `auth.e2e.ts:55-84` | Server session stays live while UI claims sign-out; reload signs user back in | A: check logout result and surface error; B: shared sign-out helper used by masthead and panel | A | Failed logout keeps signed-in view and shows retryable error | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-22 | Major | simulation-service | Erase commits before best-effort mirror deletion and records no object keys | `routes/runs.rs:131-155`; `postgres.rs:576-632`; `migrations/0015_simulation_retention.sql:8-17` | Crash/S3 error leaves mark data forever while API reports success | A: durable tombstone keys + sweep; B: fail-closed pending state | A | Failing object store + crash-point test; sweep deletes both mirrors | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-23 | Minor | model | `obv_slope` first available at `2*window-1` instead of `window` | `readings/extended/flow.rs:112-122`; registry `indicators.json:620-639` | Flow events suppressed for 19 bars | A: independent `bar >= window` branch; B: remove inner gate | A | Formula test at bar `window`; prefix causality | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-24 | Minor | model | High-activity resolution emits rejection when ATR is missing/zero | `events/extended/domain_events.rs:320-358`; registry events 168 | Fabricated rejection events under missing measurement | A: require positive finite ATR before classifying; B: explicit missing-vs-zero handling | A | Missing/zero ATR produces no event | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-25 | Minor | model | High-activity tolerance uses 0.2 vs registry 0.25; event fields not wired | `events/extended.rs:55`; `readings/extended/config.rs:130,143,161-163`; `timeframe/scoped.rs:335-345`; registry events 167–169 | Under-emission and ignored config fields | A: thread config/registry single source of truth; B: fix registry and document constants | A | 0.21–0.24 ATR boundary tests | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-26 | Minor | model | Invalid session config can panic or publish NaN | `events/session.rs:321-333`; `sessions.rs:201-214,25-48` | Library no-panic and finite-output rules violated | A: checked config validation; B: arithmetic guards plus validation | A | Zero windows/minima and single-bar tests return safe null/error | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-27 | Minor | model | VWAP event precedence/suppression not declared in registry | `events/extended/vwap.rs:47-95,191-203`; registry events 21/22/27/28 | Event counts diverge from published formulas | A: record explicit precedence; B: emit every formula match | A | Overlap-bar tests for cross/reclaim/rejection | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-28 | Minor | model/tests | Test coverage gaps allowed multiple model defects | `per_row_base_remaining_indicators.rs:138-164`; `per_row_extended_indicators.rs:640-679`; `domain_tests.rs:611-680` | Golden fixtures lock implementation drift | A: add formula/causality/scoped-vs-full tests; B: require independent assertions before regenerating goldens | A | Each regression fails before fix and passes after | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-29 | Minor | research | Empty-trade analysis omits `observations_trades` (130 of 131 ids) | `analysis/metrics_cost_statistics.rs:286-309,336-345` | Incomplete metric document for valid zero-trade run | Add zero-count observation metric in empty branch | A | Default input returns 131 metrics with zero count | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-30 | Minor | research | `gross_loss` published positive, contract specifies signed sum | `analysis/metrics_trade_return.rs:29`; `docs/manual/21-metric-dictionary.md:118` | Sign contract drift; profit factor depends on magnitude | Keep signed and use `.abs()` in profit factor | A | Losing-trade test asserts negative gross_loss | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-31 | Minor | research | `cost_share_of_gross_profit` uses portfolio gross P&L rather than trade gross profit | `analysis/metrics_cost_statistics.rs:45`; `21-metric-dictionary.md:117,185` | Wrong ratio or unnecessary unavailable | Use winning-trade gross profit denominator | A | Negative total P&L with winning trades test | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-32 | Minor | research | Unrecovered drawdown labelled `no_equity_points` | `analysis/metrics_risk.rs:105-114`; `analysis/statistics.rs:217-230` | Misleading stable reason | Add distinct unrecovered reason | A | Open drawdown reason test | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-33 | Minor | research | Weekly returns collapse missing UTC weeks | `analysis/calendar.rs:121-133` | Multi-week return counted as one weekly return | Iterate consecutive week keys or apply gap rule | A | Week 0 to week 2 gap test | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-34 | Minor | simulation | Check Markdown renders missing `positive_half_years` as zero | `simulation/check.rs:792-805`; `:535-543` | Missing measurement presented as zero | Render null/`—` | A | Empty filtered stats render dash | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-35 | Minor | simulation | Nearest-bar tolerance hardcoded to 450s instead of half timeframe | `simulation/meta.rs:35-36,269`; `bundle.rs:195` | Marks accepted/rejected wrongly on non-15m bundles | Compute from bundle timeframe | A | 60s/3600s boundary tests | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-36 | Minor | simulation | Off-viewport marks drawn on wrong candle when zoomed | `simulation/svg.rs:635-638` | Misleading chart marks | Filter marks to viewport | A | Mark before/after viewport emits no wrong group | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-37 | Minor | simulation | Review pairs entry with an earlier exit when no later exit exists | `simulation/review.rs:180-184` | Reverse-time round-trip return | Skip/unmatched instead of `exits[0]` | A | Exit bar 1/entry bar 5 test | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-38 | Minor | backtest | Intrabar bracket excursions include pre-entry bar extremes | `execution/engine/mod.rs:301-305,726-741`; `execution/engine/exit.rs:21-27` | MFE/MAE claims include pre-entry price movement | Skip excursion update on intrabar entry bar | A | Assert zero excursions until next bar | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-39 | Minor | web/accessibility | Read-only `StatTile` values render as focusable buttons | `apps/web/src/lib/StatTile.svelte:23-35`; call sites in Inspect/Analysis/Portfolio panels | Keyboard/AT users encounter no-op controls | Render non-interactive container unless `onclick` | A | Read-only tile has no button role/tab stop | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-40 | Minor | web/routing | Profile-hub tabs do not update or follow URL query | `ProfileHubPanel.svelte:33-40,55-62`; `App.svelte:346-351` | Reload/back/deep links lose tab state | Derive tab from route and navigate on select | A | Click/reload/back tab URL test | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-41 | Minor | shell/auth | Malformed stored profile blocks auth recovery commands | `command/dispatch/mod.rs:78-87,134`; `session.rs:126-137,185-187`; `profile.rs:72-88`; `auth_commands.rs:154-172` | User cannot log in/out to repair corrupted state | Tolerate malformed profile in recovery mode; clear files on logout | A | Corrupt profile + session recovery tests | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-42 | Minor | web/simulation | Check panel labels/formats mean net as `(R)` with decimal | `SimulationCheckPanel.svelte:58-62,81-86,99-118`; `simulation/check.rs:403-409,886-891` | Unit and formatting error vs server percentage | Relabel and format as percentage | A | `mean_net: 0.01` renders `1.00%` without `(R)` | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-43 | Minor | web/portfolio | Portfolio stage formats exposure as decimal, contract says percent | `PortfolioStagePanel.svelte:41-62,99-103,168`; `contracts/client-surface.json:10815-10820`; `RunReport.svelte:106-108` | Same field renders `0.5` vs `50.00%` across screens | Reuse shared contract formatting; minimal percent patch | Shared | Cross-screen fixture renders 50.00% | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-44 | Minor | web/accessibility | Tab widgets have invalid/incomplete ARIA relationships and keyboard behavior | `Tabs.svelte:46-58`; `ProfileHubPanel.svelte:55-62`; `WorkbenchPanel.svelte:43-76`; `PacksPanel.svelte:82-99`; `RunDetail.svelte:373-384` | Inactive tabs point at active panel; ad hoc tablists lack roving focus | Extend shared Tabs primitive; patch each tablist | Shared | Keyboard/ARIA tests across tablists | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-45 | Minor | deploy/tooling | Descriptor paths/hosts interpolated into remote shell commands unsafely | `tools/stateful.sh:227-229,274-278,454,599`; `validate/network.rs:257-306` | Quotes/metacharacters break or alter remote commands | Restrict safe chars and pass positional args | A | Descriptor with quote/semicolon rejected or passed literally | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-46 | Minor | governance | `doc-length` hardcodes undocumented exceptions to 170-line architecture cap | `AGENTS.md:193`; `checks/doc_length.rs:21-26,52-56`; `http-api.md` 229 lines; `command-surface.md` 310 lines | Rule and gate disagree | Trim/split to cap; or record approved exceptions and derive caps | Split | Line counts and synthetic 171-line test | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-47 | Minor | docs | `quantrule-document` missing from crate inventories/module map | `Cargo.toml:12-13`; `AGENTS.md:50-70`; `README.md:450-470`; `docs/architecture/module-map.md:14-49` | Workspace inventory incomplete | Add crate to inventory/map; generate inventories from cargo metadata | Add | Workspace member appears in all inventories | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-48 | Minor | docs/workflows | Workflow template index incomplete; simulation template names retired registry | `docs/workflows/README.md:199-209`; `templates/simulation-run.md:7`; `simulation-service/criteria.rs:54` | Template-generated records can be rejected | Fix registry version; index all templates; add consistency check | A | No `2026-12-17.2`; index covers directory | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-49 | Minor | governance | `py-guard` misses root Compose files and allowlists whole files | `checks/py_guard.rs:8-29,100-118`; `:266-298` | New Python invocation can escape checker | Scope exceptions to lines; scan Compose/root/data | A | Fixture tests reject Compose Python, release.yml Python, data/*.py | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-50 | Minor | evidence-service | Shared stage cancel has no owner check | `stage/postgres/finalize.rs:107-156`; `stage/memory.rs:479-509` | Co-submitter can cancel another profile's work | Require owner match like run cancel | A | Beta cancel returns conflict; alpha succeeds | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-51 | Minor | evidence-service | Stage lease term resets after erase/re-create | `migrations/0022_stage_lease_outbox.sql:15-16`; `stage/postgres/claim.rs:28-41`; `stage/postgres/delete.rs:95-99`; `submit.rs:27-49` | Stale worker can complete/fail new incarnation | Persist lease epoch tombstone; claim above prior term | A | Delete/recreate/claim term test rejects old worker | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-52 | Minor | data/evidence services | Nested pool acquisition under transaction guard can stall pool | `runtime/adapters/postgres.rs:67-71`; `data-service/postgres.rs:210-244`; `routes/inspect.rs:62-92`; `stage/postgres/delete.rs:22-87` | Eight cache misses stall ~30s and drop cache write | Execute guard checks on transaction connection; avoid pinned guard | A | Small-pool concurrent ladder test completes quickly | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-53 | Minor | gateway | Hourly email cap check-then-claim races across distinct subjects | `gateway/report_email.rs:133-168`; `document_email.rs:444-478`; `adapters/postgres/auth.rs:700-725,797-802` | Concurrent requests can exceed 10/hour cap | Atomic store claim with cap | A | 11 concurrent subjects -> exactly 10 accepted | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-54 | Minor | runtime/security | Predictable temp directory names allow pre-creation DoS | `runtime/temp.rs:9,20-29`; `data-service/upload.rs:74-99` (contrast) | Local user can block staging by pre-creating path | Randomized suffix with bounded retry; or private temp root | A | Pre-create predicted path; helper still succeeds | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-55 | Minor | contracts/queue | Queue producers do not emit documented `quantrule.queue/v1` envelope | `docs/architecture/control-plane.md:31-35`; `outbox.rs:188-195`; `stage/outbox.rs:132-138`; `research/outbox.rs:68-75`; `/version` advertises contract | External/replay consumers cannot decode advertised schema | Emit shared envelope and update consumers; or correct contract/docs | A | Every producer message decodes as documented envelope | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-56 | Info | model/registry | Registry metadata drift for diagnostic claims and cross-owner event references | `docs/registry/README.md:129-130`; `indicators.json` diagnostic claims and 5 cross-owner refs; `checks/registry.rs:509-526` | Ambiguous ownership/claim semantics | Clarify docs and fix refs; add checker consistency | A | Registry checker and jq ownership assertion | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-57 | Info | docs/client | GUI reference lists non-existent profile test ids and wrong profile-switcher behavior | `docs/manual/10-gui-reference.md:53`; `ProfileHubPanel.svelte:43,62`; `ProfileSwitcher.svelte:29-38` | Manual selectors fail for readers/tests | Correct manual; or add promised test ids | A | Manual checker and selector grep | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-58 | Info | contracts | `route.not_found` error code missing from `client-surface.json` | `api/src/error.rs:158-160,222`; `gateway/server/proxy/mod.rs:169-173`; contract check reports 50 errors | Client surface omits a reachable error code | Add code and assert `ErrorCode::ALL` parity | A | Contract reports 51 errors and generated contract contains code | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-59 | Info | simulation | Library contract drift: duplicate-bar doc, split criteria validation, zero horizon | `simulation/bundle.rs:212-221`; `check.rs:125-147`; `simulation-service/criteria.rs:329-400`; `meta.rs:242-249` | Library callers can bypass service validation or see wrong doc | Align library validation/doc with service and risk schema | A | Direct library invalid-input tests | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-60 | Major | gateway/documents | Gateway strips PDF identity headers, breaking verified PDF export and downloads | `gateway/server/http.rs:135-156`; `evidence-service/routes/documents.rs:84-105`; `shell/command/document_export.rs:174-180`; `apps/web/src/lib/documentExport.ts:190-215`; evidence `03-e2e/core/cli/cli-3.log`, `report-pdf.headers` | `run export --format pdf` fails live; browser verified download fails the same way | A: allow the three document headers through; B: explicit safe response-header policy | A | Raw gateway response headers match digest; CLI and browser PDF export succeeds | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-61 | Major | verification contract | Full-run expected canonical digests do not match current reference runs | `docs/workflows/full-run.md:141-142`; observed `03-e2e/core/core-e2e.log`, `verify-v4/digest`, `verify-v5/digest` | Workflow says a differing value is a finding; verification fails against recorded reference | A: confirm intended inputs and update reference with reason; B: restore prior digest if change unintended | Investigate, then A or B | Documented expected equals fresh two-run parity digest | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |
| AUD-2026-12-23-62 | Major | browser E2E | Live accounts browser helper accepts a pre-existing sign-in email and fails with 401 | `apps/web/e2e/accounts-live.e2e.ts:11-29,49-52`; evidence `03-e2e/accounts/browser-accounts-e2e.log`, `test-results/.../error-context.md` | Documented `make accounts-e2e` fails after seeding on a non-empty mailbox; second case never runs | A: wait for a new message created after the request; B: clear mailbox or use unique addresses | A | Full accounts-live suite passes twice on a non-empty mailbox | Verified | [Plan](../../execution-plans/2026-12-24/whole-project-audit-remediation.md) |

## 6. Detail blocks

### AUD-2026-12-23-01 — Shared-stage deletion destroys co-submitters' stage (Critical)

- Expected invariant: a stage is profile-scoped through a submission row; one profile cannot delete or expire another profile's record, artifacts, or object bytes.
- Observed: both memory delete and Postgres `DELETE FROM stage.runs` remove the shared row and all submissions once the requesting profile has one submission; TTL uses the first submitter's timestamp. A retention event is written only for the requester while releases are written for all profiles.
- Root cause: stage delete/TTL operates on the shared run row instead of per-profile submission rows.
- Options: A) delete only the requester's submission; remove the shared run/artifacts only when the last submission is removed, with per-affected-profile retention events; B) refuse delete while more than one submission exists.
- Recommended: A, matching run history semantics.
- Verification: memory and Postgres co-submitter delete/TTL tests; assert other profile still reads stage/artifacts, and row/bytes disappear only after last submission.

### AUD-2026-12-23-02 — Release validation accepts public fixture secrets (Major)

- Expected: release mode refuses fixture or publicly known credentials and still allows the disposable lab opt-in.
- Observed: `validate_release` checks fixture image digests and backup cipher only; checked-in `deploy/v3/secrets` satisfies file validation and is not denied.
- Options: A) fixture-value/fingerprint denylist in release validation with explicit lab opt-in; B) separate provenance check before release.
- Recommended: A.
- Verification: release-pinned descriptor with fixture secrets fails; generated secrets pass; lab path works with opt-in.

### AUD-2026-12-23-03 — `pki.sh --force` deletes arbitrary directories (Major)

- Expected: destructive rotation only touches a known PKI directory or known generated children.
- Observed: any `--out`/`QR_PKI_DIR` is accepted; `--force` immediately runs `rm -rf "$out"`.
- Options: A) validate destination and marker, delete only generated children; B) generate in temp sibling and atomically replace only an existing PKI directory.
- Recommended: A.
- Verification: tests with empty, `/`, home, and unrelated-file directories fail before deletion; valid rotation works.

### AUD-2026-12-23-04 — Scratch DR cannot reach pgBackRest S3 repository (Major)

- Expected: scratch restore reads the configured pgBackRest repository.
- Observed: scratch `docker run` helpers never receive `--network`; only in-place mode attaches `$DR_OVERLAY`, and restore has no network option. Lab repository is `minio:9000`.
- Options: A) attach all scratch pgBackRest calls to repository network; B) resolve/render host-reachable endpoint.
- Recommended: A.
- Verification: trace network args and run scratch DR against S3 repository.

### AUD-2026-12-23-05 — `remote.sh` breaks documented Podman path (Major)

- Expected: selected `COMPOSE` runtime is used consistently.
- Observed: script requires `docker` and uses `docker inspect` even when `COMPOSE="podman compose"`.
- Options: A) derive inspect from selected runtime or use Compose JSON; B) declare remote Docker-only and update docs.
- Recommended: A.
- Verification: fake Podman runtime without Docker succeeds.

### AUD-2026-12-23-06 — Secret URLs do not encode operator passwords (Major)

- Expected: exported password values work in generated database/queue URLs.
- Observed: raw `a/b?c` and `r#1` produced malformed URLs. URL userinfo is not percent-encoded.
- Options: A) percent-encode userinfo; B) reject non-URL-safe overrides.
- Recommended: A.
- Verification: round-trip reserved characters through generated URLs and connection smoke test.

### AUD-2026-12-23-07 — Database URL validator ignores host (Major)

- Expected: database URL host equals `endpoints.database.host`.
- Observed: `PostgresUrl` discards host; only queue URL validates host.
- Options: A) compare database host; B) shared typed endpoint validator.
- Recommended: A.
- Verification: mismatched host fails; fixture host passes.

### AUD-2026-12-23-08 — Stale command counts and checker gap (Major)

- Expected: all prose counts match the 111-command contract and the gate enforces them.
- Observed: README says 106, AGENTS says 104; `command-count` checks generated tables and selected docs, not those prose locations; gate green.
- Options: A) fix counts and extend checker; B) generate count text centrally.
- Recommended: A.
- Verification: no stale matches; synthetic stale count fails checker.

### AUD-2026-12-23-09 — Contradictory baseline status (Major)

- Expected: one consistent statement of whether `MODEL-2026-12-15-01` is accepted.
- Observed: README says no claim/baseline accepted; architecture status says model baseline accepted and also repeats no claim/baseline accepted in the same row.
- Options: A) align with accepted-baseline statements; B) align with ledger if it says none.
- Recommended: A unless the human's ledger states otherwise.
- Verification: no contradictory present-tense claims.

### AUD-2026-12-23-10 — Lab provisions without confirmation (Major)

- Expected: non-preview provisioning requires `--confirm`.
- Observed: confirmation checked for chaos/failure phase only; normal path reaches `provision` without it.
- Options: A) require `--confirm` for provisioning; B) document and enforce a narrower explicit contract.
- Recommended: A.
- Verification: no-confirm invocation exits before SSH/Docker; preview stays side-effect free.

### AUD-2026-12-23-11 — DI availability/causality violation (Major)

- Expected: DI at bar `period` is available from `period+1` bars and prefix-stable; only ADX waits for `2*period-1`.
- Observed: `AdxSeries::compute` returns all-null whenever `len < 2*period`; `di_reason` also reports insufficient bars.
- Options: A) gate only `len <= period`, gate ADX separately; B) split DI computation from ADX accumulation.
- Recommended: A.
- Verification: prefix equality and availability tests at `period+1`, `2*period-1`, `2*period`.

### AUD-2026-12-23-12 — `volume_per_range` wrongly gated on mean volume (Major)

- Expected: `volume/range` with null only on missing volume or zero range.
- Observed: shared block requires 5-bar mean volume > 0, so early bars and disrupted baselines are null.
- Options: A) separate branch from mean-volume calculations; B) move outside shared block.
- Recommended: A.
- Verification: bar 0 valid value; zero-range/missing-volume null; deliberate golden update.

### AUD-2026-12-23-13 — MACD zero-cross suppressed during signal warm-up (Major)

- Expected: zero-cross uses MACD line only and is emitted when line crosses zero.
- Observed: function returns unless both line and signal exist; zero-cross evaluated later.
- Options: A) compute line-based cross before signal guard; B) separate helpers.
- Recommended: A.
- Verification: crafted series emits zero-cross with no signal; line/signal cross remains absent.

### AUD-2026-12-23-14 — Participation scope leaks legacy absorption events (Major)

- Expected: scoped model publishes only owned artifact indicators/events.
- Observed: scope closure includes `absorption`; participation detector emits codes 50–52 even though artifact code filter excludes them and only the writer filters later.
- Options: A) exclude absorption and filter scoped detector events by owned codes; B) gate legacy emission by scope.
- Recommended: A.
- Verification: triggering fixture scoped output has no 50/51/52 and equals filtered full output.

### AUD-2026-12-23-15 — Volume scoped event dependency gap (Major)

- Expected: scoped `volume` publishes its owned `signal.profile_va_breakout`; dependencies drive computation and fingerprints.
- Observed: event 37 requires `rvol20`; registry inputs omit `rvol`; POC dependency omitted for event 169; scope disables rvol and never adds profile dependency.
- Options: A) add event-level dependencies and include in closure/fingerprint; B) special-case required indicators and dependencies.
- Recommended: A.
- Verification: scoped vs filtered-full event 37 present; fingerprint changes when dependency revision changes.

### AUD-2026-12-23-16 — Close timestamp convention ignored in model (Major)

- Expected: spec as-of and session readings align on declared `bar_end`/`available_at`.
- Observed: open_times use raw Candle timestamp; spec adds reference/evaluation seconds as if all bars open; sessions derive local hour from raw timestamp.
- Options: A) carry convention and interval through model APIs; B) normalize to open timestamps at application boundary with provenance.
- Recommended: A.
- Verification: Open and Close datasets select same logical bar/session membership.

### AUD-2026-12-23-17 — Mixed bar-index availability comparison (Major)

- Expected: context measurements allow causal availability and reject future values.
- Observed: context-local `availability_bar_index` is compared against execution-local `execution_bar_index`, and shorter context timeframes are permitted.
- Options: A) rely on view-local check; B) compare availability time to execution bar close.
- Recommended: A.
- Verification: 1h execution with 5m context can match; future context still rejected.

### AUD-2026-12-23-18 — Execution/portfolio cycle (Major)

- Expected: execution fills, portfolio accounts; no reverse dependency.
- Observed: execution imports `portfolio::floored_steps`; portfolio imports execution types; boundaries test only covers strategy.
- Options: A) extract neutral quantity rounding module; B) duplicate rounding logic.
- Recommended: A.
- Verification: boundary test forbids `execution -> portfolio` import.

### AUD-2026-12-23-19 — Explicit metric unavailability discarded (Major)

- Expected: a declared reliability threshold publishes unavailable with reason.
- Observed: `Builder::add` marks any finite value available and drops the reason; VaR/CVaR and trade-count thresholds become dead code.
- Options: A) explicit reason forces unavailable; B) change all call sites to pass `None`.
- Recommended: A.
- Verification: low-sample VaR/CVaR and zero-trade metrics publish unavailable with declared reason.

### AUD-2026-12-23-20 — Hypothesis sealing bypasses split/cost validation (Major)

- Expected: no construction/deserialization path permits overlapping split or invalid costs in a sealed hypothesis.
- Observed: public serde fields bypass `Partition::new`/`Split::new`; `Hypothesis::seal` validates only non-blank strings; service passes JSON directly.
- Options: A) private validated fields + custom deserialization + seal validation; B) validation + custom deserialize and sealed fingerprint check.
- Recommended: A.
- Verification: overlap, out-of-range, negative cost, and forged fingerprint rejected.

### AUD-2026-12-23-21 — Masthead sign-out ignores failure (Major)

- Expected: sign-out clears local state only after server confirms or session is already gone.
- Observed: `logout()` returns false and preserves session/error, but `App.signOut` discards result and clears auth/profile state; login screen appears while server session lives.
- Options: A) check result and surface retryable error; B) shared sign-out helper.
- Recommended: A.
- Verification: aborted/500 logout keeps signed-in view and error; reload remains signed in.

### AUD-2026-12-23-22 — Simulation erase leaves untracked mark mirrors (Major)

- Expected: erase tombstone names every owned object key and guarantees deletion or retry.
- Observed: DB commit precedes best-effort mirror delete; errors only warn and return success; no object keys/sweep.
- Options: A) durable object keys + sweep; B) fail-closed pending deletion state.
- Recommended: A.
- Verification: failing object store plus crash-point test; sweep removes both mirrors and marks complete.

### AUD-2026-12-23-23 — `obv_slope` delayed (Minor)

- Expected: `OBV - OBV[window]` from bar `window`. Observed: gated inside `bar >= 2*window-1` with extra gate; golden locks bar 39 for window 20.
- Recommendation: compute independently at `bar >= window`.
- Verification: formula test at bar 20; prefix stability; regenerate golden deliberately.

### AUD-2026-12-23-24 — High-activity rejection with missing ATR (Minor)

- Expected: unresolved when ATR missing/zero. Observed: both break booleans false, else emits rejection.
- Recommendation: require finite positive ATR or handle missing explicitly.
- Verification: missing/zero ATR tests emit no event.

### AUD-2026-12-23-25 — High-activity tolerance/config drift (Minor)

- Expected: event 169 uses registry 0.25 ATR and configurable fields affect behavior. Observed: code constant 0.2; several ExtendedConfig fields not copied to event config.
- Recommendation: single config source of truth threaded into detectors and registry alignment.
- Verification: 0.21–0.24 boundary tests and config mutation tests.

### AUD-2026-12-23-26 — Session config panic/NaN (Minor)

- Expected: invalid config returns error or safe nulls. Observed: zero opening-range bars can underflow `bar - 1`; zero minima compute `0.0 / 0` and publish NaN.
- Recommendation: checked config validation plus arithmetic guards.
- Verification: zero windows, single-bar session, empty history tests.

### AUD-2026-12-23-27 — VWAP precedence undeclared (Minor)

- Expected: code matches published formulas or declares precedence. Observed: cross suppressed by reclaim, break suppressed by rejection, rejection suppressed by cross; registry precedence null.
- Recommendation: record explicit precedence with overlap tests, or emit all matching formulas.
- Verification: cross+reclaim, cross+rejection, break+rejection unit tests.

### AUD-2026-12-23-28 — Model coverage gaps (Minor)

- Expected: independent formula/availability/causality/scoped tests catch contract drift. Observed: DI only full fixture, volume_per_range/obv goldens lock wrong nulls, uniform scoped fixture hides unowned/suppressed events, no Close-convention spec/session test.
- Recommendation: add independent assertions and targeted fixtures; regenerate goldens only after they pass.
- Verification: new regression tests fail before each fix.

### AUD-2026-12-23-29 — Missing `observations_trades` (Minor)

- Expected: every analysis returns all 131 metric ids. Observed: empty-trade branch returns early with 130 and omits `observations_trades`.
- Recommendation: emit zero observation count in empty branch.
- Verification: default input returns 131 metrics and zero count.

### AUD-2026-12-23-30 — `gross_loss` sign drift (Minor)

- Expected: signed sum of losing net P&L per dictionary. Observed: `.abs()` publishes positive magnitude.
- Recommendation: keep signed; use `.abs()` in profit factor.
- Verification: losing-trade test asserts negative value and unchanged profit factor.

### AUD-2026-12-23-31 — Cost-share denominator drift (Minor)

- Expected: `net_costs / gross_profit` from winning trades. Observed: uses portfolio gross P&L and returns unavailable when total gross P&L <= 0 even with winners.
- Recommendation: compute from winning-trade net P&L.
- Verification: negative total P&L with winning trades test.

### AUD-2026-12-23-32 — Drawdown recovery reason wrong (Minor)

- Expected: distinct reason for unrecovered drawdown. Observed: `no_equity_points` used because only equity emptiness is checked.
- Recommendation: add `not_recovered` reason.
- Verification: open drawdown test asserts distinct reason.

### AUD-2026-12-23-33 — Weekly return gap collapse (Minor)

- Expected: consecutive UTC weeks only. Observed: BTreeMap values windows skip missing week numbers and chain non-adjacent equity values.
- Recommendation: iterate consecutive week keys or apply explicit null gap rule.
- Verification: week 0 and week 2 fixture test.

### AUD-2026-12-23-34 — Simulation missing value rendered zero (Minor)

- Expected: null/`—` for missing positive half-years. Observed: Markdown uses `unwrap_or(0)`.
- Recommendation: render Option consistently with other null fields.
- Verification: empty stats Markdown shows dash, not zero.

### AUD-2026-12-23-35 — Simulation tolerance hardcoded (Minor)

- Expected: max distance = half bundle timeframe. Observed: constant 450 seconds regardless of timeframe.
- Recommendation: derive from `bundle.timeframe_secs`.
- Verification: 60s rejects 450s offset; 3600s accepts up to 1800s.

### AUD-2026-12-23-36 — Off-viewport marks misdrawn (Minor)

- Expected: marks outside displayed viewport are not drawn on unrelated candles. Observed: saturating subtraction maps earlier marks to offset 0; later marks index beyond slice.
- Recommendation: filter marks to viewport.
- Verification: 2-candle viewport with outside marks emits no groups for them.

### AUD-2026-12-23-37 — Review pairs reverse-time trades (Minor)

- Expected: only exits at or after entry pair. Observed: `unwrap_or(exits[0])` uses an earlier exit.
- Recommendation: skip/unmatched count when no later exit exists.
- Verification: exit bar 1/entry bar 5 test.

### AUD-2026-12-23-38 — Intrabar excursions include pre-entry extremes (Minor)

- Expected: excursions measured from entry onward. Observed: entry bar high/low included even when entry triggered intrabar.
- Recommendation: skip excursion update on intrabar entry bar.
- Verification: assert zero MFE/MAE until next bar in existing bracket test.

### AUD-2026-12-23-39 — Read-only stat tiles are buttons (Minor)

- Expected: non-actionable values are not interactive controls. Observed: both `StatTile` branches render `<button>`, display-only usages have no handler.
- Recommendation: render non-interactive container unless `onclick` exists.
- Verification: read-only tile has no button role/tab stop; actionable tile remains button.

### AUD-2026-12-23-40 — Profile tabs not URL-backed (Minor)

- Expected: tab selection survives reload, Back/Forward, and deep links. Observed: local state only; URL not updated on select; menu navigation to `#/profile` can leave stale tab state.
- Recommendation: derive active tab from route and navigate on select.
- Verification: click/reload/Back URL tests.

### AUD-2026-12-23-41 — Malformed profile blocks auth recovery (Minor)

- Expected: auth recovery works with corrupted local state. Observed: client construction loads profile before auth command match; auth logout loads profile before clearing.
- Recommendation: tolerate malformed profile in recovery mode; clear session/profile on logout.
- Verification: corrupt profile and session tests for status/login/verify/logout.

### AUD-2026-12-23-42 — Simulation mean-net label/format (Minor)

- Expected: browser matches server percentage semantics. Observed: labels say `(R)` and formatter emits decimals though server value is fractional return rendered as percent.
- Recommendation: relabel without `(R)` and use percent formatter.
- Verification: `0.01` renders `1.00%` and no `(R)`.

### AUD-2026-12-23-43 — Exposure format inconsistency (Minor)

- Expected: same field renders same format across screens. Observed: portfolio diagnostics shows `0.5`, report uses percent `50.00%`.
- Recommendation: reuse shared contract formatting or add exposure to percent formatting.
- Verification: cross-screen fixture assertion.

### AUD-2026-12-23-44 — Tab ARIA/keyboard gaps (Minor)

- Expected: each tab points to its own panel and tablists support roving focus/arrow keys. Observed: shared Tabs passes current panel id to every tab; profile panel lacks `aria-labelledby`; several ad hoc tablists lack ARIA/keyboard handling.
- Recommendation: extend shared Tabs primitive and migrate ad hoc tablists.
- Verification: keyboard/ARIA tests for each tablist.

### AUD-2026-12-23-45 — Remote shell interpolation of descriptor values (Minor)

- Expected: descriptor values cannot alter remote command syntax. Observed: paths/hosts interpolated into single-quoted remote commands; validator allows quotes/metacharacters.
- Recommendation: restrict safe charset and pass values positionally.
- Verification: quote/semicolon fixtures rejected or passed literally.

### AUD-2026-12-23-46 — Undocumented doc-length overrides (Minor)

- Expected: architecture docs respect 170-line cap or recorded exception. Observed: checker hardcodes 230/330 limits for http-api/command-surface without repository-recorded exception.
- Recommendation: split/trim docs and remove overrides, or record approved exceptions and derive caps.
- Verification: `wc -l` and synthetic 171-line test.

### AUD-2026-12-23-47 — Missing crate inventory entries (Minor)

- Expected: every workspace member discoverable from AGENTS, README, module map. Observed: `quantrule-document` absent from all three; deploy absent from module map.
- Recommendation: update inventories; consider generating from `cargo metadata` with checker.
- Verification: inventory completeness check over workspace members.

### AUD-2026-12-23-48 — Template index/registry drift (Minor)

- Expected: template index covers directory and simulation template uses current registry. Observed: index lists 6 of 10 templates; template says `2026-12-17.2` while service requires `2026-12-20.1`.
- Recommendation: fix version, index all templates, add consistency checker.
- Verification: search finds no retired version; template consistency check passes.

### AUD-2026-12-23-49 — Python guard gaps (Minor)

- Expected: no-Python invariant scans all source roots and scopes exceptions narrowly. Observed: root Compose files not scanned; whole release workflow/labels/check scripts allowlisted; data/*.py handling relies on external check.
- Recommendation: line/pattern-scoped exceptions and scan Compose/root/data.
- Verification: fixture tests for Compose Python, release Python, data .py.

### AUD-2026-12-23-50 — Shared stage cancel lacks owner check (Minor)

- Expected: only stage owner cancels shared job. Observed: membership is sufficient to cancel shared record.
- Recommendation: compare owner and return conflict like run cancel.
- Verification: beta cancel conflicts; alpha cancel succeeds.

### AUD-2026-12-23-51 — Stage lease term resets (Minor)

- Expected: stale worker term never matches new incarnation. Observed: lease term lives only on deleted row and restarts at 0/1.
- Recommendation: persist lease epoch tombstone and claim above prior maximum.
- Verification: old term rejected after delete/recreate/claim.

### AUD-2026-12-23-52 — Nested pool acquisition stall (Minor)

- Expected: guard-scoped checks use the guard connection. Observed: ladder cache miss holds transaction connection then acquires second pool connection; 8 concurrent requests can pin pool and wait until acquire timeout.
- Recommendation: execute checks on transaction connection; avoid connection-pinned guards.
- Verification: small-pool concurrent cache-miss test completes without timeout.

### AUD-2026-12-23-53 — Email cap race (Minor)

- Expected: at most 10 distinct subject emails/hour per user/kind. Observed: count and claim are separate operations.
- Recommendation: atomic claim with cap in one transaction/lock.
- Verification: 11 concurrent subjects yield 10 accepted, 1 rate-limited.

### AUD-2026-12-23-54 — Predictable temp directories (Minor)

- Expected: local user cannot predict/pre-create staging path. Observed: name uses pid+counter without retry; data upload already uses randomized suffix.
- Recommendation: random suffix with bounded retry or service-private temp root.
- Verification: pre-created predicted path does not block helper.

### AUD-2026-12-23-55 — Queue envelope drift (Minor)

- Expected: published messages decode under advertised `quantrule.queue/v1`. Observed: producers publish flat objects without `v`, `type`, or `payload`.
- Recommendation: shared envelope builder/decoder and tests, or correct the advertised contract.
- Verification: all producer messages decode with documented envelope.

### AUD-2026-12-23-56 — Registry metadata drift (Info)

- Expected: contract README and registry checker agree on diagnostic claims and ownership. Observed: eight diagnostic indicators carry descriptive claims while README says `none`; checker enforces only events; five indicator event references are cross-owner.
- Recommendation: clarify documentation and ownership references; add checker validation.
- Verification: registry checker plus ownership assertion.

### AUD-2026-12-23-57 — GUI reference drift (Info)

- Expected: manual selectors and behavior match client. Observed: manual lists non-existent `profile-*` test ids and says profile switcher opens account hub; switcher only changes profile.
- Recommendation: correct manual or add promised test ids.
- Verification: manual checker and selector grep.

### AUD-2026-12-23-58 — Missing `route.not_found` contract error (Info)

- Expected: contract error registry equals reachable error codes. Observed: 51 `ErrorCode` variants, 50 in `client-surface.json`; `route.not_found` missing and check passes.
- Recommendation: add code and assert full enum parity.
- Verification: contract check reports 51 and generated client includes it.

### AUD-2026-12-23-59 — Simulation library contract drift (Info)

- Expected: library and service validation/documentation align. Observed: duplicate-bar comment says first while BTreeMap keeps last; side/ATR criteria only validated in service; meta accepts zero horizon.
- Recommendation: align library validation and doc with service/risk schema.
- Verification: direct library invalid-input tests.

### AUD-2026-12-23-60 — Gateway strips PDF document identity headers (Major)

- Expected: PDF responses forwarded by the gateway retain the document schema, renderer version, and SHA-256 headers required by both clients.
- Observed live: upstream evidence route inserts the headers, but gateway `proxy_response` allows only `content-type`, `etag`, `last-modified`, `cache-control`, and `content-disposition`. Raw gateway response omits all three identity headers; `run export --format pdf --out ...` fails with `the response has no document schema`. The browser verifier requires the same headers.
- Options: A) add the three `x-quantrule-document-*` headers to the gateway response allowlist and test them; B) replace the fixed list with an explicitly reviewed safe-header policy for document responses.
- Recommended: A.
- Verification: raw gateway `/runs/{id}/report.pdf` returns all three headers and computed digest matches bytes; CLI PDF export and browser verified download pass; add gateway proxy regression test.

### AUD-2026-12-23-61 — Full-run expected digests differ from current reference output (Major)

- Expected: current workflow reference values match the frozen reference runs; the workflow explicitly states a differing value is a finding.
- Observed: `full-run.md` expects v4 `sha256:7b52e4c9…` and v5 `sha256:f018e7df…`; live parity produced v4 `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5` and v5 `sha256:6fa5c2853df13e9b3aa6618868bffecebec020f2835db9b14612ffa695a9645c`. The `verify-mini` data version matches expected `sha256:83640c89…`, and each replica pair matched exactly.
- Options: A) confirm intended inputs/version and update the recorded reference with a documented reason; B) if the change is unintended, locate and fix the determinism/model/strategy drift and restore the prior digest.
- Recommended: investigate first; use A only after human confirmation that the new output is intended.
- Verification: documented expected digest equals a fresh two-run parity result and provenance is recorded.

### AUD-2026-12-23-62 — Live accounts browser E2E races an old email code (Major)

- Expected: the live accounts browser suite passes after the documented seed step, including on a Mailpit inbox that already contains messages.
- Observed: `codeFor` immediately returns the first existing message for the recipient instead of waiting for the message triggered by the current request. After seeding, Alice already has a message; the browser submitted the old code and `/auth/verify` returned 401. The first case failed and the serial second case did not run. With the mailbox cleared and each case run alone, both browser isolation and email preview/send passed.
- Options: A) snapshot message IDs before requesting and wait for a new message, then read its code; B) clear the mailbox per test or generate unique test addresses (avoid deleting user mail).
- Recommended: A.
- Verification: run the complete `accounts-live.e2e.ts` suite twice against a seeded, non-empty mailbox; both cases pass each time.

## 7. Unexamined areas and limitations

- Static analysis and existing tests were used; no audit-specific regression tests or fixes were added.
- No live multi-host, HA lab, stateful, observability, DR, Windows, or macOS execution was run.
- The local E2E uses the local image built from the frozen tree; it does not verify a published GHCR digest or release tag.
- Full-year/large-data capacity cells and the 2018–2022 simulation bundle were not run unless recorded in the E2E report.
- Findings are fresh and were not compared with or deduplicated against historical audit records by instruction.

## 8. Verification summary

- Repro logs: evidence `02-audit/static-repros.txt`, `02-audit/deploy-repros.txt`.
- Full gate: evidence `01-gate/gate.log`.
- E2E results and limitations: `docs/reports/2026-12-23/e2e-verification.md` and evidence `03-e2e/`.
- Evidence manifest: `manifest.sha256`, SHA-256 `4bcc80e1b647b5ce97024c3eb970af5793d677db6123ec7589d22dfbc69bc4d6`, 175 files verified.
- Post-record governance check: `governance check ok`.
