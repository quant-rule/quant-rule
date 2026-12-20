# ELPM Production Integration — Agentic Execution Plan

- Date: 2026-12-20 (UTC)
- Status: Verified
- Approved: Human, 2026-12-20 (UTC), instruction `Approve the ELPM production integration plan all is aproved complete this now`
- Claim type: Behaviour Claim
- Workflows: Requirements & Design + Execution Plan + Model Change + Model Research
- Parent: ELPM-RD-001; Record B ELPM-CPR-001 remains incomplete.
- AI log: `docs/ai-transparency-log/2026-12-20/elpm-production-integration.md`

## 1. Intent

Integrate ELPM into the production model system as the 16th executable candidate line, with the same model configuration, scoped computation, artifact, model-service, bundle, canonical-digest, and reporting treatment as the existing lines.

The integration makes ELPM available for model computation and diagnostic research. It must not make ELPM strategy-eligible: no claim is accepted, no baseline is accepted, and Record B remains frozen until development-derived values are registered.

## 2. Current state

- The development-only implementation is merged as the verified baseline (`feat/elpm-development`). Its full gate passed.
- The production portfolio generates 15 lines from `docs/registry/indicators.json`; `build.rs`, `portfolio.rs`, and `scope.rs` assume that set.
- Indicator contracts expose scalar per-bar readings; no production typed sparse output exists.
- `ModelRun` and `TimeframeModel` publish flat readings; domain artifacts use fixed CSV columns and events.
- `model.json` is `quantrule.model/v4`; ELPM grid, lookback, and scale parameters are not parsed.
- The model service delegates bundle construction to the application bundle writer.
- Approved ELPM contract, Record A, mass contract, and development implementation exist; Record B is incomplete.

## 3. Scope

### Included

- Register the 16th line, its taxonomy, executable status, typed sparse indicator output, ownership, and diagnostic claim records.
- Add ELPM configuration to a backward-compatible model config schema.
- Compute ELPM within scoped model runs and integrate it into the average model-run and artifact paths.
- Add the ELPM artifact, separate distribution output, provenance, model-service bundle, cache identity, and canonical digest.
- Add the ELPM reporting read surface and browser/shell representation with parity.
- Add model-service, artifact, causality, determinism, golden, edge, cache, and strategy-boundary tests.
- Produce the Quant Validator reproduction record, documentation, changelog, AI log, and full-gate evidence.

### Excluded

- Accepting any ELPM claim or model baseline.
- Strategy v12 eligibility, strategy research, confirmatory access, or Record B completion.
- Changing the approved model mathematics, conservation rules, output semantics, or existing 15 model lines.
- Threshold-crossing events.

## 4. Decisions and approval gates

| ID | Decision | Recommendation | Status |
|---|---|---|---|
| D1 | Model line name and freeze identity | Line `liquidation-pressure`; human assigns the UTC freeze date as `model:liquidation-pressure@YYYY-MM-DD` — approved as `model:liquidation-pressure@2026-12-20` | Approved |
| D2 | Typed sparse output registration | Add an additive typed-output declaration to the registry; existing scalar contracts remain unchanged | Approved |
| D3 | Registry version | Bump the registry version and regenerate all checked-in counts, docs, fixtures, and provenance expectations | Approved |
| D4 | Model config schema | Add `quantrule.model/v5` with optional `elpm` block; keep v4 readable and ELPM disabled when absent | Approved |
| D5 | ELPM config scope | Global immutable grid, price scale, and mass scale; per-timeframe lookback; all parameters validated before compute | Approved |
| D6 | Artifact contract | Separate ELPM artifact schema with `readings.csv` and `distribution.ndjson`, both in the model bundle manifest | Approved |
| D7 | Reporting contract | One shared ELPM reporting API; shell and browser consume it. Command `model elpm <data_version> <config_id> --timeframe <code> [--bar <integer>]`; endpoint `GET /model/elpm/report` | Approved |

