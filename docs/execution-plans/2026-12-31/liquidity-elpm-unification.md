# Liquidity Domain Unification and ELPM Promotion — Execution Plan

- Status: Verified
- Date: 2026-12-31 (UTC)
- Issue: unassigned (no issue number; slug `liquidity-elpm-unification`)
- Claim type: Behaviour Claim
- Workflows: Requirements & Design + Model Change + Model Research + Execution Plan + Release & Operations
- Approved: Human, 2026-12-31 (UTC), instruction `aprove proceed with the full implementation do not stop until no action remanains then verify everything is implemented if so next minor tag`
- AI log: `docs/ai-transparency-log/2026-12-31/liquidity-elpm-unification.md`

## 1. Intent

Unify the OHLCV-estimated liquidation-pressure measurement with the existing
`liquidity` domain model line. The merged line publishes the existing liquidity
proxies and the ELPM fixed mass readings, sparse distribution, derived pressure
shares, and a registered threshold signal event. ELPM is no longer a separate
diagnostic-only line: it is owned by `liquidity`, has predictive claim records,
and can enter strategy configuration when an accepted claim and baseline exist.
No claim or baseline is accepted by this work.

## 2. Current state

- Current registry: `2027-01-04.1`; 16 executable domain lines, including the
  separate `liquidation-pressure` line with taxonomy `liquidation_pressure`.
- `model:liquidation-pressure@2026-12-20` publishes 80 fixed mass fields and a
  separate `distribution.ndjson`; its only claim is diagnostic `CLM-0448`.
- `liquidity` owns `close_location_volume_pressure`, `price_impact_proxy`,
  `volume_per_range`, and `confirmed_pivot_rejection`; it has no accepted claim.
- Registration, artifact-column, evidence-catalog, config-selection, bundle,
  model-service, shell, browser-parity, and docs all carry the 16-line split.

## 3. Scope

Included:

- Remove `liquidation-pressure` as a separate current line; total 15 executable
  domain lines (14 single-series plus panel `cross-asset`).
- Move `anchored_price_activity` ownership to `liquidity`; preserve historical
  `CLM-0448` immutable definition and update its current relationship ownership.
- Add derived scalar outputs on `anchored_price_activity`:
  `liquidation_pressure_long_share`, `liquidation_pressure_short_share`,
  `liquidation_pressure_imbalance`, `liquidation_pressure_abs_imbalance`.
- Add signal event `signal.liquidation_pressure_imbalance` (code 192, source 95),
  fixed parameters, and predictive claims `CLM-0465` (indicator magnitude) and
  `CLM-0466` (event direction), both pending and not accepted.
- Merge the ELPM 80 mass columns and `distribution.ndjson` into the `liquidity`
  artifact beside existing liquidity columns; ELPM remains optional when the
  v5 `elpm` block is absent and publishes null/empty outputs, never zero.
- Move ELPM report/bundle/service checks from `liquidation-pressure` to
  `liquidity`; remove diagnostic-only selection rejection for the old line.
- Update registry, contracts, relationships, verification maps/tests, generated
  docs/labels/matrices, model identity/catalog docs, and both clients' terms.
- Record a pre-registered development-only model screen for the new claims; if
  data/tooling is unavailable, record the limitation and keep claims pending.
- Release the verified change as the next minor tag `v2.6.0`.

Excluded:

- No claim acceptance, trust grade, model baseline, strategy baseline, or edge
  claim unless a complete pre-registered evaluation supplies the evidence.
- No validation/confirmation partition access, threshold tuning, or new data
  source.
- No change to `price-core` formulas or current `price-core` identity.
- No new dependency, runtime service, command, or schema migration.

