# WP5 Remaining Model Waves — Execution Plan

- Date: 2026-12-18 (UTC)
- Status: Verified
- Reconciled: Status set to Verified 2026-12-19 after all verification rows were `Pass` and the work merged; see the 2026-12-19 master plan VR reconciliation.
- Approved: Human, 2026-12-18 (UTC), instruction `foix everything` (WP5 development execution on `model_dev` only; no confirmation access)
- Claim type: Behaviour Claim
- Workflow: Model Research + Execution Plan
- Plan and AI log: `docs/execution-plans/2026-12-18/wp5-remaining-waves.md`, `docs/ai-transparency-log/2026-12-18/wp5-remaining-waves.md`

## 1. Intent

Resolve the remaining 140 premises of `PROGRAM-2026-12-17-01` on the
`model_dev` cohort after the trend wave closed. Each executable premise gets a
frozen protocol, registered typed claim(s), one evaluator pass on the
precomposed evaluation bundles, and an observed report outcome. Premises that
cannot be represented under the approved role, evaluator, or reading contract
are closed pre-outcome as recorded blockers under the campaign stop rule,
never as passes.

## 2. Scope

Included:

1. Freeze the 14 remaining wave protocols in
   `config/research/PROGRAM-2026-12-17-01/` against the evaluated cohort
   (BTCUSDT 2018–2020 and EURUSD 2018–2019; cross-asset uses the four panel
   instrument-years 2018–2019 where present).
2. Register the executable primary and support claims in
   `docs/registry/validation.json`, `docs/registry/contracts.json`, and
   `docs/registry/claim-relationships.json`; record blocked premises in the
   programme inventory and protocols with explicit stop-rule reasons.
3. Evaluate each executable claim once with `qr-governance improvement
   model-claim` against the deterministic `evaluation-bundle` compositions in
   `/home/zantgo/quant-rule-data/tmp/model-premise-2026-12-18/eval-all/`,
   recording nominal and corrected verdicts, sample counts, controls, and
   limitations; retire failed development cells and support claims without
   variants.
4. Update the campaign inventory, governance status, per-wave reports,
   verification/submission records, and changelog; mark the master WP5 row
   truthfully.
5. Close the small evaluator/registry gaps required by the approved premises:
   declare the already-published progression state readings in the registry
   output lists and compare event-target direction with `match_prediction`
   clauses in `interaction_delta`.

Excluded:

- Validation, confirmation, strategy, or portfolio partition access.
- Claim acceptance, baseline changes, model formula changes, role promotion,
  or production migration.
- Independent Quant Validator records; verification remains sequential
  same-agent and is disclosed as not independent.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| RW-01 | Protocols and inventory | All 14 remaining waves have frozen protocols; all 140 premises have a registered claim path or explicit pre-outcome blocker | protocol/claims JSON review; `qr-governance check --all` | Complete | 14 protocols frozen; 119 executable primary + 28 support claims registered (147 total); 21 premises blocked pre-outcome | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| RW-02 | Registry records | Every new claim has validation, contract, relationship, and history records; governance passes | `cargo run -q -p quantrule-governance -- check --all` | Pass | 447 validation records, 256 claim contracts, 447 relationships; governance check ok | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| RW-03 | Development evaluation | Every executable claim ran once on `model_dev` with observed output; failures/blockers recorded without acceptance | `qr-governance improvement model-claim`; reports | Observed | 147 claims observed (0 pass, 138 fail, 5 insufficient, 4 stop); 21 premises blocked; report written; no acceptance | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
| RW-04 | Docs, master status, gate | Reports, campaign/governance docs, master WP5 row, changelog updated; fmt/clippy/tests and full gate pass | `cargo fmt --all -- --check`, `tools/gate.sh` | Pass | fmt, governance check, and full `tools/gate.sh` passed after updating three hardcoded registry-count assertions from 300 to 447 | Pass | Sequential same-agent verifier | 2026-12-18 | Not independent |
