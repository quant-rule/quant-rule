# Whole-Project Audit Remediation — Quant Validation Record (Sequential Same-Agent Pass)

- Date: 2027-01-01 (UTC)
- Status: Recorded; not independently verified
- Roles: Quant Researcher, Quant Developer, Quant Validator — performed as
  sequential same-agent passes by the OpenCode agent, not independent review
- Model edition: `model:price-core@2027-01-06`
- Registry revision: `2027-01-06.1`
- Contract: [`docs/model/2027-01-06/price-core.md`](../../model/2027-01-06/price-core.md)
- Freeze approval: [`whole-project-audit-model-freeze-approval.md`](whole-project-audit-model-freeze-approval.md)
- Audit findings: `AUD-2026-12-31-01`, `AUD-2026-12-31-14`,
  `AUD-2026-12-31-15`, `AUD-2026-12-31-30`; strategy-input helper
  `AUD-2026-12-31-16`
- Plan: [`docs/execution-plans/2027-01-01/whole-project-audit-remediation.md`](../../execution-plans/2027-01-01/whole-project-audit-remediation.md)
- Claim type: Behaviour Claim (measurement defect correction; no edge claim)

## 1. Scope and independence disclosure

The human instruction `aprove proceed` approved the remediation plan and the
dated freeze exception for the model corrections. The same agent then performed
three sequential role passes and discloses that they were not independent
agents or independent model judgments:

1. **Quant Researcher pass** — framed the defects as contract violations, not
   new hypotheses: retest invalidation must precede the missing/non-positive
   ATR touch guard; ELPM pressure shares use each side's own total and return
   unavailable on a zero side; extended-event deduplication preserves distinct
   primary values and availability. No new strategy hypothesis, threshold, or
   profit claim was introduced.
2. **Quant Developer pass** — implemented the three corrections in
   `quantrule-model`, updated the affected contract/registry revision, golden
   lock, and model-service oracle, and fixed the strategy-input timestamp
   helper so close-convention bars normalize to `timestamp - timeframe`.
3. **Quant Validator pass** — reviewed the diff and reproduced the deterministic
   tests and gate below. This pass is **not** an independent validation and
   does not accept a baseline, claim, strategy, or release.

## 2. Reproduced evidence

No market-data run, backtest, paper-trade, or out-of-sample experiment was
performed for these corrections: they repair deterministic measurement defects
and the public strategy-input timestamp helper; they do not establish an edge or
change a strategy rule. The relevant data/config inputs are the deterministic
unit fixtures and the model-service oracle configuration.

| Check | Observed result |
|---|---|
| `cargo test -p quantrule-model retest` (regression `a_missing_or_zero_atr_bar_still_invalidates_the_break`) | Passed |
| `cargo test -p quantrule-model elpm` (regression `derived_readings_use_side_specific_totals_and_zero_side_is_null`, ELPM golden contracts) | Passed |
| `cargo test -p quantrule-model` extended-event dedup regression `distinct_primary_values_and_availability_survive_deduplication` | Passed |
| `cargo test -p quantrule-model-service --test model` | 8 passed; oracle updated to `sha256:b7155b7abaab866b23b5f729291d209640877b91c54086c0f7697210c0f0c9a3` |
| `cargo test -p quantrule-backtest strategy` (close-convention helper test `close_convention_bars_normalize_to_open_time`) | Passed |
| `qr-governance check --all` after registry/contract/verification updates | `governance check ok` |
| Full gate (`tools/gate.sh`) | `gate passed: full`; 5,363 Rust tests passed, 70 ignored; `bun test` 398 passed, 0 failed; governance and tooling checks passed |
| `qr-governance check --all` after final documentation updates | `governance check ok` |

## 3. Contract and identity checks

- `model:price-core@2027-01-06` is a new immutable edition; all earlier
  editions and revisions remain unchanged and historical.
- Registry `2027-01-06.1` bumps the affected indicator/event implementation
  revisions; `claim-relationships.json` version matches `indicators.json`.
- `docs/registry/model-golden-lock.json` names the new edition and registry
  revision; the model-service oracle hash changed intentionally because the
  corrected events alter the published model bundle. Existing golden fixtures
  were regenerated only for the intentional correction.
- No new dependency, schema migration, command, strategy access, claim
  acceptance, or baseline acceptance is part of this change.

## 4. Limitations and verdict

- Sequential same-agent passes are not independent review; the Improvement
  Verifier or human review remains the closure authority for `Verified`.
- The full gate runs deterministic fixtures only; it does not replace a live
  Compose, HA, DR, or strategy evidence run, and no such claim is made.
- The model correction has no strategy or profitability conclusion. Human
  acceptance, commit, push, PR, release, and any baseline decision remain
  pending separate authorization.
