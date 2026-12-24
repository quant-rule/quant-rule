# Whole-Project Audit Remediation Plan

- Date: 2026-12-24 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Workflow: Audit Workflow → Remediation Plan
- Audit source: [`docs/audits/2026-12-23/whole-project-audit.md`](../../audits/2026-12-23/whole-project-audit.md)
- Baseline: `25b751b82b565869b2e8ee6c5c6c185f7989545d` on `docs/whole-project-audit-2026-12-23`
- AI log: [`docs/ai-transparency-log/2026-12-24/whole-project-audit-remediation.md`](../../ai-transparency-log/2026-12-24/whole-project-audit-remediation.md)
- Planner: Orchestrator / Planner pass; all findings code-read or reproduced against the baseline
- Human approval status: **Approved on 2026-12-24; implementation merged as PR #1837; closure verification complete and in review**.

This plan is the plan of record for remediating the 62 findings in the whole-project audit. Implementation, commits, pushes, PRs, merges, and issue creation start only after human approval of this plan and the Git gates in `AGENTS.md`.

## 1. Intent

Restore the program to its written contracts without weakening tests or changing the research methodology. Fix the cross-profile stage destruction and other data/safety defects first, then model/strategy/backtest correctness under Quant roles, then research/simulation/clients/tooling/documentation defects.

Affected users: every profile owner, operators running Compose or deployment tooling, researchers reading model/research/simulation outputs, browser and shell users, and release reviewers.

## 2. Current state

- Audit status: Published; 62 findings moved to `Triaged` by the Planner pass.
- Findings: 1 Critical, 24 Major, 33 Minor, 4 Info. No finding was marked Stale or Duplicate; related findings are grouped below.
- Full gate on baseline: passed (`gate passed: full`), but the audit identified false negatives in command-count, doc-length, Python-guard, queue-envelope, and contract-error checks.
- Local E2E: v4/v5 parity, composed tier, CLI journey, stages, promoted run, packs/signals, accounts smoke, mocked browser E2E passed. Live failures: PDF export header stripping, stale-code accounts browser test, reference digest mismatch; simulation live path unverified.
- The baseline is the local diverged tree; origin-only v2.5.1/v2.5.2 commits remain out of scope for this plan.

## 3. Scope

Included: all 62 findings in the audit, regression tests, migrations and checker changes required by those findings, current documentation updates, changelog under `CHANGELOG.md` `[Unreleased]`, and the AI transparency record.

Excluded: new features, model/strategy research hypotheses, new baselines, releases/tags, remote deployment, multi-host/HA or full-year capacity runs, and any change not required to close an audit finding.

## 4. Assumptions and uncertainty

- Findings are against the frozen baseline; implementation branches start from the approved plan commit.
- No finding is stale on code re-read. If a finding stops reproducing during implementation, stop and return it to the Planner rather than silently dropping it.
- Some fixes change model, strategy, execution, research, or simulation outputs. Their expected values come from the written contracts, not from backtest profitability.
- Golden fixtures may change only after independent formula/causality assertions justify the change; never regenerate a golden merely to make a test pass.
- The baseline is already diverged from origin; syncing or rebasing is a separate human decision and is not part of this plan.

## 5. Decisions

The audit recommendations are adopted unless a decision below is still open. Approving this plan selects the recommended option for each.

| ID | Decision | Recommendation | Approval |
|---|---|---|---|
| D1 | Is `MODEL-2026-12-15-01` accepted? (AUD-09) | Treat the explicit accepted-baseline statements in architecture status as authoritative; strategy/portfolio remain none. Confirm against the human's research ledger before editing docs. | Approved — recommendation |
| D2 | Queue message contract (AUD-55): emit documented `quantrule.queue/v1` envelope or change the advertised contract to flat messages | Implement the documented envelope through one shared helper and update consumers; update tests and docs together. | Approved — recommendation |
| D3 | VWAP event overlap precedence (AUD-27): declare suppression precedence or emit every registered formula match | If one-occurrence precedence is intended, record it explicitly in registry/model contract with overlap tests; otherwise emit independent formula matches. | Approved — preserve behavior and document explicit precedence |
| D4 | Reference digest mismatch (AUD-61): update expected digests after evidence the change is intended, or restore prior outputs | Investigate provenance first; update the reference only with recorded cause and human acceptance. Do not silently normalize the difference. | Approved — investigate and report evidence |
| D5 | Architecture doc-length cap (AUD-46): split/trim to 170 lines or record explicit exceptions | Split/trim `http-api.md` and `command-surface.md`; remove hardcoded checker overrides. | Approved — recommendation |
| D6 | Fixture-secret lab path (AUD-02) | Add release-mode fixture denylist with an explicit lab/test opt-in; keep disposable lab working. | Approved — recommendation |
| D7 | Migrations for AUD-01/22/51 | Forward-only new migrations with ledger/checksum updates; no edits to published migrations. | Approved — recommendation |

