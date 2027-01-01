# Fresh Whole-Project Audit Remediation Plan — 2027-01-01

- Date: 2027-01-01 (UTC)
- Status: In Progress
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) + [Execution Plan Workflow](../../workflows/execution-plan.md)
- Audit: [whole-project-audit.md](../../audits/2027-01-01/whole-project-audit.md)
- AI log: `docs/ai-transparency-log/2027-01-01/fresh-whole-project-audit-remediation.md`
- Claim type: Behaviour Claim

## 1. Intent

Turn the 26 confirmed findings of the 2027-01-01 fresh whole-project audit into
an ordered, reviewable remediation plan. The intended outcome is a tree where
the model no longer publishes or omits values contrary to its contracts, every
client reaches the same use cases and prints the same numbers, long-running
routes and large supported datasets behave as documented, deployment/DR tooling
has correct scoping and verification, and the regression guards prevent the same
contract drift from recurring. Affected users are operators, Quant researchers,
engineers, and release/DR operators using the shell, browser, and deployment
tools.

## 2. Current state

- Baseline: `main` commit `c0346d85`, worktree on branch
  `docs/audit-whole-project-2027-01-01`; implementation is in the working tree
  with no commits, pushes, issues, or pull requests created.
- The draft audit was published by the Planner with every finding verified
  against current code; no finding is marked stale or duplicate. WP-01 through
  WP-12 are implemented locally with regression tests and docs; WP-01 was
  completed after the human approved the `2027-01-07` model edition and freeze
  exception.
- Baseline verification recorded in the audit: `cargo fmt --all -- --check`,
  `cargo run -p quantrule-governance -- check --all`, `bash
  tools/tooling-checks.sh`, and `bash tools/gate.sh` all pass. The findings are
  contract, capacity, model-semantics, client, and operational gaps not covered
  by that green baseline.
- The model corrections are frozen as `model:price-core@2027-01-07` / registry
  `2027-01-07.1` under the human-approved future-dated freeze exception
  [`docs/governance/2027-01-01/fresh-whole-project-audit-model-freeze-approval.md`](../../governance/2027-01-01/fresh-whole-project-audit-model-freeze-approval.md);
  all earlier editions and registry revisions remain historical.

## 3. Scope

### Included

- All 26 audit findings `AUD-2027-01-01-01` through `AUD-2027-01-01-26`:
  model null/event semantics, gateway deadlines, capacity/inspection limits,
  change-scope classification, browser discovery and formatting, documentation
  consistency, gateway readiness/soak, scratch DR, queue bootstrap,
  object-archive restore, and runtime configuration allowlist.
- Regression tests or documented fail-before evidence for every fix.
- Required contract, README, manual, registry, and changelog updates.
- Quant Researcher / Quant Developer / Quant Validator records for model
  behavior changes.
- Traceability: issue/sub-issue, PR, verification rows, board status, and final
  cleanup records.

### Excluded

- Any issue or PR numbered in advance: no GitHub issue numbers are invented;
  Planner opens proposed issues after this plan is approved.
- New product features, arbitrary refactors, dependency additions, schema
  migrations, release tags, deployments, or destructive Git operations.
- Re-auditing old audit documents or rewriting historical records.
- Production HA/real-lab certification; DR tooling verification beyond local
  tests and the existing lab harness limitations stated in the audit.

## 4. Assumptions and uncertainty

- Each audit finding still reproduces on `c0346d85`; the Planner re-verified the
  code paths while publishing the audit and found no stale or duplicate finding.
- Model fixes change observable output; the human must authorize a new frozen
  model edition/date and registry revision (or record a decision otherwise)
  before implementation. A new model edition also requires deliberate golden
  fixture updates and Quant Validator reproduction.
- The streaming analysis/chart fix may need a measurement on a full-year fixture;
  if projection is insufficient, option B (compact artifact) changes a model
  bundle contract and needs a separate decision.