## 5. Work packages

Each work package is a separate sub-issue, branch, and green PR in this order.

| WP | Deliverable | Owner roles | Main paths | Depends on |
|---|---|---|---|---|
| WP0 | Commit and merge the verified development baseline under separate authorization | Orchestrator, Code Reviewer | Existing development worktree | Commit/merge approval |
| WP1 | Registry, typed output, 16th line, taxonomy, ownership, diagnostic claim records, version/count updates | Architect, Quant Developer, Implementation, Test | `docs/registry/*`, `crates/quantrule-governance/src/checks/registry.rs`, `crates/quantrule-model/build.rs`, `portfolio.rs`, `scope.rs` | WP0, D1–D3 |
| WP2 | Model config v5, ELPM settings parsing/serialization, validation, selection gates | Implementation, Test | `crates/quantrule-app/src/config/model*.rs`, model config docs, `quantrule-model/src/input.rs` | WP1, D4–D5 |
| WP3 | Scoped ELPM computation inside the model engine | Quant Developer, Implementation, Test | `crates/quantrule-model/src/{activity,elpm,elpm_artifact,grid,mass,price,timeframe,scope}.rs`, model config propagation | WP2 |
| WP4 | ELPM artifact, model-service bundle, manifest, cache, canonical digest, flat report variant | Implementation, Test | `crates/quantrule-app/src/artifact/model_bundle/*`, `crates/quantrule-model-service/*`, `quantrule-api`, service API | WP3, D6 |
| WP5 | Reporting API and browser/shell parity | Implementation, frontend, Test | API contracts, model service read route, gateway, shell command, browser view | WP4, D7 |
| WP6 | Quant Validator reproduction, review, docs, changelog, full gate, plan verification | Quant Validator, Code Reviewer, Release verifier | Validation record, docs, `CHANGELOG.md`, plan table | WP1–WP5 |

### WP1 — Registry and ownership

- Register `anchored_price_activity` as a diagnostic shared indicator with a typed sparse output contract. The output contract declares the distribution schema, signed bin index, mass units, ordering, uniqueness, availability, and grid binding.
- Add a diagnostic claim/contract/relationship record required by the registry. It must not carry accepted evidence, a grade that permits strategy selection, or a baseline.
- Add the new taxonomy and line to the model catalog, executable-line list, ownership tables, dependency fingerprints, and scoped computation.
- Bump the registry version and regenerate `indicators.md` and every count/fixture/provenance expectation that embeds the registry version.
- Update all explicit 15-line assumptions and verify the 15 existing lines retain their identities, outputs, and baselines.

### WP2 — Configuration

- Add a model config schema version carrying an optional ELPM block. Existing v4 configs remain valid and never compute ELPM.
- Validate positive lookback and scales, valid signed index range, anchor and multiplier, price precision, representative validity, and grid consistency across timeframes.
- Selecting the ELPM line without an ELPM config block is an explicit configuration error.
- Preserve config hashing: the model input hash automatically covers the new settings.

### WP3 — Engine

- Add ELPM settings to the model input configuration and an optional ELPM output to the per-timeframe model.
- Compute ELPM only when the bound `ComputeScope` includes the ELPM line or its indicator. Existing 15 lines and the legacy full computation must remain unchanged.
- Adapt canonical `Candle` inputs with canonical timestamp and availability semantics.
- Reuse the already-tested mass, grid, activity, pressure, and artifact-row modules; no duplicate formulas.
- Add checked overflow handling and exact conservation at every available bar.

### WP4 — Artifact and service

- Add a line-specific bundle renderer producing the fixed 80 mass-output columns and the separate sparse distribution file with canonical ordering.
- Record grid identity/hash, price and mass scales, lookback, configuration, and computation identity in provenance.
- Include the distribution file in the manifest, content addressing, bundle cache identity, and canonical digest.
- Add a flat ELPM report variant for the model service; it carries summary and references, not an inline distribution.
- Ensure a failed or missing distribution blocks publication; no partial artifact is visible.

