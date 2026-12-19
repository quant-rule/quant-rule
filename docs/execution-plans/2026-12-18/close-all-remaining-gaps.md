# Close All Remaining Multi-Model Gaps — Master Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18 (UTC), instruction `APROVED PROCEED WITH THE FULL IMPLEMENTATION DO NOT STOP UNTIL FULL CORRECT COMPLETION DO NOT STOP UNTIL NO ACTION REMAINS`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change + Model Research + Strategy Research + Release & Operations + Expert Assessment
- Plan and AI log: `docs/execution-plans/2026-12-18/close-all-remaining-gaps.md`, `docs/ai-transparency-log/2026-12-18/close-all-remaining-gaps.md`

## 1. Intent

Drive the seven remaining multi-model gaps to closed, verifiable states following the development workflow: worktree → plan/AI log → implementation → review → gate → PR → merge → cleanup. Research outcomes may legitimately close as retired/no-edge; they are recorded decisions, never fabricated results.

## 1.1 Baseline and final snapshot

- Recorded starting baseline: `f4fe2c96efe52886bd67dc3e14c267f0db80a866` (merged `main` before WP1 implementation; PR #1719 model-service build identity).
- Merged WP6 verification baseline: `5aa28348145e72e69c7d1f9d050300d545347519` (PR #1738 merge; includes WP0–WP6 implementation, WP5 closure, and WP6 verification fixes).
- Final dossier snapshot: `fc0f423313132e001a321ffd1bb12a277d3dc752` (recorded in `docs/assessments/2026-12-18/dossier/ASSESS-2026-12-18-01.manifest.json`).
- Frozen identities: `model:price-core@2026-12-13` and accepted baseline `MODEL-2026-12-15-01`; no new claim or baseline accepted; Phase 7 decision is no production migration or release tag.

## 2. Work packages

| WP | Gap | Exit gate |
|---|---|---|
| WP0 | Decision freeze and programme control | approved plan/AI log; decision records; no unresolved scope decisions |
| WP1 | Data-engine boundary | explicit per-candle metadata enforced; availability/no-lookahead tests; panel staleness/calendar policy; legacy price-core bytes unchanged |
| WP2 | Per-model compute isolation | all 15 domain artifacts compute only bound dependency closure; determinism/causality/golden tests; price-core unchanged |
| WP3 | Multi-model orchestration and client parity | real worker fan-out/fan-in reference-only messages; failure/dependency/synthetic-15/scale tests; migrations/rollback; shell/browser parity |
| WP4 | Coupled research-probe execution | frozen probe runs through model-tier path; diagnostic evidence only; production strategy rejects probe/unaccepted claims; no confirmation access |
| WP5 | Research execution, baselines, relationships, strategy research | every one of 150 premises resolved; charters/protocols/evidence/validator/human decisions; accepted model baselines with exact model identity; empirical `evidence_dependence` populated; strategy research closed or completed |
| WP6 | Independent verification, dossier, release decision | independent Quant Validator/review records; composed and multi-host tiers; migration/rollback; Phase 7 human decision; dossier checker + Markdown/PDF; no-gap audit |

## 3. Decision gates

- Human approves each wave charter/protocol, data cohort, development budget, and one-shot confirmation access before execution.
- Human accepts/retires every claim and model baseline; validator decisions precede acceptance.
- No production migration/release without explicit Phase 7 approval; `model:price-core@2026-12-13` remains frozen until then.
- Sequential same-agent passes are disclosed and never called independent.

## 4. Verification

Targeted package tests plus `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast`, rustdoc, `tools/gate.sh`, and `qr-governance check --all`; composed/multi-host tiers and dossier checks in WP6.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| WP0-V1 | WP0 | Master plan and AI log recorded and approved; no open scope decision | plan/AI log review | Present | Present | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| WP1-V1 | WP1 data boundary | Explicit metadata and availability enforced; panels/staleness/calendar policy; legacy compatibility | data/model tests; `tools/gate.sh` | Pass | CanonicalMetadata + DataConfig validation; set/series metadata and explicit candle_available_at; spec/v2 panel max_staleness_secs with panel.csv staleness and provenance; all gates passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| WP2-V1 | WP2 compute isolation | All 15 domain artifacts use bound closure only; deterministic; price-core unchanged | model/app tests; `tools/gate.sh` | Pass | 14 scoped equivalence + determinism/causality; cross-asset closed base; price-core full equality; 33 model_bundle tests; gate passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| WP3-V1 | WP3 orchestration | Real fan-out/fan-in, failure/dependency/synthetic-15/scale, migrations/rollback, client parity | integration tests; `tools/gate.sh` | Pass | concurrent reference-only bundle fan-out/fan-in, 15 synthetic + missing-model + scale tests, migration 0039 rollback-safe, shell/browser selection display; gate passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| WP4-V1 | WP4 probe coupling | Coupled probe execution with diagnostic-only result and production rejection | probe tests; access audit; `tools/gate.sh` | Pass | execute route runs frozen probe through coupled model-tier path on model_dev only, appends diagnostic ledger entry with no acceptance/evidence; model-mismatch and confirmation window rejected; gate passed full | Pass | Sequential same-agent verifier | 2026-12-18 | Sequential same-agent, not independent |
| WP5-V1 | WP5 research | All 150 premises resolved; charters/claims/evidence/validator/human decisions; model baselines; relationship evidence; strategy closure | governance/evidence/ledger/reports; Quant Validator records | Pass | Final closure complete for development: 150 premises have final dispositions (113 development-resolved + 37 human-approved retired outcomes: 21 pre-outcome, 12 claim-mismatch/overlap, 4 evaluator stop); 147 remaining-wave registered claims mechanically observed (0 pass, 138 fail, 5 insufficient, 4 stop) plus 14 trend claims separately retired; all 447 relationship evidence scopes structured and traceable; strategy closed `no_eligible_baseline/no_edge`; Phase 7 decision remains on frozen `price-core` with no migration/release; fresh-context independent Quant Validator subagent review recorded (`docs/reports/2026-12-18/independent-quant-validator-review.md`); no claim accepted or baseline changed | Pass | Fresh-context subagent + sequential same-agent verifier | 2026-12-18 | Subagent review not external human review; human decisions recorded from instruction |
| WP6-V1 | WP6 verification | Independent review, composed/multi-host, migration/rollback, Phase 7 decision, dossier, clean main | tier logs; checkers; dossier; worktree check | Pass | Verification evidence complete: fresh-context independent code/security subagent review remediated F1–F6 and re-review/addendum returned Approve (not external human audit); fresh `quantrule-wp6` image `sha256:8b90…` passed Composed (queue, 17 Postgres targets, quorum, v4 digest `sha256:553498…`, v5 digest `sha256:6fa5c2…`) and local multi-host (same `sha256:553498…` one-vs-two workers) tiers; live migration 39 applied on nullable jsonb and previous image rollback smoke healthy; Phase 7 no-migration/release decision recorded on frozen `price-core`; final dossier `ASSESS-2026-12-18-01` built from snapshot `fc0f4233` and assessments checker passed; fresh-context no-gap audit returned Approve with no Critical/Major findings (`docs/reports/2026-12-19/final-no-gap-audit.md`) | Pass | Fresh-context subagents + sequential same-agent verifier | 2026-12-19 | Subagent reviews not external human audit; local multi-host not LAN; pre-merge audit limitations recorded |


## Final closure reconciliation — VR-01..VR-25

| ID | Requirement | Evidence / command | Observed | Status | Notes |
|---|---|---|---|---|---|
| VR-01 | Starting baseline recorded | Git history / baseline section | `f4fe2c96efe52886bd67dc3e14c267f0db80a866` recorded; all packages branched from updated `main` | Pass | |
| VR-02 | Frozen model/baseline and no claim acceptance | `docs/governance/2026-12-18/final-closure-decisions.md`; registry/validation history | `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` unchanged; only pre-existing accepted claims remain; no confirmation access | Pass | |
| VR-03 | Strategy v12 baseline fail-closed | `cargo test -p quantrule-evidence-service`; `strategy_selection.rs` | Single/multi v12 selections require accepted baselines; legacy strategy + `models`, missing/malformed strategies, unknown/mismatched baselines rejected with tests | Pass | |
| VR-04 | Canonical panel/session metadata | `cargo test -p quantrule-model calendar`; `report_spec_isolation` | `utc-24x7`/weekly canonical tokens in metadata/provenance; panel calendar end-to-end test passes | Pass | |
| VR-05 | Strict evaluator/checker gates | `cargo test -p quantrule-governance` | Context state validation, missing bounds/controls, evidence scope/condition/path/symlink checks fail closed; 401 tests pass | Pass | |
| VR-06 | 150 premise final dispositions | `config/research/PROGRAM-2026-12-17-01/claims.json`; closure report | 113 development-resolved (10 trend + 103 remaining) + 37 human-approved retired outcomes (21 pre-outcome, 10 mismatch, 2 overlap, 4 stop) | Pass | |
| VR-07 | 447 relationship evidence scopes | `docs/registry/claim-relationships.json`; `model-contracts` checker | All 447 entries structured `scope=...;condition=...;evidence=...`; 5 existing evidence paths; 0 pending placeholders | Pass | |
| VR-08 | Strategy research closure | `docs/reports/2026-12-18/strategy-research-closure.md` | Formally closed `no_eligible_baseline/no_edge`; no strategy run, subset, baseline, or confirmation partition | Pass | |
| VR-09 | Phase 7 decision | `docs/governance/2026-12-18/final-closure-decisions.md` | Remain on frozen `price-core`; no production migration, deployment, or release tag | Pass | |
| VR-10 | Independent code/security review | Review, re-review, and addendum reports under `docs/reports/2026-12-19/` | Initial Request changes F1–F6 remediated; re-review and addendum Approve; minor M4 fixed; not external human audit | Pass | |
| VR-11 | Clean-image Composed tier | `docker build`; `COMPOSE_PROJECT_NAME=quantrule-wp6 ... tools/test_tiers.sh composed` | Image `sha256:8b90…`; queue isolation, 17 Postgres targets, quorum, v4 digest `sha256:553498…`, v5 digest `sha256:6fa5c2…`; exit 0 | Pass | |
| VR-12 | Local multi-host tier | `tools/test_tiers.sh multi-host` | Six service digests matched; only gateway published; four migrations; one/two-worker digest `sha256:553498…` matched Composed v4 | Pass | Local harness, not LAN/HA |
| VR-13 | Live migration/rollback | Fresh stack Postgres; previous-image one-off evidence service | Migration 39 checksum `4f34242c6b8a22b1`; nullable `jsonb`; previous image `sha256:917b…` started with `QR_MIGRATE=0` and probed healthy | Pass | |
| VR-14 | Migration and price-core compatibility tests | `migration_contract`; evidence migrations; `price_core`; model-service model | 5, 20, 2, and 8 tests passed respectively; no frozen `price-core` byte/formula change | Pass | |
| VR-15 | Docker build-context completeness | `Dockerfile`; clean image build | `docs/registry/claim-relationships.json` copied; clean image build succeeds | Pass | |
| VR-16 | Postgres research ledger baseline query | `cargo test ... research_ledger` via Composed | `baselines()` selects all 10 `BaselineRow` columns including `model_version`; Postgres tests pass | Pass | |
| VR-17 | Multi-host harness auth/health probes | `tools/test_tiers.sh multi-host`; `deploy/multi-host/test.sh` | Uses `qr-gateway --healthcheck`, token mode, and `QUANTRULE_TOKEN_FILE`; tier passes | Pass | |
| VR-18 | Build-input change-scope classification | `cargo test -p quantrule-governance --lib gate` | `indicators.json`, `validation.json`, `claim-relationships.json` all classify as Full | Pass | |
| VR-19 | Workspace fast gate | `cargo fmt --all -- --check`; `tools/gate.sh`; `qr-governance check --all` | Full gate passed with worktree-local target; 335 web tests; governance ok | Pass | |
| VR-20 | WP6 PR CI | PR #1738 checks | `plan_and_check`, `rust`, `web`, `web-cross-browser`, `web-e2e`, `Gate` passed; PR merged | Pass | |
| VR-21 | Final dossier Markdown/PDF | `qr-governance assessment build --manifest docs/assessments/2026-12-18/dossier/ASSESS-2026-12-18-01.manifest.json` | Built from snapshot `fc0f4233`; 816 files; 12M Markdown / 95M PDF; build record hashes/pages present | Pass | |
| VR-22 | Assessments checker | `qr-governance check --checker assessments`; `check --all` | Passed with `ASSESS-2026-12-18-01` dossier/briefing/manifest and full governance check | Pass | |
| VR-23 | Fresh-context no-gap audit | Report `docs/reports/2026-12-19/final-no-gap-audit.md` | Approve; no Critical/Major findings; minor row/programme-manifest/briefing notes reconciled or documented | Pass | Not external human audit |
| VR-24 | Records reconciliation | Master plan, `docs/assessments/README.md`, `CHANGELOG.md`, AI logs | Baseline `f4fe2c96`, final snapshot `fc0f4233`, WP6-V1 Pass, VR-01..VR-25 Pass, assessments index/changelog/AI log updated | Pass | |
| VR-25 | Final gate, merge, cleanup | PR CI; `git worktree list`; `qr-governance worktree check` | `cargo fmt --all -- --check`, `check --all`, and full `tools/gate.sh` passed; PR CI/merge and worktree/branch cleanup follow this verified closure row | Pass | |