- Browser navigation requires one route-target design; the plan recommends
  extending binding metadata, but the exact generated-contract field names need
  design review during WP-06.
- Live scratch DR, lab, composed, and HA verification are unavailable in the
  fast tier; they remain required where the plan names them and must be recorded
  as unverified if not run.
- No new external dependency is assumed. If a fix appears to need one, stop for
  approval.

## 5. Decisions

All decisions below were approved with the plan; their implementation states
are recorded here.

| Decision | Selected option and consequence | Approval state |
|---|---|---|
| Model correctness (AUD-07, AUD-08) | Correct `chaikin_oscillator` via shared `money_flow` null semantics (option B) and evaluate latest confirmed high and low separately with a documented same-bar tie rule (option A); requires Quant roles and a new frozen model edition/registry revision; same-bar tie is documented as bearish high rejection precedence | Approved; implemented and frozen as `model:price-core@2027-01-07` / registry `2027-01-07.1` |
| Gateway deadlines (AUD-01) | Add compute/render GET routes to the long-route matcher with route tests; follow with shared route/deadline table as a guard | Approved; implemented |
| Capacity (AUD-02, AUD-03) | Raise event inspection to `EXTENDED_SERIES`; stream/project `model/readings.csv` for analysis/charts instead of buffering the exhaustive CSV | Approved; implemented with option A |
| Change-scope gate (AUD-09) | Update the classifier/test/docs to the current model contract path and add a drift guard | Approved; implemented; current path now follows the `2027-01-07` edition |
| Browser discovery (AUD-10, 11, 12, 14) | Add tab/record route targets to browser bindings, use them from palette and Help intentions, read overview baseline query, fix strategy notice | Approved; implemented |
| Presentation parity (AUD-13, 15) | Share one metric-format contract across browser and shell; apply the generated `history list` default 50 to the shell dataset branch | Approved; implemented |
| Docs consistency (AUD-04, 16, 17, 18) | Correct deadlines, manual labels, `strategy.json` requirement, and qualification fixture index | Approved; implemented |
| Gateway readiness and soak (AUD-22, 23) | Probe backtest worker in `/ready`, set its URL in deployment env, sample `/ready` for soak queue depth | Approved; implemented |
| Scratch DR (AUD-19, 20, 26) | Parameterize a scratch-bucket MinIO policy, mirror the in-place clean-restore queue rule, wait for `/ready` before startup/queue/digest measurement | Approved; implemented |
| Queue bootstrap and object archive (AUD-21, 25) | Resolve queue bootstrap from the local rendered secret when the descriptor remote path is absent; make `--restore` derive archive-to-scratch defaults and reject same-bucket restore | Approved; implemented |
| Runtime allowlist (AUD-24) | Add compute-limit variables to `KNOWN_VARIABLES` and document them | Approved; implemented |

## 6. Acceptance criteria

1. Every finding row in the audit has a merged fix or a human-recorded
   `Won't fix` with a dated reason; every Critical/Major verification row is
   `Pass` with evidence.
2. Each model fix has causality, determinism, golden/row, and edge-case tests;
   the new model edition passes Quant Validator reproduction and the audit's
   model contracts/registry are updated.
3. Gateway route tests prove the long deadline for every compute/render GET;
   large-dataset event inspection and large-run streaming analysis/charts pass
   their regression tests.
4. Browser palette, Help intentions, overview baseline action, formatting, and
   strategy notice behave as specified in Playwright/unit tests; shell and
   browser metric strings match.
5. Deployment/tooling fixes have script or Rust tests where practical; any
   live-lab verification is recorded with its exact tier and result.
6. `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`, `cargo doc --no-deps` with warnings denied,
   `qr-governance check --all`, and `tools/gate.sh` pass with no test weakened,
   skipped, or removed.
7. Changelog, manual/README/contract docs, AI transparency records, issues/PRs,
   and worktree/branch cleanup are complete; the audit findings move from
   `Planned` to `Fixed` after merge and `Verified` after independent closure
   verification.