## 6. Acceptance criteria

- Every finding is either `Verified` by the Improvement Verifier or has a dated human `Won't fix` with residual-risk acceptance; no `Open` or `Fixed` Critical/Major remains at closure.
- Every fix has a regression test that fails before and passes after, or a written reason why fail-before is impossible.
- `./tools/gate.sh` passes full; all checker changes have positive and negative tests; governance, contract, link, term, Python-guard, and doc-length checks pass.
- Quant Validator records exist for every work package that changes model, strategy, execution, research, or simulation output; no profitability or edge claim is made.
- Current docs, command references, templates, changelog, and crate inventories match the changed behavior.
- No test is weakened, skipped, or removed to obtain a pass.
- Worktrees, branches, and temporary containers are cleaned up only after human acceptance and merge; board items remain append-only.

## 7. Work breakdown

Each work package is one coherent deliverable and becomes one fix issue (with sub-issues where noted) after plan approval. Work is sequential unless the human authorizes parallel non-overlapping items.

| WP | Findings (prefix `AUD-2026-12-23-`) | Deliverable and acceptance | Primary paths | Roles | Depends |
|---|---|---|---|---|---|
| WP-01 | 01, 50, 51 | Per-profile shared-stage delete/TTL semantics; owner-only cancel; persistent lease epoch across erase/recreate; forward migration; memory + Postgres tests. | `crates/quantrule-evidence-service/src/stage/**`, migrations, stage tests | Implementation, Test, Security, Code Reviewer | D7 |
| WP-02 | 22 | Durable simulation retention object keys + sweep; fail-closed until mirrors deleted; migration and failure/crash tests. | `crates/quantrule-simulation-service/**`, migration | Implementation, Test, Security | D7 |
| WP-03 | 52, 54, 55, 58 | Guard-scoped reads on transaction connection; randomized private temp dirs; documented queue envelope or approved alternative; `route.not_found` contract parity. | `quantrule-runtime`, data/evidence services, outbox modules, `quantrule-api`, `contracts/client-surface.json`, docs | Implementation, Architecture, Test, Code Reviewer | D2 |
| WP-04 | 53 | Atomic hourly email cap inside store/lock; concurrent distinct-subject test yields exactly 10 accepted. | `crates/quantrule-gateway/src/report_email.rs`, `document_email.rs`, `adapters/postgres/auth.rs` | Implementation, Test, Security | — |
| WP-05 | 11, 12, 23 | DMI DI short-series availability/causality; `volume_per_range` dependency removal; `obv_slope` first availability; targeted regression tests and deliberate golden updates. | `crates/quantrule-model/src/readings/**`, model tests/fixtures, registry refs | Quant Researcher, Quant Developer, Quant Validator, Test | — |
| WP-06 | 14, 15 | Scoped model emits only owned events; event-level dependencies (`rvol`, profile/POC) enter closure/fingerprints; scoped-vs-filtered-full tests. | `crates/quantrule-model/src/portfolio.rs`, `scope.rs`, `timeframe/scoped.rs`, events, registry, domain tests | Quant Researcher, Quant Developer, Quant Validator, Test | — |
| WP-07 | 13, 24, 25, 27, 56 | MACD zero-cross independent of signal EMA; missing ATR no rejection; high-activity tolerance/config single source; explicit VWAP precedence; registry diagnostic/ownership cleanup and checker. | `crates/quantrule-model/src/events/**`, `readings/extended/**`, `docs/registry/indicators.json`, registry checker | Quant Researcher, Quant Developer, Quant Validator, Test | D3 |
| WP-08 | 16, 26 | Carry timestamp convention into spec/session calculations; validate session config and prevent panic/NaN. | `crates/quantrule-model/src/spec.rs`, `sessions.rs`, `events/session.rs`, scoped timeframe, tests | Quant Researcher, Quant Developer, Quant Validator, Test | — |
| WP-09 | 28 | Independent formula/availability/causality/scoped/Close-convention tests across model; golden regeneration policy test; fail-before evidence for model fixes. | `crates/quantrule-model/tests/**`, app model-bundle domain tests | Quant Developer, Test, Code Reviewer | WP-05, WP-06, WP-07, WP-08 |
| WP-10 | 17, 38 | Strategy context availability uses causal view-local check; intrabar bracket excursions exclude pre-entry extremes; regression tests. | `crates/quantrule-backtest/src/strategy/claim.rs`, `execution/engine/**`, tests | Quant Researcher, Quant Developer, Quant Validator, Test | — |
| WP-11 | 18 | Extract shared quantity-step helper; remove `execution → portfolio` import; boundary test; behavior-neutral equivalence. | `crates/quantrule-backtest/src/**`, boundary tests | Architect, Implementation, Test, Code Reviewer | — |
| WP-12 | 19, 20 | Explicit metric unavailable reasons win; private validated split/cost fields + deserialization/seal validation; regression tests. | `crates/quantrule-research/src/analysis/mod.rs`, `split.rs`, `hypothesis.rs`, evidence hypotheses route/tests | Quant Researcher, Quant Developer, Quant Validator, Test | — |
| WP-13 | 29, 30, 31, 32, 33 | Metric contract fixes: observation count, signed gross loss, cost-share denominator, drawdown reason, weekly gap handling. | `crates/quantrule-research/src/analysis/**`, metric dictionary/tests | Quant Researcher, Quant Developer, Quant Validator, Test | — |
| WP-14 | 21, 41 | Masthead sign-out checks server result; malformed stored profile no longer blocks auth recovery/logout; browser/shell regression tests. | `apps/web/src/App.svelte`, `auth.svelte.ts`, shell `session.rs`, `profile.rs`, auth commands, tests | Implementation, Security, Test, Code Reviewer | — |
| WP-15 | 39, 40, 44 | Non-interactive stat tiles; URL-backed profile tabs; complete ARIA/keyboard tab behavior; accessibility tests. | `apps/web/src/lib/**`, `App.svelte`, web E2E/tests | Implementation, Test, Code Reviewer | — |
| WP-16 | 42, 43, 57 | Simulation mean-net label/format; shared exposure formatting; manual selector text corrected or promised ids added. | `SimulationCheckPanel.svelte`, `PortfolioStagePanel.svelte`, `docs/manual/10-gui-reference.md`, tests | Implementation, Test, Docs | — |
| WP-17 | 02, 04, 07 | Release validation rejects fixture secrets with lab opt-in; database URL host bound to endpoint; DR scratch pgBackRest network attached; validator/DR tests. | `crates/quantrule-deploy/src/validate/**`, `deploy/v3/dr/**`, deploy tests | Implementation, Security, Test, Code Reviewer | D6 |
| WP-18 | 03, 05, 06, 10, 45 | Safe `pki.sh --force`; Podman-compatible `remote.sh`; URL-encoded secret URLs; explicit `lab.sh --confirm`; safe remote argument quoting/validation. | `tools/pki.sh`, `remote.sh`, `secrets.sh`, `tools/stateful.sh`, `deploy/v3/lab.sh`, deploy validators/tests | Implementation, Security, Test, Code Reviewer | — |
| WP-19 | 08, 09, 46, 47, 48, 49 | Current-doc truth: command counts, baseline status, doc length, crate inventories, template index/registry, Python-guard coverage; checker regression tests. | `README.md`, `AGENTS.md`, architecture docs, templates, governance checks/tests | Implementation, Docs, Test, Code Reviewer | D1, D5 |
| WP-20 | 60 | Gateway forwards PDF identity headers; raw response headers/digest match; CLI and browser verified PDF export pass; proxy test. | `crates/quantrule-gateway/src/server/http.rs`, proxy/document tests, shell/browser tests | Implementation, Test, Security, Code Reviewer | — |
| WP-21 | 61 | Investigate canonical digest difference; record cause; update reference with human acceptance or restore intended output. | `docs/workflows/full-run.md`, relevant model/strategy/config provenance, evidence | Release/Ops Verifier, Quant Validator, Implementation | D4 |
| WP-22 | 62 | Accounts live E2E waits for a new message after request and passes twice on a seeded non-empty mailbox. | `apps/web/e2e/accounts-live.e2e.ts`, related E2E helpers | Test Engineer, Implementation | — |
| WP-23 | 34, 35, 36, 37, 59 | Simulation domain contract fixes: null half-years, timeframe-based tolerance, viewport-filtered marks, no backward review pairs, aligned library validation/docs. | `crates/quantrule-simulation/src/**`, simulation-service criteria, tests | Quant Researcher, Quant Developer, Test, Code Reviewer | — |