### WP5 — Reporting

- Define one shared API response: as-of bar, model/timeframe/grid metadata, reference close, availability, coverage, out-of-range accounting, and in-grid distribution rows.
- The shell and browser must consume that response without recalculating allocation, leverage transforms, grid lookup, or aggregation.
- Render partial coverage explicitly; unavailable bars show no data, not zero.
- No strategy selector exposes ELPM.

### WP6 — Verification and closure

- Quant Validator independently reproduces development and production artifacts from the recorded fixture and configuration.
- Verify no existing model output/digest changed and no accepted baseline or strategy surface changed.
- Update plan evidence, docs, changelog, and AI log. Run the full gate last.

## 6. Acceptance criteria

- ELPM is the 16th executable candidate line and appears in generated ownership, catalog, and model service.
- The typed sparse output and diagnostic claim are registered without granting strategy eligibility.
- A v5 model config can run ELPM; a v4 config behaves exactly as before.
- An ELPM-scoped run produces the fixed 80-column artifact and separate distribution with exact conservation and coverage semantics.
- Existing model outputs, bundle bytes for their artifacts, and accepted baselines are unchanged.
- ELPM bundles are deterministic, content-addressed, cache-sensitive to ELPM configuration/grid/mass changes, and included in canonical digest.
- Shell and browser show the same ELPM reporting data with parity.
- Strategy selection rejects ELPM until a claim and baseline are accepted.
- Full gate and Quant Validator evidence pass.

## 7. Verification strategy

Focused commands:

```text
cargo run -q -p quantrule-governance -- registry --write
cargo run -q -p quantrule-governance -- check --all
cargo test -q -p quantrule-governance registry
cargo test -q -p quantrule-model
cargo test -q -p quantrule-app
cargo test -q -p quantrule-model-service
cargo test -q -p quantrule-gateway
cargo test -q -p quantrule-shell
tools/gate.sh
```

