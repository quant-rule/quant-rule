# REM-02 ELPM Grid Bounds and Boundary Formula — Quant Validator Record

- Date: 2026-12-21 (UTC)
- Status: Verification record
- Role: Sequential same-agent Quant Researcher / Quant Developer / Quant Validator pass, disclosed as not independent
- Plan: [`docs/execution-plans/2026-12-21/whole-project-audit-remediation.md`](../../execution-plans/2026-12-21/whole-project-audit-remediation.md)
- Issue: [#1763](https://github.com/quant-rule/quant-rule/issues/1763)
- Findings: `AUD-2026-12-21-05`, `AUD-2026-12-21-06`
- Claim type: Behaviour Claim
- Scope: Contract restoration for the ELPM grid; no claim or baseline acceptance

## 1. Contract ruling and boundary

The contract in [`docs/model/2026-12-20/elpm.md`](../../model/2026-12-20/elpm.md)
defines registered boundaries as `B(k) = Q(A * r^k)` for `k_min..=k_max`, with
deterministic quantization `Q`. Option A of both findings was implemented:

- `PriceGrid::build_anchored` rejects any range whose anchor generation distance
  `max(|k_min|, |k_max|)` exceeds `MAX_GRID_BOUNDARIES` before allocation or
  iteration, so a small span far from the anchor cannot walk billions of steps.
- Each boundary is computed directly from the anchor using deterministic
  binary64 exponentiation by squaring (multiplication only for positive indices,
  one division for negative indices) and one quantization; no boundary is
  derived by quantizing from a neighbour.
- The existing support for an anchor outside the registered range is preserved;
  audit option B (requiring `k_min <= 0 <= k_max`) was not adopted because the
  generation-distance bound already rejects the hang case and the contract
  explicitly allows the anchor to lie outside the range.

No indicator, event, strategy, execution, or portfolio rule was changed. No
claim, baseline, validation partition, or confirmatory partition was accessed.

## 2. Reproduction evidence

Commands were run in worktree `fix/1763-elpm-grid-bounds-and-boundary-formula`:

| Check | Command | Observed |
|---|---|---|
| Grid unit tests | `cargo test -p quantrule-model grid` | 13 passed, including direct formula at `k=5`/`k=6` (`1.0126`/`1.0151`), negative indices, far-anchor rejection, and existing anchor-outside-range support |
| Config parser tests | `cargo test -p quantrule-app model_v5` | 4 passed, including prompt rejection of `k_min=2_000_000_000`, `k_max=2_000_000_010` with the audit's anchor/multiplier |
| Model suite | `cargo test -p quantrule-model` | 640 unit tests plus all integration and doctest suites passed; ELPM activity golden fixture unchanged for its `-10..10` grid |
| Application suite | `cargo test -p quantrule-app` | 472 unit tests plus integration and doctest suites passed |
| Model service and shell | `cargo test -p quantrule-model-service -p quantrule-shell` | All runnable suites passed |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full`; Postgres-only concurrency tests remain ignored without `QR_TEST_DATABASE_URL` |

No checked-in golden fixture changed. The existing ELPM activity golden grid
`anchor=100`, `k_min=-10`, `k_max=10`, `multiplier=1.0025`, `price_scale=10000`
uses source bins whose quantized representatives are unchanged, so its fixture
still matches byte for byte. Other grids (including the production
`-100..4400` grid) now follow the contracted direct formula and may produce
different boundaries and readings than the previous recursive implementation.

## 3. Causality, determinism, and performance

- Boundary generation reads no clock, randomness, I/O, or unordered collection.
- Exponentiation by squaring has a fixed operation order and uses only
  multiplication, division, and comparison; the same input yields the same
  boundaries on every conforming platform.
- Generation distance and boundary count are both checked before allocation or
  iteration, so the far-anchor configuration returns `TooManyBoundaries` in
  bounded time instead of looping.

## 4. Residual risks and limitations

- Independent review was not available; the Quant Researcher, Quant Developer,
  and Quant Validator passes were performed sequentially by the same agent and
  are not represented as independent review.
- Changing the boundary formula changes ELPM readings for grids where recursive
  quantization drifted, including the production `-100..4400` grid. ELPM remains
  diagnostic-only with no accepted claim or baseline; no baseline is invalidated
  by this contract restoration.
- Postgres-only concurrency tests, composed, multi-host, HA, and Playwright tiers
  were not run for this work package.