## 4. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | `liquidity` owns ELPM; 15 lines remain | Removes separate diagnostic line and its taxonomy | Approved by human instruction |
| D2 | New liquidity model edition `model:liquidity@2026-12-31`; registry `2027-01-05.1` | New claims and artifact identity; prior `model:liquidity@2026-12-17` remains historical | Approved; future registry exception recorded |
| D3 | Existing ELPM 80 mass fields and typed distribution are unchanged | Existing ELPM golden/conservation tests remain the evidence | Approved |
| D4 | Derived pressure readings use 10x scenario, near bands A+B, share of total mass | Deterministic, causal, exact-u128 denominator, null on unavailable/zero | Approved |
| D5 | `signal.liquidation_pressure_imbalance` crosses ±0.10 with direction sign of imbalance | One fixed threshold, no tuning; primary imbalance, reference ±0.10 | Approved |
| D6 | New claims are pending and non-strategy-eligible until evidence acceptance | Honest no-edge posture; no fabricated baseline | Approved |
| D7 | Release after full gate and merged PR as `v2.6.0` | Minor release records the unification and research outcome | Approved by human instruction |

## 5. Acceptance criteria

- AC1. Candidate inventory is 15 lines; no active `liquidation_pressure`
  taxonomy or executable `liquidation-pressure` line remains in generated
  portfolio, strategy registry, model catalog, or clients' model roster.
- AC2. `anchored_price_activity` is active under `liquidity` with four scalar
  outputs and one owned signal event, event 192/source 95, with fixed parameters.
- AC3. Liquidity artifact publishes existing liquidity columns plus the 80 ELPM
  mass columns, four derived readings, ELPM metadata, and separate
  `distribution.ndjson`; without ELPM config mass/readings are null and
  distribution is empty. Mass conservation and deterministic bytes hold.
- AC4. Derived readings and event are causal, deterministic, edge-safe, golden
  tested, and covered by verification evidence; full scoped output matches the
  filtered full-run equivalent for the liquidity slice.
- AC5. Claims `CLM-0465`/`CLM-0466`, contracts, relationships, and registry pass
  governance; both remain pending/not accepted and no baseline changes.
- AC6. Old `model:liquidation-pressure@2026-12-20` is rejected as an unknown
  current model line; historical records/reports remain readable.
- AC7. Full gate passes after tests, format, clippy, docs, labels, verification,
  and client parity; Quant Validator sequential record is written.
- AC8. Changelog and release note exist for `v2.6.0`, PR merges to `main`, tag is
  created and pushed, and task worktree/branches are cleaned.

## 6. Work breakdown