## 7. Work breakdown

Ordered work packages; each WP is one coherent issue scope and is implemented
only after plan approval. No two implementers write the same files at once.

| WP | Scope and findings | Roles | Paths | Depends on |
|---|---|---|---|---|
| WP-01 | Model null/event correctness: AUD-07 (`chaikin_oscillator` zero-range null policy), AUD-08 (`confirmed_pivot_rejection` latest high/low per kind with tie rule) | Quant Researcher (contract/tie rule), Quant Developer (implementation/tests/goldens), Quant Validator (reproduction) | `crates/quantrule-model/src/readings/extended/oscillators.rs`, `domain_extra.rs`, `events/extended/domain_events.rs`, model tests/fixtures, `docs/registry/indicators.json`, `validation.json`, `contracts.json`, model contract/registry docs | Human approves model edition date/freeze exception |
| WP-02 | Gateway compute GET deadlines and shell/deadline docs alignment: AUD-01, AUD-04 | Implementation, Test Engineer, Code Reviewer | `crates/quantrule-gateway/src/server/proxy/mod.rs`, gateway tests, `crates/quantrule-shell/src/client.rs`, `docs/architecture/http-api.md`, `docs/architecture/client.md`, `docs/manual/08-operations.md` | — |
| WP-03 | PDF response framing and shell profile state hardening: AUD-05, AUD-06 | Implementation, Security Reviewer, Test Engineer | `crates/quantrule-gateway/src/server/http.rs`, gateway PDF test, `crates/quantrule-shell/src/profile.rs`, shell auth-store helper/tests, `docs/architecture/http-api.md` if option B | — |
| WP-04 | Capacity and inspection limits: AUD-02 (`EXTENDED_SERIES` event inspection), AUD-03 (streaming/projected analysis and chart reads) | Implementation, Test Engineer, Code Reviewer | `crates/quantrule-model-service/src/routes/events.rs`, tests; `crates/quantrule-evidence-service/src/routes/runs/artifact.rs`, `analysis.rs`, `charts.rs`, tests; capacity docs/manual | — |
| WP-05 | Change-scope gate and model contract test target: AUD-09 | Implementation, Test Engineer | `crates/quantrule-governance/src/gate.rs`, `crates/quantrule-model/tests/session_scope_events.rs`, `docs/workflows/change-scope.md` | — |
| WP-06 | Browser navigation/discovery and stage text: AUD-10, AUD-11, AUD-12, AUD-14 | Implementation, Test Engineer, Code Reviewer | `apps/web/src/lib/CommandPalette.svelte`, `HelpPanel.svelte`, `OverviewPanel.svelte`, `ResearchPanel.svelte`, `StrategyStagePanel.svelte`, `screens.ts`/route helpers, e2e/unit tests, generated contract if binding metadata changes | — |
| WP-07 | Cross-client presentation and history parity: AUD-13 (metric formatting), AUD-15 (history dataset limit default) | Implementation, Test Engineer | `apps/web/src/lib/dashboard.ts`, `format.ts`, `history.ts`, `crates/quantrule-shell/src/output/run.rs`, `command/dispatch/history.rs`, tests, `docs/design.md` if a display exception is approved | — |
| WP-08 | Documentation consistency: AUD-16, AUD-17, AUD-18 (and AUD-04 if not folded into WP-02) | Implementation, Code Reviewer | `docs/manual/*.md`, `config/defaults/README.md`, `config/README.md`, `config/qualification/README.md` | — |
| WP-09 | Gateway readiness and soak queue depth: AUD-22, AUD-23 | Implementation, Test Engineer, Release/Operations Reviewer | `crates/quantrule-gateway/src/server/probe.rs`, `server/mod.rs`, `bin/qr_gateway.rs`, tests, `compose.yaml`, deploy renderers, `tools/soak.sh`, `docs/architecture/deployment.md` | — |
| WP-10 | Scratch DR policy, clean-restore queue row, and readiness gate: AUD-19, AUD-20, AUD-26 | Implementation, Test Engineer, Release/Operations Reviewer | `deploy/v3/dr/scratch.sh`, `deploy/v3/dr/compose.scratch.yaml`, `deploy/v3/dr/digest.sh`, `crates/quantrule-deploy/src/render/minio.rs`, DR scripts/tests, backup/restore docs | — |
| WP-11 | Queue bootstrap local secret resolution and object-archive restore direction: AUD-21, AUD-25 | Implementation, Test Engineer, Release/Operations Reviewer | `tools/stateful.sh`, `tools/queue-rebuild.sh`, `deploy/v3/lab.sh`, `tools/object-archive.sh`, tooling tests/README/docs | — |
| WP-12 | Runtime compute-limit allowlist: AUD-24 | Implementation, Test Engineer | `crates/quantrule-runtime/src/config/variables.rs`, model-service/strategy-service state/tests, deployment docs | — |

