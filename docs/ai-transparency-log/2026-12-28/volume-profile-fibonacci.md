# AI Transparency Log — Volume Profile and Fibonacci Model Change

- Date: 2026-12-29 (UTC); plan directory 2026-12-28
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Plan: [`volume-profile-fibonacci.md`](../../execution-plans/2026-12-28/volume-profile-fibonacci.md)
- Workflow: Model Change + Execution Plan
- Claim type: Behaviour Claim

## Intent and boundary

Implement the human-approved in-place revision of `volume_profile` and
`fibonacci` in a dedicated worktree: range-aware volume allocation, London
session developing and three-session composite profiles, HVN/LVN nodes, bounded
naked prior-session POC tracking, primary and minor-secondary Fibonacci legs,
extensions, confluence, lifecycle invalidation, and confirmed reaction/break
events. Freeze `model:price-core@2026-12-30` / registry `2026-12-29.2`. No
strategy rule, edge claim, validation run, baseline acceptance, new dependency,
or external data was added.

## Verification and evidence

- Implemented the new reading columns and event detectors in
  `crates/quantrule-model/src/readings/extended/{profile,fibonacci}.rs` and
  `crates/quantrule-model/src/events/extended/{profile,fibonacci}.rs`, with
  configuration, event codes, output-column wiring, provenance fields, and
  timestamp-convention-aware session bucketing.
- Added twelve events (codes 180..191), twelve fixed parameters, and twelve
  appended validation claims `CLM-0451`..`CLM-0462` with contracts and
  relationships; all remain `pending`. Updated generated registry tables,
  verification manifest/matrices, labels, and artifact headers.
- Added focused tests in `crates/quantrule-model/tests/profile_fibonacci_extended.rs`
  and `crates/quantrule-model/src/events/extended/tests/profile_fib_extended.rs`;
  regenerated the extended readings and event fixtures deliberately and kept
  causality/determinism/edge property tests green.
- Updated `model:price-core@2026-12-30` / registry `2026-12-29.2` identity pins,
  golden lock digest, simulation entry pins, model bundle headers, and the
  deliberate coupled/v5 golden digests (`sha256:55257f04…` and
  `sha256:8346d6ae…`).
- Commands: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace --no-fail-fast`, `qr-governance
  registry --write`, `labels generate --write`, `verification build`, and
  `qr-governance check --all`; the full gate result is recorded in the plan's
  verification table.
- No human or independent validation is claimed; all role review passes were
  sequential same-agent passes and are disclosed as not independent.

## Learning

- The new scoped profile events can coincide with rolling-profile events at
  identical levels; adding an occurrence-uniqueness guard kept the no-double-
  counting rule intact instead of publishing one observation twice.
- Session bucketing must use the declared bar-start timestamp convention;
  passing the timeframe and convention into the extended compute path removed a
  close/open convention divergence that the timestamp-convention test exposed.
- Naked-POC count was initially left null before any session existed; computing
  it on every bar as a valid zero preserved causality for prefixes.
- Claims and contracts are historical records: new behavior is appended as new
  claims/edition rather than rewriting the frozen 2026-12-29 edition.

## Remediation pass (2026-12-28 UTC)

A read-only audit of the merged implementation found correctness and evidence
gaps. The human approved remediation (`aprove proceed`) in a dedicated worktree
(`quant-rule--volume-profile-fibonacci-fix`, branch
`fix/volume-profile-fibonacci-remediation`).

### Implemented corrections

- `volume_profile`: a qualifying POC is now included in HVN/LVN; value-area
  acceptance requires an available prior close inside `[VAL, VAH]`; all
  ATR-dependent tests and naked-POC touches require positive ATR instead of
  substituting zero; allocation is factored through a tested helper; HVN/LVN,
  session/composite, naked-POC lifecycle, re-arm, missing-ATR, causality, and
  determinism tests were added.
- `fibonacci`: invalidated legs now publish null `fib_origin` as well as null
  retracement/extension levels; confluence requires an active primary leg;
  internal leg identities guarantee one invalidation event per leg even when a
  replacement leg invalidates on its confirmation bar; formula, confluence mean/
  tie, reaction-window, cancellation, missing-ATR, and causal tests were added.
- Evidence and docs: fixed the skipped `fib_secondary_500` row-contract column;
  added a multi-session golden fixture (`profile_session_golden.csv`), the
  detailed contract `docs/model/2026-12-30/volume-profile-fibonacci.md`, corrected
  stale counts/README descriptions, and added generated `fib_leg_states` labels.
  Golden lock and deliberate model/coupled/v5 digests were regenerated.

### Verification and evidence

- `cargo test -p quantrule-model --test volume_profile_fibonacci_contract`: 9 passed.
- `cargo test -p quantrule-model --lib profile_fib_extended`: 25 passed.
- `cargo check -p quantrule-shell` and `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.
- `tools/gate.sh`: `gate passed: full` (see the plan verification table for the
  final run).