| Phase | Work | Roles | Paths |
|---|---|---|---|
| WP1 | Plan, freeze exception, AI log | Orchestrator | `docs/execution-plans/2026-12-31/`, `docs/governance/2026-12-31/`, `docs/ai-transparency-log/2026-12-31/` |
| WP2 | Registry/code ownership and 15-line unification | Quant Developer + Implementation | `docs/registry/`, `crates/quantrule-model/`, `crates/quantrule-governance/`, `crates/quantrule-backtest/`, `crates/quantrule-app/`, `crates/quantrule-evidence-service/` |
| WP3 | Derived readings, event, claims, artifacts | Quant Developer + Implementation | `crates/quantrule-model/src/{elpm_pressure.rs,events/elpm.rs,timeframe*.rs,portfolio.rs}`, `crates/quantrule-app/src/artifact/model_bundle/`, `crates/quantrule-app/src/artifact/elpm.rs` |
| WP4 | Service/client/doc updates and generated outputs | Implementation + Test Engineer | model-service, shell/web tests, docs architecture/config/model/registry, generated labels/docs/matrices |
| WP5 | Research screen closure and Quant Validator record | Quant Researcher + Quant Validator (sequential same-agent) | `config/research/PROGRAM-2026-12-31-01/`, `docs/governance/2026-12-31/`, `docs/reports/2026-12-31/` |
| WP6 | Full gate, release note, PR/merge, tag, cleanup | Release verifier + Orchestrator | `CHANGELOG.md`, `docs/releases/2026-12-31/v2.6.0.md`, git metadata |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Registry unification | 15 lines, 88 indicators, 188 active events, 466 claims, no active liquidation_pressure | `qr-governance check --checker registry`, `--checker validation`, `--checker model-contracts`, `check --all` | Pass | `governance check ok`; registry 88 indicators, 188 active events, 466 claims, 169 parameters; 15 executable lines | Pass | Code Reviewer (sequential same-agent) | 2026-12-31 | No critical findings; generated tables current |
| V2 | Derived readings/event | causality, golden, determinism, edge, property tests | `cargo test -p quantrule-model --test elpm_pressure`, `--test elpm_scope`; workspace gate | Pass | 2 unit + 2 integration pressure tests and 3 scope tests passed; full workspace tests passed in gate | Pass | Test Engineer (sequential same-agent) | 2026-12-31 | Golden fixture `elpm_pressure_golden.txt`; u128 mass preserved |
| V3 | Liquidity artifact | columns, distribution, optional ELPM, determinism, cache isolation | `cargo test -p quantrule-app --tests`, `--lib` | Pass | app tests passed including liquidity bundle header 103 columns, distribution, deterministic bytes, null/empty no-ELPM, cache isolation; independent five-bundle screen produced 103-column artifacts | Pass | Test Engineer (sequential same-agent) | 2026-12-31 | `price-core` oracle unchanged except version string hash |
| V4 | Service/client surfaces | ELPM report accepts liquidity model identity | model-service, shell, evidence-service, web tests | Pass | model-service 24 unit + 5 ELPM + 8 model tests passed; shell/evidence tests passed in gate; web 397 tests, svelte-check 0/0, Vite build passed | Pass | Test Engineer (sequential same-agent) | 2026-12-31 | Retired line rejected; pending claims remain ineligible |
| V5 | Research closure | pending claims, no fabricated baseline | `PROGRAM-2026-12-31-01`, raw claim/error, manifests, report | Recorded | CELL-01 failed (n=33,138, clusters=215, effect=-0.3920, corr LCB=-0.9530); CELL-02 evaluator stop (no EURUSD-2018 code-192 rows); closed no_edge; claims pending; no baseline | Pass | Quant Validator (sequential same-agent) | 2026-12-31 | Not independent review; no validation access |
| V6 | Full gate | format, clippy, tests, docs, web | `tools/gate.sh` | Pass | `gate passed: full`; fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance `check --all`, svelte-check 0/0, 397 web tests, Vite build | Pass | Release Verifier (sequential same-agent) | 2026-12-31 | Worktree-local `target/gate` |
| V7 | Release | v2.6.0 changelog/note/tag on merged main | `release note --tag v2.6.0`, `contract check`, `check --all`, git tag, GitHub Release | Pass | PR #1867 merged as `d87ccb45`; main CI `53003745014` passed; annotated tag `v2.6.0` pushed at `d87ccb45`; Release run `53005350683` success with composed tier, CVE gate (0 Critical, 47 High, 34 Medium, 9 Low), image digest `sha256:52c13a6e1a4e1e1cde310dcc0d1308cdde16a0c142e8acaf5a13070691df6c02`, SBOM sha256 `4c324c44...`, CVE report sha256 `b8b88e8f...`, and GitHub release verified; `release note` resolves `docs/releases/2026-12-31/v2.6.0.md`, `contract ok`, `check --all` ok | Pass | Release Verifier | 2026-12-31 | Release-note publish guard fixed and fixture-tested; post-release note marked Released |
| V8 | Cleanup | merged task worktrees and local/remote branches removed; immutable tag retained | `qr-governance worktree check`, `git worktree list`, `git branch -a` | Pass | Feature worktree `quant-rule--liquidity-elpm-unification` and local/remote `feat/liquidity-elpm-unification` removed; release-evidence worktree/branch removed after this evidence merge; `v2.6.0` tag retained | Pass | Release Verifier | 2026-12-31 | Performed as part of closure |

## 8. Risks and recovery

- Registry/generated surface drift: run generators/checkers iteratively; do not
  hand-edit generated tables.
- Artifact byte change: only `liquidity` changes; `price-core` and other domain
  artifacts remain unchanged except registry/fingerprint metadata.
- Research overclaim: claims remain pending; no baseline acceptance.
- Rollback: revert the release commit/tag; no data migration is introduced.

## 9. Stop conditions

- A required design choice not covered by D1–D7 (for example an actual accepted
  baseline) requires human direction.
- If ELPM data/tooling for the development screen is unavailable, record the
  limitation and keep claims pending rather than inventing evidence.
