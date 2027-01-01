# Fresh Whole-Project Audit Remediation — Quant Validation Record (Sequential Same-Agent Pass)

- Date: 2027-01-01 (UTC)
- Status: Recorded; not independently verified
- Roles: Quant Researcher, Quant Developer, Quant Validator — performed as
  sequential same-agent passes by the OpenCode agent, not independent review
- Model edition: `model:price-core@2027-01-07`
- Registry revision: `2027-01-07.1`
- Contract: [`docs/model/2027-01-07/price-core.md`](../../model/2027-01-07/price-core.md)
- Freeze approval: [`fresh-whole-project-audit-model-freeze-approval.md`](fresh-whole-project-audit-model-freeze-approval.md)
- Audit findings: `AUD-2027-01-01-07`, `AUD-2027-01-01-08`
- Plan: [`docs/execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md`](../../execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md)
- Claim type: Behaviour Claim (measurement defect correction; no edge claim)

## 1. Scope and independence disclosure

The human instruction `aprove proceed` approved WP-01 with the proposed
future-dated freeze `model:price-core@2027-01-07` / registry `2027-01-07.1`.
The same agent then performed three sequential role passes and discloses that
they were not independent agents or independent model judgments:

1. **Quant Researcher pass** — framed both findings as contract-violation
   corrections, not new hypotheses. `chaikin_oscillator` must use the shared
   accumulation/distribution (`AD`) null semantics: seed `AD` at `0` on the
   first bar only when that bar has a usable money-flow observation, accumulate
   close-location volume flow thereafter, and publish `null` at and after the
   first zero-range (`high == low`) or missing-volume bar; the EMA seed and
   propagation must not use a carried value. `confirmed_pivot_rejection` must
   evaluate the latest confirmed major pivot high and the latest confirmed
   major pivot low independently; when both the bearish high rejection and the
   bullish low rejection hold on the same bar, the bearish high rejection (`-1`,
   event 171) takes precedence and only that event is published. No threshold,
   strategy rule, or edge claim was introduced.
2. **Quant Developer pass** — implemented both corrections in
   `quantrule-model` (`flow.rs` shared `accumulation_distribution`,
   `oscillators.rs`, and `domain_extra.rs`), added unit/row/event causality and
   determinism regressions, bumped registry `2027-01-07.1` with the affected
   implementation revisions and formulas, added the new edition contract and
   historical index updates, and deliberately regenerated only the affected
   model fixtures and oracle.
3. **Quant Validator pass** — reviewed the diff and reproduced the deterministic
   tests and governance checks below. This pass is **not** an independent
   validation and does not accept a baseline, claim, strategy, or release.

## 2. Reproduced evidence

No market-data run, backtest, paper-trade, or out-of-sample experiment was
performed for these corrections: they repair deterministic measurement defects
and do not establish an edge or change a strategy rule. The relevant inputs are
the deterministic unit fixtures and the model-service oracle configuration.

| Check | Observed result |
|---|---|
| `cargo test -p quantrule-model` | Passed; unit, integration, and doc tests passed with 0 failed |
| `cargo test -p quantrule-governance` | Passed; all governance unit/integration tests passed with 0 failed |
| `cargo test -p quantrule-model-service --test model --test bundle` | Passed; 8 model tests and 5 bundle tests passed; oracle updated to `sha256:13fc7211cf560553c6f803d5d947aae6be6a10a8686a5db90504c80c9c28ecd9` (67,624 bytes) |
| `cargo test -p quantrule-simulation-service -p quantrule-app` | Passed with 0 failed |
| `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| Full gate (`bash tools/gate.sh`) | `gate passed: full` after final documentation and registry updates; 5,390 Rust tests passed (0 failed, 70 ignored), 400 Bun tests passed, clippy/rustdoc/build/checkers/tooling checks passed |

## 3. Regression coverage and fixture audit

- `chaikin_oscillator` tests cover a mid-series positive-volume zero-range bar,
  a first-bar zero-range case, and a missing-volume bar; each asserts `None` at
  and after the invalid bar and no NaN. The shared helper test retains the
  existing `ad_line` null policy.
- `confirmed_pivot_rejection` tests cover high-then-low and low-then-high
  confirmed major pivot sequences, assert readings `Some(-1.0)` / `Some(1.0)`
  and events 171 / 172, assert the documented high-rejection same-bar tie, and
  check prefix causality and repeated-run determinism.
- `extended_domain_readings_golden.csv`: only the `chaikin_oscillator` column
  (20 valid bars, adopting the shared AD zero-seed semantics) and the
  `confirmed_pivot_rejection` column (20 newly published rejection bars)
  changed; no other reading column changed.
- `extended_events_golden.csv`: 20 event records were added (13 code 171 high
  rejections and 7 code 172 low rejections); no existing event record was
  removed or altered after ignoring the sequential row-index column.
- `docs/registry/model-golden-lock.json` names
  `model:price-core@2027-01-07` / `2027-01-07.1` and digest
  `sha256:752a54a86c529f482267d33e984a333efca1d3e9607ca11886defa8d8d054915`.
- No generated code, unsupported statistical operation, new dependency, schema
  migration, or strategy access was added.

## 4. Contract and identity checks

- `model:price-core@2027-01-07` is a new immutable edition; all earlier editions
  and revisions remain unchanged and historical.
- Registry `2027-01-07.1` bumps `chaikin_oscillator`,
  `confirmed_pivot_rejection`, and events 171/172 implementation revisions;
  event 171 records precedence over event 172, and
  `claim-relationships.json` / `contracts.json` / `verification.json` versions
  match.
- The model-service oracle hash and byte count changed intentionally because
  the corrected readings/events and identity enter the stored model object.
- No strategy or baseline acceptance, claim eligibility change, or release
  decision is part of this correction.

## 5. Limitations and verdict

- Sequential same-agent passes are not independent review; the Improvement
  Verifier or human review remains the closure authority for `Verified`.
- The full gate runs deterministic fixtures only; it does not replace a live
  Compose, HA, DR, or strategy evidence run, and no such claim is made.
- The model correction has no strategy or profitability conclusion. Human
  acceptance, commit, push, PR, release, and any baseline decision remain
  pending separate authorization.