- Updated deliberate digests: model golden lock `sha256:101400ed…`, model-service
  oracle `sha256:b9641042…`, coupled run `sha256:57e32c71…`, v5 run
  `sha256:4f9b979a…`.

### Limitations

Claims `CLM-0451`..`CLM-0462` remain pending. This remediation is still a
sequential same-agent pass, not independent Quant validation; human review and
an independent reproduction remain required. No edge or baseline is claimed.


## Post-merge audit remediation pass (2026-12-28 UTC)

A second read-only audit of the merged tree found two code gaps and stale
edition/evidence records. The human approved remediation (`aprove proceed`) in
`../quant-rule--volume-profile-fibonacci-audit-remediation` on branch
`fix/volume-profile-fibonacci-audit-remediation`.

### Implemented corrections

- `level.profile_vah_test` and `level.profile_val_test` now test the previous
  bar's high/low against the tolerance band instead of the previous bar's whole
  range crossing the level; added regression tests for both event re-arms.
- Added and wired `ExtendedEventConfig` setters from `ExtendedConfig` for
  `profile_test_atr`, `profile_acceptance_bars`, `fib_reaction_bars`,
  `fib_reaction_atr`, `fib_break_atr`, and `fib_confluence_atr`; added a scoped
  regression test proving a configured one-bar Fibonacci reaction window reaches
  the detector.
- Updated all seven current `config/examples/*/run.json` edition pins, the
  config loader test, the README current-contract link, the roles reference,
  and the model-service oracle comment to `model:price-core@2026-12-30`.
- Added the new contract, golden, formula, and edge tests to the verification
  evidence map and regenerated the verification manifest/matrix.
- Regenerated the extended event fixture deliberately: diff review showed only
  eight added events (two VAH tests, six VAL tests), no removals or value
  changes; updated the model golden lock to `sha256:789c985f…`.

### Verification and evidence

- `cargo test -p quantrule-model --lib profile_fib_extended`: 27 passed.
- `cargo test -p quantrule-model --test scoped_domain_artifacts extended_configuration_reaches_the_fibonacci_reaction_window`: passed.
- `cargo test -p quantrule-app --lib config::tests::the_example_config_loads_and_resolves`: passed.
- `cargo test -p quantrule-model`: 709 library tests plus integration tests passed after deliberate fixture regeneration.
- `cargo test -p quantrule-model-service --test model --test bundle`: 13 passed.
- `cargo test -p quantrule-app --lib artifact::`: 57 passed.
- `qr-governance check --all`: `governance check ok`.
- `cargo fmt --all -- --check`: clean.
- `tools/gate.sh`: `gate passed: full` with fmt, clippy, workspace tests, rustdoc, governance, and web checks/build.
- Remaining verification details are recorded in the plan's section 6 verification table.

### Limitations

Claims `CLM-0451`..`CLM-0462` remain pending. This pass is a sequential
same-agent review, not an independent Quant Validator reproduction, and no
edge or baseline is claimed.