Tests must include the in-process transport fake, no external network, deterministic fixtures, canonical digest comparisons, and model-service integration. The Quant Validator is read-only; if no independent agent is available, sequential role passes must be disclosed and are not called independent review.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| PI-01 | Development baseline | Development work committed and merged before integration | Merge record | Pass | Commit fd1022bf merged into main as a1785a57; integration worktree branched from merged main | Pass | Sequential Code Reviewer pass (not independent) | 2026-12-20 | WP0 approved by human instruction |
| PI-02 | Typed output schema | Additive typed sparse output contract registered; existing scalar contracts unchanged | Registry schema tests and governance check | Pass | anchored_price_activity output_contract validated by governance check --all; all 86 prior indicator definitions unchanged | Pass | Sequential self-check (not independent) | 2026-12-20 | D2 |
| PI-03 | Indicator registration | anchored_price_activity active diagnostic with grid, mass, ordering, availability, and claim records; no accepted strategy grade | Registry check and focused tests | Pass | Registered as code 87, role diagnostic, claims empty, and CLM-0448 diagnostic not accepted; governance check --all ok | Pass | Sequential self-check (not independent) | 2026-12-20 | No threshold events |
| PI-04 | 16th line | liquidation-pressure generated as 16th candidate line with taxonomy, ownership, dependency fingerprint, and executable status | Portfolio and model tests | Pass | Portfolio reports 16 unique lines and 87 indicators; affected_models_by_indicator_change returns only liquidation-pressure; existing 15 lines unchanged | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-05 | Registry version | Version bumped; generated docs, counts, fixtures, and provenance references agree | registry --write; governance check; full diff review | Pass | Registry 2026-12-20.1; 87 indicators, 174 active events, 448 claims, 152 parameters; indicators.md, verification matrices, labels, program validation-manifest hash, counts and docs reconciled; governance check --all ok | Pass | Sequential self-check (not independent) | 2026-12-20 | High blast radius handled |
| PI-06 | Config compatibility | quantrule.model/v5 parses optional ELPM block; v4 remains readable and byte-equivalent in existing tests | Config parser and round-trip tests | Pass | model_v5 tests parse and round-trip ELPM; v4 configs remain readable with ELPM disabled and existing v4 effective serialization unchanged | Pass | Sequential self-check (not independent) | 2026-12-20 | D4 |
| PI-07 | Config validation | Invalid scales, lookback, index range, anchor, multiplier, precision, and cross-timeframe grid mismatch fail explicitly | Config negative tests | Pass | model_v5 negative tests reject zero scales, inverted range, non-positive anchor, multiplier <= 1, zero or missing lookback, and an unbounded `i32::MIN..=i32::MAX` range; `MAX_GRID_BOUNDARIES` rejects excessive spans before allocation and `ElpmSettings` validates grid, representatives, and scenario destinations before compute | Pass | Sequential self-check (not independent) | 2026-12-20 | No silent defaults; re-verified 2026-12-20 |
| PI-08 | Line selection gate | Selecting ELPM without ELPM config fails; selecting other lines does not require ELPM config | Run-config tests | Pass | elpm_production selecting_elpm_without_config_is_an_explicit_error and model-service v4 override refusal passed; trend v5 config without entering ELPM path unchanged | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-09 | Scoped compute | ELPM computes only when its line or indicator is bound; all existing line outputs and digests unchanged | Scoped-vs-full and legacy regression tests | Pass | elpm_scope tests pass: ELPM only in ELPM scope, non-ELPM bound scope and legacy full path have no ELPM output, trend outputs identical with and without ELPM settings | Pass | Sequential self-check (not independent) | 2026-12-20 | Includes price-core |
| PI-10 | Candle adaptation | Canonical bars preserve timestamps, missing volume, and complete-window semantics | Model tests | Pass | ActivityInput adapts canonical Candle; timestamps and missing volume are preserved; unavailable windows and missing volume are explicit | Pass | Sequential self-check (not independent) | 2026-12-20 | No independent ingestion |
| PI-11 | Causality | Appending or changing later bars never changes earlier ELPM or activity outputs | Prefix causality tests | Pass | elpm_activity_golden prefix and extended-series assertions and elpm_scope tests pass | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-12 | Determinism | Repeated, reordered-map, and split computations produce identical output | Determinism tests | Pass | Repeated activity and pressure series equal; deterministic bundle bytes equal in elpm_production; sorted BTreeMap outputs and canonical NDJSON | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-13 | Golden fixture | Checked-in ELPM and activity fixture matches generated values | Golden tests | Pass | crates/quantrule-model/tests/fixtures/elpm_activity_golden.txt matches anchored_price_activity_row_contract; golden and edge tests passed | Pass | Sequential self-check (not independent) | 2026-12-20 | Fixture checked in deliberately |
| PI-14 | Edge cases | Empty, short window, missing volume, zero volume, grid edge, sub-quantum, overflow, and unavailable coverage behave as specified | Edge tests | Pass | Model and app edge assertions cover empty, short window, missing volume, zero volume, out-of-range source, sub-quantum, overflow, partial coverage, and unavailable nulls; no zero substitution | Pass | Sequential self-check (not independent) | 2026-12-20 | Null not zero |
| PI-15 | Conservation | Distribution and reading equations hold exactly in u128 for every available bar, side, and scenario | Property and artifact tests | Pass | elpm_conservation_coverage_and_bounds checks seven-band sums and in-grid plus out-of-range sums against source total for every available bar, side, and scenario | Pass | Sequential self-check (not independent) | 2026-12-20 | No double count |
| PI-16 | Artifact shape | readings.csv has fixed 80 mass fields and required metadata; distribution is separate canonical NDJSON | Artifact schema tests | Pass | elpm_production sees 95-column header with 8 base + 6 metadata + 80 mass + available_at; distribution.ndjson canonical, unique, positive, separate from readings; `pressure_mass_units` is a decimal string preserving exact `u128` mass, with a `u128::MAX` regression test | Pass | Sequential self-check (not independent) | 2026-12-20 | D6; re-verified 2026-12-20 |
| PI-17 | Provenance | Grid hash, scales, lookback, config, model version, and computation identity recorded | Bundle and provenance tests | Pass | provenance config.elpm records schema, artifact and distribution schemas, grid hash and counts, price and mass scales, lookbacks; computation_identity records output schema and parameters hash covers ELPM config | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-18 | Model-service bundle | ELPM bundle builds through service path; manifest lists readings, distribution, events, provenance | Model-service integration test | Pass | model-service ELPM bundle test returns manifest artifacts distribution.ndjson, events.csv, provenance.json, readings.csv; stored bytes hash matches | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-19 | Repeat submission | Two equivalent model submissions produce one canonical digest and identical distribution bytes | Service integration test | Pass | Repeat model-service bundle and compute requests return equal manifest, artifact_id, object key, and bytes | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-20 | Digest inclusion | Canonical digest includes distribution output and changes when it changes | Digest tests | Pass | model-service test compares canonical_digest with and without distribution.ndjson and with changed distribution hash; artifact_id covers manifest distribution entry | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-21 | Cache invalidation | ELPM config, grid, mass-scale, or indicator revision changes cache key; unrelated lines do not | Selective-cache tests | Pass | App test changes mass-scale and grid settings and sees cache_key move; affected_models_by_indicator_change returns only liquidation-pressure; unrelated lines unchanged | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-22 | No partial publish | Failed computation or missing distribution leaves no visible succeeded artifact | Failure tests | Pass | App missing-output test leaves no bundle directory; model-service refused v4 ELPM override leaves object keys unchanged | Pass | Sequential self-check (not independent) | 2026-12-20 |  |
| PI-23 | Flat report | Model service returns ELPM report variant with summary and distribution reference | API and service tests | Pass | Model-service compute object flat_report.timeframes[0].elpm has schema `quantrule.elpm-flat-report/v1`, 70 readings, 10 accounting fields, distribution_reference; no inline distribution; non-ELPM reports omit elpm key | Pass | Sequential self-check (not independent) | 2026-12-20 | No inline huge distribution; flat/view schema tokens distinct after re-verification |
| PI-24 | Reporting API | Shared response exposes as-of bar, grid, coverage, close, accounting, and in-grid rows | API contract tests | Pass | quantrule-api ElpmReportView round-trip and model-service report route tests pass for available and unavailable bars with null mass values; shared view schema remains `quantrule.elpm-report/v1` and shell/browser parity fixture carries the same report | Pass | Sequential self-check (not independent) | 2026-12-20 | D7 required; re-verified 2026-12-20 |
| PI-25 | Shell parity | Shell command consumes shared API and prints deterministic output for available and partial bars | Shell tests | Pass | Shell model_elpm tests cover available partial, unavailable null-not-zero, JSON round-trip, query bindings; cargo test -q -p quantrule-shell passed | Pass | Sequential self-check (not independent) | 2026-12-20 | Command model elpm approved |
| PI-26 | Browser parity | Browser renders same API response and coverage status without recalculation | Browser and parity tests | Pass | Shared client parity view now includes `model_elpm` fetched from the same fixture and compared across shell and browser; Playwright `programme.e2e.ts` renders available/partial and unavailable states in `ElpmReportPanel.svelte`; models.test.ts verifies exact route and query; svelte-check 0 errors; bun test 336 passed; Playwright programme suite 4 passed | Pass | Sequential self-check (not independent) | 2026-12-20 | No strategy selector exposes ELPM; re-verified 2026-12-20 |
| PI-27 | Strategy exclusion | Unaccepted ELPM claim cannot be selected by strategy v12; existing strategies and baselines unchanged | Strategy boundary tests | Pass | strategy_v12_rejects_the_unaccepted_elpm_line passed; evidence catalog shows 0 eligible claims; existing model and baseline tests pass | Pass | Sequential self-check (not independent) | 2026-12-20 | Diagnostic only |
| PI-28 | Record boundary | Record B remains incomplete; no confirmatory partition or claim acceptance opened | Record and plan review | Pass | CLM-0448 accepted status remains not_accepted with no validation results; ELPM-CPR-001 remains incomplete; no confirmatory access | Pass | Sequential self-check (not independent) | 2026-12-20 | No scope creep |
| PI-29 | Quant Validator | Independent or disclosed sequential reproduction matches artifacts and reports residual risks | Validator record | Pass | docs/reports/2026-12-20/elpm-production-validation.md records disclosed sequential same-agent verification with reproduction evidence and residual risks | Pass | Sequential same-agent Quant Validator pass (not independent; disclosed) | 2026-12-20 | Required before merge |
| PI-30 | Full gate | Scoped and full gates pass after all changes | tools/gate.sh | Pass | tools/gate.sh passed after re-verification fixes: gate passed full with local target/gate; cargo fmt, clippy -D warnings, workspace tests, rustdoc -D warnings, governance check --all, bun check, bun test 336, vite build all passed; Playwright programme suite 4 passed separately | Pass | Sequential self-check (not independent) | 2026-12-20 | Final evidence; re-verified 2026-12-20 |
| PI-31 | Documentation | Model, registry, config, reporting, changelog, and AI log updated | Governance and doc checks | Pass | Model contracts, registry README/history, registry version, config model-portfolio, architecture docs (including 16-line inventory), HTTP API, generated command tables, CHANGELOG, AI transparency log, and validator record updated; all 87 indicators / 448 claims / 104 commands references reconciled; governance check --all ok | Pass | Sequential self-check (not independent) | 2026-12-20 | No stale 15-only text; re-verified 2026-12-20 |