### Quant route for WP-01

1. Quant Researcher fixes the expected contract semantics and the same-bar
   precedence for `confirmed_pivot_rejection`; records the hypothesis/protocol
   boundary as a correctness correction, not a new edge claim.
2. Quant Developer implements both fixes and tests; regenerates only the
   deliberately affected model goldens/fixtures and records why.
3. Quant Validator independently reproduces the new edition, checks causality
   and determinism, and records the validation verdict.
4. Human approves the model edition date/registry revision and any
   future-dated freeze exception before the model PR merges.

## 8. Verification

- Each WP runs its focused tests and `cargo fmt --all -- --check`; the full gate
  `bash tools/gate.sh` runs after the final combined change. Use the worktree's
  own `target/gate`; do not share a Cargo target directory.
- Add fail-before regression tests for every finding where practical; where a
  fail-before test is impossible (for example live-lab-only DR behavior), the PR
  records the reason and the closest script/unit/harness evidence.
- The verification table below is the reviewer checklist. `Observed`, `Status`,
  `Reviewer`, and `Date` are filled during execution and review; every row must
  be `Pass` or a human-recorded `Accepted risk` before the plan is `Verified`.
- Limitations: composed, multi-host, and HA live tiers are opt-in and require a
  running stack/lab; if not executed, their rows remain `Blocked`/not run and
  the plan cannot claim `Verified` until the human records the accepted
  limitation or the tier is run.

## 9. Risks and recovery

- **Model behavior change:** the new edition alters published readings/events;
  old frozen artifacts remain historical and are not rewritten. Roll back by
  reverting the model PR and its edition records; do not edit historical tags or
  released artifacts.
- **Golden fixture churn:** only fixtures whose input includes the corrected
  boundary should change; a broad golden diff is a stop condition.
- **Capacity fix memory/latency:** streaming must keep bounded memory and verify
  the full artifact hash; if projection cannot produce the same benchmark
  output, stop and choose the compact-artifact route separately.
- **Browser routing changes:** a new tab/record route shape can alter deep links;
  keep existing hashes working and cover backward-compatible routes in tests.
- **DR/deployment scripts:** no live destructive operation is run without the
  explicit abort/confirmation contract; changes to scratch DR must not touch the
  live project or archive target. Roll back scripts via Git; no data migration.
- **Verification gap:** no test weakening or skipped test is acceptable; if a
  required lab tier is unavailable, record the gap rather than claiming closure.

## 10. Stop conditions

Stop and request human direction when:

- the model edition date/registry revision or future-dated freeze exception is
  not approved;
- a model fix changes an event/reading beyond the audit's stated contract
  correction, or requires a new claim/model contract decision;
- an implementation needs a new dependency, schema migration, architecture
  change, or broader refactor;
- a verification row fails and the fix changes the approved scope;
- a live-lab/deployment check cannot be run and the human has not accepted the
  limitation;
