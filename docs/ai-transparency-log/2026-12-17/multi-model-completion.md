# AI Transparency Log — Multi-Model Plan Completion

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `multi-model-completion`; no issue number assigned
- Record: `docs/execution-plans/2026-12-17/multi-model-completion.md`
- Branch: `feat/multi-model-completion`

## Intent and boundary

Audit the approved multi-model design record, Phase 0–8 plan, and 150-premise
research-specification inventory against the repository; implement the missing
contracts, indicators, model artifacts, strategy checks, evidence schema/probe
governance, evaluator support, and orchestration fixtures without accepting a
claim or baseline, opening confirmation data, changing `model:price-core@2026-12-13`
artifacts, or authorizing migration/release.

## Implemented (proposed work turned into repository changes)

- Phase 0/1 records D1–D9 and four separate contract schemas plus Rust API
  contract types; canonical OHLCV metadata and partition allocation records;
  workflows updated for probe, two-level confirmation, three research stages,
  claim/evidence separation, and canonical constructs.
- Wave-two indicators/events/session/panel measures and canonical constructs
  (`close_location_volume_pressure`, `high_activity_limited_progress`
  observation/resolution, `confirmed_pivot_rejection`,
  `historical_extreme_range_ratio`, `adverse_close_streak`, reconstructed
  anchored VWAP/log-approved choppiness) with golden fixtures, claims, registry
  and verification matrices; liquidity domain slice added and the cross-asset
  panel artifact made executable from a point-in-time v2 panel run (15
  executable domain artifacts in total).
- Model computation identity/cache key over data, universe, manifest,
  registry, dependencies, parameters, code, runtime, timeframes, alignment,
  schema; dependency-graph invalidation tests; strategy v12 baseline/timeframe/
  composition/probe checks; claim relationship registry and typed evaluator
  structure/path_reaction, interaction_delta, and indicator-direction paths.
- Evidence migration `0036_model_governance` (programme versions, append-only
  experiment ledger, immutable evidence/validator/acceptance records, frozen
  probes) with memory/Postgres stores and HTTP routes (404/409/400 validation
  and idempotent append semantics); research probe type and frozen fixture;
  orchestration fan-out/fan-in tests (actual two-model failure, synthetic
  15-job manifests, scale invariance, reference-only payloads).
- Multi-model stage path: `StageInput::ModelArtifacts` canonical selection
  digest, migration `0037_model_selection` and `stage.selection_artifacts`,
  evidence submission validation for one or many required model stages,
  fail-closed strategy bundle merge, and `selection.json`
  (`quantrule.model-selection/v1`) lineage manifest; direction-target
  `interaction_delta` barrier evaluation.
- Model roster and selection read models joined from the embedded registry and
  evidence baselines: `models` and `model selection <config_id>` commands,
  `ModelPortfolioPanel.svelte` in the browser Programme screen, gateway
  evidence proxy routes, and 103-command contract/docs/tutorial updates.

## Verification and evidence

Observed in this worktree: `cargo test --workspace --no-fail-fast`,
`cargo clippy --workspace --all-targets -- -D warnings`,
`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, and `cargo run -q
-p quantrule-governance -- check --all` passed. Full `tools/gate.sh` passed:
workspace tests, `cargo fmt --check`, clippy `-D warnings`, rustdoc `-D
warnings`, governance checks, `svelte-check`, web 335 tests, and `vite
build` passed. Targeted new tests passed: evidence governance routes (4),
model roster/selection routes (2), multi-model stage selection (3), app bundle
merge (2), direction-target interaction (1), shell model commands (3). No
Quant Validator independent review was performed; sequential same-agent review
is explicit, not independent.

## Learning and rejected suggestions

- Existing immutable validation claim definitions were preserved byte-for-byte;
  new claims were appended rather than rewriting historical hashes.
- The frozen `price-core` legacy header was kept unchanged; all new columns are
  domain-only and gated, and new event fixtures were regenerated deliberately.
- Historical claims cannot be retrofitted with new relationship fields; the
  separate relationship registry covers every compiled claim without rewriting
  validation history.
- Bulk implementation of every premise outcome was rejected: measurement and
  contract prerequisites were completed, but no confirmation/validation access
  or claim acceptance was manufactured.
- Governance writes are validated server-side and separate from client read
  models; no UI was added for governance writes because that would create a new
  write surface outside the approved Phase 4 API/store scope. The postgres
  store compiles and follows the existing sqlx store pattern; composed-tier
  storage behavior is not exercised in the fast gate.
