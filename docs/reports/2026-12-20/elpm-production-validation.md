# ELPM Production Integration — Quant Validator Record

- Date: 2026-12-20 (UTC)
- Status: Verification record
- Role: Sequential same-agent Quant Validator pass, disclosed as not independent
- Plan: [`docs/execution-plans/2026-12-20/elpm-production-integration.md`](../../execution-plans/2026-12-20/elpm-production-integration.md)
- Claim type: Behaviour Claim
- Scope: Production integration of the diagnostic ELPM line; no claim or baseline acceptance

## 1. Boundary and non-claims

This record verifies that ELPM is registered as the 16th executable candidate
line, computes only in its bound scope, publishes the fixed readings and
separate sparse distribution with exact integer conservation, is exposed through
one shared reporting API to shell and browser, and remains excluded from
strategy selection. It does not accept `CLM-0448`, accept any model baseline,
open `ELPM-CPR-001` Record B, access confirmatory data, or modify the approved
ELPM mathematics or the existing fifteen model lines.

The review was performed sequentially by the same agent in this session. No
independent agent or external human reviewer was available, so this is not an
independent Quant Validator review.

## 2. Reproduction evidence

| Check | Command | Observed |
|---|---|---|
| Development baseline | `git log --oneline -3` and merge record | Development work committed as `fd1022bf` and merged into `main` as `a1785a57` |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| ELPM activity golden | `cargo test -q -p quantrule-model --test elpm_activity_golden` | 2 passed: checked-in golden fixture, causality, determinism, conservation, coverage, null-not-zero edges |
| ELPM scope isolation | `cargo test -q -p quantrule-model --test elpm_scope` | 3 passed: ELPM only in ELPM scope, legacy full path unchanged, existing line outputs identical with/without ELPM settings |
| Application integration | `cargo test -q -p quantrule-app --test elpm_production` | 8 passed: v5 parse/serialization compatibility, selection gate, 80 mass columns, canonical distribution, provenance, cache sensitivity, no partial bundle, flat report variant, strategy v12 rejection |
| Model service | `cargo test -q -p quantrule-model-service --test elpm` | 5 passed: public flat report variant, bundle manifest with distribution, canonical digest coverage, config cache key changes, shared report route available/unavailable semantics, v4 override refusal |
| Shell | `cargo test -q -p quantrule-shell` | Passed; `model elpm` command, deterministic available/unavailable text, JSON contract round-trip, and shared client parity view including `model_elpm` |
| Browser | `cd apps/web && bun run check && bun test && bunx playwright test --project=chromium e2e/programme.e2e.ts` | `svelte-check` 0 errors; 336 tests passed across 54 files; Playwright programme suite 4 passed including ELPM partial and unavailable rendering |
| Re-verification fixes | `cargo test -q -p quantrule-model grid`, `cargo test -q -p quantrule-app` ELPM tests, `cargo run -q -p quantrule-governance -- check --all` | Flat/view schema tokens distinct (`quantrule.elpm-flat-report/v1` vs `quantrule.elpm-report/v1`); grid span bounded before allocation; `distribution.ndjson` mass is a decimal string with `u128::MAX` regression test; governance check ok |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | Passed with no warnings |
| Full gate | `tools/gate.sh` | Passed after re-verification fixes: `gate passed: full` including fmt, clippy, workspace tests, rustdoc, governance, bun check/test/build |

## 3. Artifact and invariant reproduction

- `readings.csv` has the fixed header with 8 base OHLCV identity columns, 6
  availability/coverage/reference/window columns, 70 pressure band fields, 10
  out-of-range accounting fields, and `available_at` (95 columns total; 80
  mass-output fields).
- `distribution.ndjson` is the separate canonical sparse stream; records are
  ordered by timeframe, bar, side (long then short), scenario (5x, 10x, 20x,
  50x, 100x), and signed bin index, and duplicate/zero-mass records are
  rejected.
- For every available bar, side, and scenario, the seven readings sum to the
  source total mass, and in-grid distribution mass plus out-of-range accounting
  equals the same total in exact `u128` integers.
- Unavailable bars carry null readings and accounting and no distribution rows,
  never zero. Partial destination coverage is explicit in both the artifact and
  the reporting API.
- `provenance.json` records the grid identity/hash, price scale, mass scale,
  per-timeframe lookback, ELPM artifact/distribution schemas, model version,
  and complete computation identity; the bundle cache key changes on ELPM grid,
  mass-scale, and lookback changes, while unaffected model lines retain their
  dependency identity.
- The model-service flat report variant carries the latest-bar ELPM summary
  under schema `quantrule.elpm-flat-report/v1` and a `distribution.ndjson`
  reference, never the inline distribution; the shared reporting API remains
  `quantrule.elpm-report/v1`.
- Distribution `pressure_mass_units` is serialized as a decimal string so exact
  `u128` mass units survive JSON transport; the grid span is rejected above
  `MAX_GRID_BOUNDARIES` before allocation.
- Strategy v12 rejects `model:liquidation-pressure@2026-12-20` because its only
  claim (`CLM-0448`) is diagnostic and no accepted baseline exists.

## 4. Residual risks and limitations

- Independent review was not available; this pass is disclosed as sequential
  same-agent validation and must not be represented as independent review.
- Record B values remain unregistered and no confirmatory or validation
  partition was accessed.
- The registry version bump to `2026-12-20.1` changes provenance registry labels
  for newly produced bundles as expected; existing model values, artifact
  shapes for the fifteen existing lines, and accepted baseline
  `MODEL-2026-12-15-01` remain unchanged under the regression tests.
- No live gateway or external network run was performed; service and client
  coverage uses the in-process transport fakes and deterministic fixtures.
