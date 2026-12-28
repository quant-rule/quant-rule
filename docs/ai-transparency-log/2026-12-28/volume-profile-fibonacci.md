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