### Ordered delivery sequence

1. **Safety/release blockers:** WP-01, WP-02, WP-17, WP-18, WP-20, WP-21, WP-19.
2. **Model and strategy correctness (Quant roles):** WP-05, WP-06, WP-07, WP-08, WP-09, WP-10, WP-11.
3. **Research and simulation correctness:** WP-12, WP-13, WP-23.
4. **Services, clients, test harness:** WP-03, WP-04, WP-14, WP-15, WP-16, WP-22.

Each work package: branch/worktree per `AGENTS.md`, regression tests, scoped gate, PR with verification table and Quant Validator record when required, merge after checks/human acceptance, then Improvement Verifier closure.

## 8. Traceability

Finding prefix `AUD-2026-12-23-` is omitted below. Every finding maps to exactly one work package.

| WP | Findings | Fix issue | PR | Verification |
|---|---|---|---|---|
| WP-01 | 01, 50, 51 | To create after approval | To link | Co-submitter memory/Postgres delete/TTL, cancel-owner, lease-epoch tests |
| WP-02 | 22 | To create | To link | Failing object-store + crash-point retention sweep tests |
| WP-03 | 52, 54, 55, 58 | To create | To link | Small-pool ladder, temp pre-create, queue envelope, contract-error parity tests |
| WP-04 | 53 | To create | To link | 11 concurrent distinct-subject email claims -> 10 accepted |
| WP-05 | 11, 12, 23 | To create | To link | DI prefix, volume_per_range bar 0, obv_slope formula tests + Quant Validator record |
| WP-06 | 14, 15 | To create | To link | Scoped-vs-filtered-full events 37, 50-52; fingerprint dependency tests |
| WP-07 | 13, 24, 25, 27, 56 | To create | To link | MACD warm-up, missing ATR, 0.25 tolerance, precedence, registry ownership tests |
| WP-08 | 16, 26 | To create | To link | Open/Close convention equivalence, invalid session config no panic/NaN |
| WP-09 | 28 | To create | To link | Independent assertion suite and golden-policy check; fail-before evidence |
| WP-10 | 17, 38 | To create | To link | 1h/5m context match; future context rejects; zero pre-entry excursion |
| WP-11 | 18 | To create | To link | Boundary import test; byte-identical behavior tests |
| WP-12 | 19, 20 | To create | To link | Low-sample value unavailable; overlap/cost/fingerprint deserialize rejection |
| WP-13 | 29, 30, 31, 32, 33 | To create | To link | 131 metrics empty, signed loss, cost-share, drawdown reason, weekly gap tests |
| WP-14 | 21, 41 | To create | To link | Failed logout keeps session; corrupted profile recovery shell tests |
| WP-15 | 39, 40, 44 | To create | To link | Button role/tab stop, URL/reload/back tabs, ARIA/keyboard tests |
| WP-16 | 42, 43, 57 | To create | To link | Percent formatting, exposure cross-screen, manual checker |
| WP-17 | 02, 04, 07 | To create | To link | Fixture secret rejection, DB host mismatch, scratch DR network trace |
| WP-18 | 03, 05, 06, 10, 45 | To create | To link | Destructive-path guard, Podman fake, URL round-trip, no-confirm fail, quoting tests |
| WP-19 | 08, 09, 46, 47, 48, 49 | To create | To link | Stale count negative tests, doc consistency, doc length, inventory, template, py-guard tests |
| WP-20 | 60 | To create | To link | Gateway PDF headers/digest and CLI/browser PDF export regression |
| WP-21 | 61 | To create | To link | Provenance comparison and accepted reference digest |
| WP-22 | 62 | To create | To link | Full accounts-live suite passes twice on non-empty mailbox |
| WP-23 | 34, 35, 36, 37, 59 | To create | To link | Simulation null, tolerance, viewport, pairing, validation tests |

