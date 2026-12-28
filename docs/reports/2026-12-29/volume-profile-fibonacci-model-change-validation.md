# Volume Profile and Fibonacci Model Change — Validation Record

- Date: 2026-12-29 (UTC)
- Model: `model:price-core@2026-12-30`
- Registry: `2026-12-29.2`
- Plan: [`volume-profile-fibonacci.md`](../../execution-plans/2026-12-28/volume-profile-fibonacci.md)
- AI log: [`volume-profile-fibonacci.md`](../../ai-transparency-log/2026-12-28/volume-profile-fibonacci.md)
- Validator: sequential same-agent review (not independent)

## Scope

Validated the in-place revision of `volume_profile` (12) and `fibonacci` (48):
range-aware volume allocation, London-session developing and three-session
composite profiles, HVN/LVN nodes, bounded naked prior-session POCs, primary and
minor-secondary Fibonacci legs, extensions, confluence, lifecycle invalidation,
and confirmed reaction/break events. No strategy, execution, portfolio, or
validation claim was changed or accepted.

## Reproduction and commands

| Check | Command | Observed |
|---|---|---|
| Formatting | `cargo fmt --all` | Clean |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | Passed with no warnings |
| Workspace tests | `cargo test --workspace --no-fail-fast` | Passed; no failures |
| Full gate | `tools/gate.sh` | `gate passed: full` including rustdoc, governance checkers, web checks, and build |
| Governance | `qr-governance check --all` | `governance check ok` |
| Model-focused tests | `cargo test -p quantrule-model` | Passed unit/integration, causality, determinism, edge, golden, and property tests |
| Identity and golden lock | `qr-governance check --checker model-identity` | Passed with new edition/registry and updated golden digest |

## Findings and limitations

- New scope that agrees with the rolling profile is suppressed by the
  occurrence-uniqueness guard so the same source/bar/direction/value is never
  published under two event codes.
- Session bucketing uses the declared bar-start timestamp convention; the
  close/open convention test passes.
- Golden fixtures, model lock, coupled-worker digest, v5 digest, and model-service
  oracle were updated deliberately for the new reading/event surface.
- Claims `CLM-0451`..`CLM-0462` remain `pending`; no validation or confirmation
  partition was opened and no edge or baseline acceptance is claimed.
- This record is a sequential same-agent pass, not an independent human or
  separate-model Quant Validator. Human review remains required.

## Remediation pass — 2026-12-28 (UTC)

The post-merge review found specification deviations and missing evidence in the
first implementation. The following corrections were made on branch
`fix/volume-profile-fibonacci-remediation`:

- Include a qualifying POC in HVN/LVN; require an available prior close inside
  `[VAL, VAH]` for VAH/VAL acceptance; require positive ATR for ATR-dependent
  profile tests and naked-POC touches.
- Null all primary Fibonacci levels including `fib_origin` on invalidation;
  gate confluence on an active primary leg; emit invalidation once per leg using
  an internal leg identity; add formula/confluence unit tests and reaction-window
  cancellation tests.
- Fix the skipped `fib_secondary_500` row-contract column; add a multi-session
  profile golden, contract tests for conservation/session/composite/naked POC/
  causality/determinism/edge cases, complete contract documentation, and
  generated `fib_leg_states` labels.
- Regenerate deliberate fixtures and digests: model lock
  `sha256:101400ed…`, model-service oracle `sha256:b9641042…`, coupled run
  `sha256:57e32c71…`, v5 run `sha256:4f9b979a…`.

Observed results: `cargo test -p quantrule-model --test
volume_profile_fibonacci_contract` passed 9 tests; the focused event unit suite
passed 25 tests; `cargo clippy --workspace --all-targets -- -D warnings` passed;
`qr-governance check --all` reported `governance check ok`; `tools/gate.sh`
reported `gate passed: full`. Claims remain pending, and this remains a
sequential same-agent record rather than an independent Quant Validator review.
