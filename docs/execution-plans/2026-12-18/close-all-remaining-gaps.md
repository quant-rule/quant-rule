# Close All Remaining Multi-Model Gaps — Master Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Approved
- Approved: Human, 2026-12-18 (UTC), instruction `APROVED PROCEED WITH THE FULL IMPLEMENTATION DO NOT STOP UNTIL FULL CORRECT COMPLETION DO NOT STOP UNTIL NO ACTION REMAINS`
- Claim type: ADR (Architecture Decision)
- Workflow: Requirements & Design + Execution Plan + Model Change + Model Research + Strategy Research + Release & Operations + Expert Assessment
- Plan and AI log: `docs/execution-plans/2026-12-18/close-all-remaining-gaps.md`, `docs/ai-transparency-log/2026-12-18/close-all-remaining-gaps.md`

## 1. Intent

Drive the seven remaining multi-model gaps to closed, verifiable states following the development workflow: worktree → plan/AI log → implementation → review → gate → PR → merge → cleanup. Research outcomes may legitimately close as retired/no-edge; they are recorded decisions, never fabricated results.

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
| WP6-V1 | WP6 verification | Independent review, composed/multi-host, migration/rollback, Phase 7 decision, dossier, clean main | tier logs; checkers; dossier; worktree check | Pass | Verification evidence complete: fresh-context independent code/security subagent review remediated F1–F6 and re-review/addendum returned Approve (not external human audit); fresh `quantrule-wp6` image `sha256:8b90…` passed Composed (queue, 17 Postgres targets, quorum, v4 digest `sha256:553498…`, v5 digest `sha256:6fa5c2…`) and local multi-host (same `sha256:553498…` one-vs-two workers) tiers; live migration 39 applied on nullable jsonb and previous image rollback smoke healthy; Phase 7 no-migration/release decision recorded on frozen `price-core`; final dossier and no-gap audit remain for the final package (report `docs/reports/2026-12-19/wp6-verification.md`) | Pending | Fresh-context subagents + sequential same-agent verifier | 2026-12-19 | Subagent reviews not external human audit; local multi-host not LAN; dossier/no-gap audit pending |