Re-verification on 2026-12-20 found and fixed five integration gaps: the flat
and view ELPM report schemas shared one token; the 16th line was missing from
two living inventories and several counts/commands were stale; browser coverage
lacked a rendered component test and ELPM client-parity fixture; extreme grid
ranges were not bounded before allocation; and `distribution.ndjson` serialized
`u128` mass as a raw JSON number. The fixes are covered by the re-verified rows
above.

## 8. Risks and recovery

- **Registry version blast radius:** changing the version affects provenance and fixtures across the workspace. Handle it in WP1 alone; regenerate deliberately and review the full diff.
- **Artifact compatibility:** existing model bundles must remain byte-identical for their artifacts. Compare canonical digests before/after and never alter generic readers without ELPM-specific tests.
- **Distribution size:** do not compute or store ELPM distributions in non-ELPM runs; keep the sparse stream separate and bounded by registered window/scenario rules.
- **Strategy leakage:** do not add ELPM claims as accepted or grade A/B; add negative strategy-selection tests proving it remains excluded.
- **Configuration ambiguity:** do not invent frozen parameters. Missing ELPM config must fail rather than use an unregistered default.
- **Reporting scope:** if the command contract is not approved, WP5 stops; model integration remains diagnostic and incomplete until parity is delivered.

## 9. Stop conditions

Stop and request human direction if:

- the line name or freeze identity is not approved;
- the registry version/count changes alter an existing accepted baseline unexpectedly;
- the typed output cannot be added without changing existing scalar indicator semantics;
- a required command/API contract for reporting is not approved;
- ELPM would become strategy-eligible without an accepted claim;
- any existing model artifact digest changes;
- Record B or confirmatory data becomes necessary;
- set-out scope requires modifying the approved ELPM mathematics;
- Quant Validator cannot reproduce the artifact or the full gate remains red.