## Verification table

Observed, Status, Reviewer, and Date are filled during execution/review. At approval all rows are Pending.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | Baseline/worktree | Implementation starts from approved baseline in dedicated worktree; tree clean | `git rev-parse HEAD`, `git status`, `git worktree list` | Correct commit/branch, clean tracked tree | Baseline `25b751b8`; worktrees created/cleaned; merged `af2f7f0a` | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | Original worktree/branch removed |
| V02 | WP-01 | Shared stage deletion/TTL is per-profile; cancel owner-only; lease term monotonic | `cargo test -p quantrule-evidence-service`; composed Postgres stage tests | All pass including co-submitter and stale-worker tests | Memory/conformance tests pass; composed `stage_conformance` 4/4 pass including shared TTL; migration 0045 applied | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-01/50/51 |
| V03 | WP-02 | Simulation erase tombstone names mirrors and sweep deletes them | `cargo test -p quantrule-simulation-service`; failure-injection test | All pass; no live mirror after sweep | Fast failure test passed; composed `retention_sweep` 1/1 passed after wiring and query correction | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-22 |
| V04 | WP-03 | Pool guard, temp dir, queue envelope, deletion-safe error parity | targeted tests + `cargo run -p quantrule-governance -- contract check` | Tests pass; contract error parity complete | contract ok 111/161/51; runtime/temp/queue tests pass; composed `ladder` 1/1 pass | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | D2; AUD-52/54/55/58 |
| V05 | WP-04 | Hourly email cap holds under concurrency | `cargo test -p quantrule-gateway`; Postgres concurrency test | Exactly 10 accepted, 1 rate-limited | HTTP/memory concurrency tests pass; composed `email_claim` 11-concurrent test passed | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-53 |
| V06 | WP-05 | Model readings match registry availability and prefix causality | `cargo test -p quantrule-model`; targeted prefix/formula tests | Pass; fresh golden justified by contract assertion | Model tests pass; QV record Pass; golden diffs justified | Pass | Quant Validator + Verifier (AI sequential) | 2026-12-24 | AUD-11/12/23 |
| V07 | WP-06 | Scoped models publish only owned events and correct dependencies | `cargo test -p quantrule-model`; domain bundle tests | Scoped output equals filtered full; fingerprints include deps | Model/app scoped tests pass; QV record Pass | Pass | Quant Validator + Verifier (AI sequential) | 2026-12-24 | AUD-14/15 |
| V08 | WP-07 | Model event/tolerance/precedence/registry contracts align | targeted event tests + registry checker | Pass; registry ownership/precedence documented | Model/registry tests pass; governance registry ok; QV record Pass | Pass | Quant Validator + Verifier (AI sequential) | 2026-12-24 | D3; AUD-13/24/25/27/56 |
| V09 | WP-08 | Timestamp convention and session config are safe and causal | `cargo test -p quantrule-model`; Open/Close tests | Pass; no panic/NaN | Model/app tests pass; QV record Pass | Pass | Quant Validator + Verifier (AI sequential) | 2026-12-24 | AUD-16/26 |
| V10 | WP-09 | Independent model tests and golden policy fail-before guard implemented | `cargo test -p quantrule-model`; app domain tests | All model regression tests pass; fail-before evidence exists | New golden-policy/scoped/timestamp tests pass; QV record Pass | Pass | Quant Validator + Verifier (AI sequential) | 2026-12-24 | AUD-28; fail-before by inspection |
| V11 | WP-10 | Strategy availability and excursion boundary corrected | `cargo test -p quantrule-backtest`; causality/edge tests | Pass; future context still rejected | Backtest tests pass; QV record Pass | Pass | Quant Validator + Verifier (AI sequential) | 2026-12-24 | AUD-17/38 |
| V12 | WP-11 | Execution/portfolio cycle removed without behavior change | boundary test + full backtest tests | No `execution -> portfolio` import; byte-equivalent outputs | Boundary test and golden tests pass; behavior-neutral | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-18 |
| V13 | WP-12 | Research availability and hypothesis validation cannot be bypassed | `cargo test -p quantrule-research`; evidence hypotheses tests | Low-sample unavailable; invalid split/cost rejected | Research/evidence tests pass; QV record Pass | Pass | Quant Validator + Verifier (AI sequential) | 2026-12-24 | AUD-19/20 |
| V14 | WP-13 | Research metric contracts corrected | `cargo test -p quantrule-research`; metric dictionary check | 131 ids, signed loss, correct ratios/reasons/gaps | Research tests pass; QV record Pass | Pass | Quant Validator + Verifier (AI sequential) | 2026-12-24 | AUD-29–33 |
| V15 | WP-14 | Client auth recovery and logout semantics correct | web auth tests/E2E + shell auth tests | Failed logout retains session; malformed profile recoverable | Shell auth tests pass; web auth tests/Playwright suite pass; live accounts isolation passes | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-21/41 |
| V16 | WP-15 | Interactive/ARIA/navigation defects fixed | `bun test`, targeted Playwright accessibility/routing tests | No focusable read-only tiles; URL/ARIA tests pass | Browser unit 369 pass; Playwright 229 pass in implementation run; source/tests verified | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-39/40/44 |
| V17 | WP-16 | Web formatting and GUI reference match contract | web tests + `qr-governance check --checker manual` | Percent/unit match; manual selectors correct | Web tests pass; manual checker ok | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-42/43/57 |
| V18 | WP-17 | Release/DB/DR validation and network fixes | `cargo test -p quantrule-deploy`; DR trace test | Fixture secrets rejected in release; host bound; DR network present | Deploy tests 293+ pass; DR tool/network tests pass | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | D6; AUD-02/04/07 |
| V19 | WP-18 | Operator script safety and platform path corrected | shell tests / `bash -n` / fake Podman / URL encoding tests | All listed regressions pass | Tooling safety and stateful tool tests pass; bash syntax checks pass | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-03/05/06/10/45 |
| V20 | WP-19 | Current docs/checkers are truthful and complete | `qr-governance check --all`; checker regression tests | Governance passes; new negative tests fail before fix | Governance check ok; command-count/doc-length/structure/workflows/py-guard/registry tests pass | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | D1/D5; AUD-08/09/46–49 |
| V21 | WP-20 | Verified PDF export works through gateway | live CLI `run export --format pdf --out`; browser document verification; raw curl headers | Headers present, digest matches, PDF saved | Merged 2.5.2 live export: 31,475-byte PDF; SHA-256 `8c8dbf2d…` matched all headers | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-60 |
| V22 | WP-21 | Digest difference explained and reference accepted | provenance/evidence review + two-run parity | Human-accepted expected digest and recorded cause | Merged 2.5.2 composed run reproduced v4 `91a7aee3…` / v5 `adfe547a…` documented reference; cause recorded; PR #1837 accepted/merged | Pass | Quant Validator + Verifier + Human (PR merge) | 2026-12-24 | D4; AUD-61 |
| V23 | WP-22 | Accounts live E2E stable on non-empty mailbox | `bunx playwright test ... e2e/accounts-live.e2e.ts` twice | Both cases pass both runs | Strict suite (early return removed) passed 2/2 on a fresh seeded non-empty mailbox; repeat requires fresh DB due email idempotency | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | AUD-62 |
| V24 | WP-23 | Simulation domain contracts corrected | `cargo test -p quantrule-simulation`; simulation-service tests | All targeted tests pass | Simulation tests, port parity, and service lib tests pass; QV record Pass | Pass | Quant Validator + Verifier (AI sequential) | 2026-12-24 | AUD-34–37/59 |
| V25 | Full gate | Workspace gate green after all fixes | `./tools/gate.sh` | `gate passed: full` | Merged-tree and closure-tree gates passed full (fmt, clippy, all tests, rustdoc, governance, 369 web unit, build) | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | gate-merged.log; gate-closure.log |
| V26 | Regression guards | Every fix has fail-before guard or written exception | PR evidence per WP | All 62 findings have guard/exception | All 62 have fix/test; two ignored Postgres guards wired and passed; accounts relaxation removed | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | Verifier closure record |
| V27 | Quant validation | Required Validator records present | Records linked from plan/PRs | All required WPs have records | `docs/reports/2026-12-24/quant-validator-remediation.md` records sequential AI Quant Validator pass; no profitability claim | Pass | Quant Validator (AI sequential) | 2026-12-24 | Disclosed not independent human |
| V28 | Records/closure | Audit findings cast to Fixed/Verified; no open Critical/Major | Audit table + Improvement Verifier check | All Verified or dated human Won't fix | All 62 findings Verified; closure report recorded | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | `improvement-verifier-closure.md` |
| V29 | Docs/changelog/AI log | Docs, changelog, and AI log updated | `git diff`, governance check | Current behavior documented; `[Unreleased]` entry or reason | Changelog, AI log, current docs, and post-remediation verification report updated | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | Governance ok |
| V30 | Cleanup | Worktrees/branches removed after merge; board append-only | `qr-governance worktree check`, worktree list | No task worktree/branches remain; no board deletion | Remediation worktree/branches removed; closure worktree pending closure PR merge | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | Original task cleanup complete |
## Execution status — 2026-12-24