- issue numbers, board items, PRs, merges, tags, or cleanup permissions are
  missing or conflict with the Git approval gates;
- worktree cleanup is blocked by local data or containers and cannot be
  preserved safely.

## Traceability

No issue numbers are invented; the Planner opens the proposed issues only after
the human approves this plan. PR values remain `pending` until opened.

| Finding | Severity | WP | Proposed issue | PR | Verification |
|---|---|---|---|---|---|
| AUD-2027-01-01-07 | Critical | WP-01 | Fix Chaikin zero-range and pivot rejection semantics | pending | V01, V03 |
| AUD-2027-01-01-08 | Critical | WP-01 | Fix Chaikin zero-range and pivot rejection semantics | pending | V02, V03 |
| AUD-2027-01-01-01 | Major | WP-02 | Gateway compute GET deadlines and shell documentation | pending | V04 |
| AUD-2027-01-01-04 | Minor | WP-02 | Gateway compute GET deadlines and shell documentation | pending | V14, V04 |
| AUD-2027-01-01-05 | Minor | WP-03 | PDF framing and shell profile hardening | pending | V05 |
| AUD-2027-01-01-06 | Minor | WP-03 | PDF framing and shell profile hardening | pending | V06 |
| AUD-2027-01-01-02 | Major | WP-04 | Capacity limits for event inspection and analysis reads | pending | V07 |
| AUD-2027-01-01-03 | Major | WP-04 | Capacity limits for event inspection and analysis reads | pending | V08 |
| AUD-2027-01-01-09 | Major | WP-05 | Gate scope and current model contract test | pending | V09 |
| AUD-2027-01-01-10 | Major | WP-06 | Browser navigation, discovery, and stage text | pending | V10 |
| AUD-2027-01-01-11 | Minor | WP-06 | Browser navigation, discovery, and stage text | pending | V11 |
| AUD-2027-01-01-12 | Minor | WP-06 | Browser navigation, discovery, and stage text | pending | V11 |
| AUD-2027-01-01-14 | Minor | WP-06 | Browser navigation, discovery, and stage text | pending | V12 |
| AUD-2027-01-01-13 | Major | WP-07 | Cross-client metric formatting and history parity | pending | V13 |
| AUD-2027-01-01-15 | Minor | WP-07 | Cross-client metric formatting and history parity | pending | V13 |
| AUD-2027-01-01-16 | Minor | WP-08 | Manual and config documentation corrections | pending | V14 |
| AUD-2027-01-01-17 | Minor | WP-08 | Manual and config documentation corrections | pending | V14 |
| AUD-2027-01-01-18 | Minor | WP-08 | Manual and config documentation corrections | pending | V14 |
| AUD-2027-01-01-22 | Major | WP-09 | Gateway readiness and soak queue depth | pending | V16 |
| AUD-2027-01-01-23 | Major | WP-09 | Gateway readiness and soak queue depth | pending | V15 |
| AUD-2027-01-01-19 | Major | WP-10 | Scratch DR policy, clean restore, and readiness | pending | V17 |
| AUD-2027-01-01-20 | Major | WP-10 | Scratch DR policy, clean restore, and readiness | pending | V18 |
| AUD-2027-01-01-26 | Major | WP-10 | Scratch DR policy, clean restore, and readiness | pending | V19 |
| AUD-2027-01-01-21 | Major | WP-11 | Queue bootstrap and object archive restore tooling | pending | V20 |
| AUD-2027-01-01-25 | Major | WP-11 | Queue bootstrap and object archive restore tooling | pending | V21 |
| AUD-2027-01-01-24 | Minor | WP-12 | Runtime compute-limit allowlist | pending | V22 |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | WP-01 AUD-2027-01-01-07 | `chaikin_oscillator` returns null at and after a zero-range bar and does not seed later EMAs | `cargo test -p quantrule-model` | New unit and row-contract tests pass; model outputs null on zero-range input | `cargo test -p quantrule-model` passed (0 failed); `oscillators.rs` unit tests cover mid-series/first-bar zero range and missing volume; `per_row_extended_indicators::chaikin_oscillator_zero_range_bars_publish_null` passed; golden column regenerated deliberately for shared AD seed semantics | Pass | sequential Quant Developer/Validator (not independent) | 2027-01-01 | Reports `None` at and after invalid bars and no NaN |
| V02 | WP-01 AUD-2027-01-01-08 | High and low confirmed pivot rejections are evaluated by kind with documented tie precedence | `cargo test -p quantrule-model` | High-then-low and low-then-high series emit the expected reading and event 171/172 | `cargo test -p quantrule-model` passed (0 failed); reading tests cover high-then-low (`-1.0`), low-then-high (`+1.0`), high same-bar tie, causality/determinism; event audit tests assert codes 171/172 and high tie precedence | Pass | sequential Quant Developer/Validator (not independent) | 2027-01-01 | Contract documents latest confirmed high/low separately and high rejection tie rule |
| V03 | WP-01 AUD-2027-01-01-07, AUD-2027-01-01-08 | New frozen model edition/registry and Quant records exist and reproduce | `cargo test -p quantrule-model`; `cargo test -p quantrule-governance`; Quant Validator record | Human-approved model edition and registry; determinism/causality/golden tests pass; Quant validation recorded | `model:price-core@2027-01-07` / registry `2027-01-07.1` approved and recorded in `model-freeze-exceptions.json`; model and governance tests passed; `check --all` returned `governance check ok`; Quant validation record at `docs/governance/2027-01-01/fresh-whole-project-audit-quant-validation.md`; golden lock digest `sha256:752a54a8…`; model-service oracle `sha256:13fc7211…` (67,624 bytes) | Pass | sequential Quant Developer/Validator (not independent) | 2027-01-01 | Fixed fixtures audited: only Chaikin and pivot-rejection readings plus 20 new 171/172 events changed |
| V04 | WP-02 AUD-2027-01-01-01, AUD-2027-01-01-04 | Long deadlines cover compute/render GET routes; shell doc deadlines match constants | `cargo test -p quantrule-gateway -p quantrule-shell`; `rg` doc stale-deadline check | Route tests assert 15-minute deadline; delayed upstream test returns 200; docs state 900 s shell and 15 s runtime separately | Gateway proxy/unit tests pass; shell tests pass; `rg` finds no stale 300 s/15 s shell deadline | Pass | sequential implementer | 2027-01-01 |  |
| V05 | WP-03 AUD-2027-01-01-05 | Public PDF responses preserve `Content-Length` and production schema over real HTTP | `cargo test -p quantrule-gateway` | Gateway TCP test asserts content-length and `quantrule.run-report-document/v1` | `cargo test -p quantrule-gateway --test evidence_proxy` passed with header and schema assertions | Pass | sequential implementer | 2027-01-01 |  |
| V06 | WP-03 AUD-2027-01-01-06 | Default-profile temp write refuses symlink targets and is exclusive | `cargo test -p quantrule-shell` | Sentinel target unchanged; valid profile stored; existing tests pass | `cargo test -p quantrule-shell` passed; symlink regression test added | Pass | sequential implementer | 2027-01-01 |  |
| V07 | WP-04 AUD-2027-01-01-02 | `inspect events` accepts datasets up to the configured 600,000-candle bound | `cargo test -p quantrule-model-service` | >100,000-row fixture returns 200 and event batch; candles/model compute still succeed | `cargo test -p quantrule-model-service --test events` passed with a 100,001-row fixture | Pass | sequential implementer | 2027-01-01 |  |
| V08 | WP-04 AUD-2027-01-01-03 | Analysis and chart routes stream/project large `model/readings.csv` without the 128 MiB buffering refusal | `cargo test -p quantrule-evidence-service`; fixture measurement | >128 MiB valid artifact returns 200 for analysis/charts with bounded memory and verified hash | `cargo test -p quantrule-evidence-service --test analysis_routes` passed (11 tests, including >128 MiB streamed fixture and no-`get` guard) | Pass | sequential implementer | 2027-01-01 |  |
| V09 | WP-05 AUD-2027-01-01-09 | Current model contract classifies full and is read by the model contract test | `cargo run --quiet -p quantrule-governance -- gate plan --files docs/model/2027-01-07/price-core.md --root .` | `mode: full`; current path included by test; governance tests pass | `mode: full`; `cargo test -p quantrule-model --test session_scope_events` passed; governance tests passed; classifier and test follow the current `2027-01-07` contract path | Pass | sequential implementer | 2027-01-01 |  |
| V10 | WP-06 AUD-2027-01-01-10 | Palette reaches tab/record controls for `stage run model`, `profile list`, `run status` | `cd apps/web && bunx playwright test` | Target tab/record visible and bound test id focused; existing palette e2e passes | `bunx playwright test e2e/palette.e2e.ts` passed in Chromium and Firefox | Pass | sequential implementer | 2027-01-01 |  |
| V11 | WP-06 AUD-2027-01-01-11, AUD-2027-01-01-12 | Overview baseline Open shows baseline detail; Help intentions open the command's owning screen | `cd apps/web && bunx playwright test` | Baseline detail shows selected id; Inspect and Diagnostics stage table reachable from Help | `bunx playwright test e2e/overview.e2e.ts e2e/help.e2e.ts` passed in Chromium and Firefox | Pass | sequential implementer | 2027-01-01 |  |
| V12 | WP-06 AUD-2027-01-01-14 | Strategy stage notice names the frozen model artifact | `cd apps/web && bun run check && bun test` | Notice matches form/command; web tests pass | `bun run check` clean; strategy-stage e2e passed with notice assertions | Pass | sequential implementer | 2027-01-01 |  |
| V13 | WP-07 AUD-2027-01-01-13, AUD-2027-01-01-15 | Browser and shell format metrics identically; shell dataset history default is 50 | `cd apps/web && bun test`; `cargo test -p quantrule-shell` | Cross-client formatting fixtures match; >50 dataset shell test prints 50 rows | Dashboard and history unit tests passed; shell unit/integration tests passed; shared metric-format fixture passes both clients | Pass | sequential implementer | 2027-01-01 |  |
| V14 | WP-08 AUD-2027-01-01-04, AUD-2027-01-01-16, AUD-2027-01-01-17, AUD-2027-01-01-18 | Manual, defaults, and qualification docs match current contracts | `cargo run --quiet -p quantrule-governance -- check --all` | No stale manual labels or false strategy/fixture statements; links and manual checkers pass | `cargo run --quiet -p quantrule-governance -- check --all` returned `governance check ok` | Pass | sequential implementer | 2027-01-01 |  |
| V15 | WP-09 AUD-2027-01-01-23 | Gateway `/ready` probes backtest and reports its state, workers, and queue depth | `cargo test -p quantrule-gateway`; compose config check | Unreachable backtest returns 503 and healthy backtest appears with metrics; env configured | Gateway readiness tests passed with healthy and unreachable backtest; Compose env/dependency added; render goldens updated; tooling compose check passed | Pass | sequential implementer | 2027-01-01 |  |
| V16 | WP-09 AUD-2027-01-01-22 | Soak samples readiness queue depth and fails on non-zero depth | soak script fixture test | Fixture `/ready` queue_depth>0 is recorded and fails; `/health` used only for liveness | `cargo test -p quantrule-governance --test soak_tool` passed including `/ready` queue-depth fixture | Pass | sequential implementer | 2027-01-01 |  |
| V17 | WP-10 AUD-2027-01-01-19 | Scratch DR policy allows `qr_app` access to the scratch bucket | `cargo test -p quantrule-deploy`; scratch harness/preview | Policy resources name `quantrule-dr-<drill>`; object put/get succeeds | MinIO policy parameterization test and scratch prepare policy test passed; scratch policy mounted for `qr_app` | Pass | sequential implementer | 2027-01-01 | Live object put/get not run |
| V18 | WP-10 AUD-2027-01-01-20 | Clean scratch restore records `queue=Measured` with zero rearm basis | scratch DR harness/test | Clean restore reports Measured and exits 0 when other rows pass; pending case still parses counts | `cargo test -p quantrule-deploy --test dr_tool` passed clean and pending queue fixture tests | Pass | sequential implementer | 2027-01-01 |  |
| V19 | WP-10 AUD-2027-01-01-26 | Scratch startup waits for `/ready` before startup timing, queue logs, and digest | `bash -n deploy/v3/dr/scratch.sh`; scratch harness/test | Delayed upstream readiness is awaited; startup and queue measurements occur only after readiness | `dr_tool` readiness test passed; `bash -n` passed | Pass | sequential implementer | 2027-01-01 |  |
| V20 | WP-11 AUD-2027-01-01-21 | Queue bootstrap reads local rendered secret when descriptor path is remote | shell/tooling harness; `bash -n tools/stateful.sh` | Works with lab descriptor without local `/etc/quantrule/secrets/queue_url`; override preserved | `stateful_tool` local-secret and override tests passed; `bash -n` passed | Pass | sequential implementer | 2027-01-01 |  |
| V21 | WP-11 AUD-2027-01-01-25 | `--restore` defaults archive-to-scratch and rejects same-bucket direction | tooling test/preview | Preview shows source archive bucket and fresh target; same-bucket refused; evidence mode restore | `object_archive` preview, same-bucket, and live-fixture restore tests passed | Pass | sequential implementer | 2027-01-01 |  |
| V22 | WP-12 AUD-2027-01-01-24 | Compute-limit variables are known and documented | `cargo test -p quantrule-runtime`; service startup test | No unknown-variable warning; configured limit observed | Runtime variable tests passed; deployment contract documents both limits | Pass | sequential implementer | 2027-01-01 |  |
| V23 | WP-01 through WP-12 | Final combined change passes full gate and checkers | `bash tools/gate.sh`; `cargo run --quiet -p quantrule-governance -- check --all` | `gate passed: full` and `governance check ok`; no weakened/skipped tests | `bash tools/gate.sh` -> `gate passed: full` (fmt, clippy, rustdoc, 5,390 Rust tests passed with 0 failed and 70 ignored, 400 Bun tests passed, build, `governance check ok`, tooling checks) | Pass | sequential implementer | 2027-01-01 | Final combined tree includes WP-01 model corrections |
| V24 | Closure: documentation and records | Changelog and AI transparency records updated for the work | `git diff`; `CHANGELOG.md`; `docs/ai-transparency-log/2027-01-01/fresh-whole-project-audit-remediation.md` | Meaningful changes recorded; logs complete; no unrelated changes | Changelog records the `2027-01-07` model corrections and the engineering fixes; AI log records the WP-01 sequential role passes, intentional fixture updates, and verification evidence; Quant validation record exists | Pass | sequential implementer | 2027-01-01 | Findings remain `Planned` until commit/PR/merge and independent closure |
| V25 | Closure: issues, PRs, board, and plan status | Proposed issues/PRs and board states match the approved work packages | GitHub project/PR links; plan status | Issues/PRs created with claim type; board moves In Progress to In Review to Done; plan status In Review then Verified after acceptance | No issue numbers, PRs, or board changes authorized or created; plan remains In Progress | Pending |  |  |  |
| V26 | Closure: worktree and branches | Task worktree and local/remote branches removed after merge and verification | `git worktree list`; `git branch -a`; `qr-governance worktree check` | Worktree and task branches absent; board Done item retained; cleanup recorded | Worktree remains; no merge or cleanup authorization | Pending |  |  |  |