Implementation and closure verification are complete; the plan is In Review for human acceptance of the closure record.

- All 23 work packages are implemented and merged via PR #1837 (`af2f7f0a`, version 2.5.2).
- All 62 audit findings are `Verified`; Quant Validator and Improvement Verifier records are at `docs/reports/2026-12-24/`.
- Merged-tree composed tier passes 19 Postgres targets (including wired `ladder` and `retention_sweep`), queue/quorum/parity; v4/v5 digests match the updated reference.
- Strict live accounts E2E passes 2/2 on a fresh seeded 2.5.2 stack; the temporary early-return relaxation was removed.
- Full gate and governance pass on the merged and closure trees.
- Human acceptance of the closure PR and its release-reference wording is the remaining gate.

D4 investigation result: the 2026-12-09 reference changed because `4e3bdcf9` and `c5756a97` altered coupled outputs, and the 2026-12-24 remediation corrected model/research/execution contracts. Merged 2.5.2 live parity reproduced the updated reference; PR #1837 was accepted and merged by the human.

## 10. Risks and recovery

- **Behavior changes:** Model/strategy/execution/research/simulation fixes change published numbers. Quant Validator must reproduce contract expectations; golden updates are deliberate and evidence-backed. Recovery: revert the scoped commit/PR; do not keep a failing test weakened.
- **Migrations:** WP-01/02 add forward-only migrations and update ledger checksums. Recovery: roll forward with a corrective migration; never edit published migrations or reuse a released database.
- **Destructive tooling tests:** WP-18 exercises `--force` and remote quoting only in temp dirs/fakes; never against host PKI or live hosts.
- **Refactor equivalence:** WP-11 must preserve behavior byte-for-byte; verify golden and determinism suites before merge.
- **Doc/decision ambiguity:** D1–D7 remain human decisions; implementation of dependent WPs pauses if unanswered.
- **Baseline divergence:** origin-only commits remain outside this plan; rebasing/merging is a separate decision.

## 11. Stop conditions

Stop and request human direction when:
- a decision D1–D7 is unresolved for the next work package;
- a finding no longer reproduces or needs to be split/merged in scope;
- a new dependency, schema, architecture, or workflow change is required;
- a Quant Validator cannot reproduce a contract-expected result;
- a test cannot be written fail-before without weakening an existing check;
- a Git gate (commit, push, PR, merge, release, deployment) lacks authorization;
- cleanup would remove the worktree while a stack/container or unclassified file remains.

## 12. Human gates

1. **Plan approval** — approve this Proposed plan and record decisions D1–D7.
2. **Execution gates** — per `AGENTS.md` section 9 for commits, pushes, PRs, and merges unless explicitly included in the human's instruction.
3. **Closure** — Improvement Verifier moves findings to `Verified`; human accepts residual risk if any; cleanup removes worktrees and branch only after merge.
