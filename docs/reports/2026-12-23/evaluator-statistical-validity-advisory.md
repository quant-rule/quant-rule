# Evaluator Statistical-Validity Methodology Advisory

- Date: 2026-12-23 (UTC)
- Status: Current; append-only evidence advisory
- Source audit: [`docs/audits/2026-12-23/evaluator-statistical-validity-audit.md`](../../audits/2026-12-23/evaluator-statistical-validity-audit.md)
- Remediation methodology: [`docs/governance/2026-12-23/evaluator-statistical-validity-methodology.md`](../../governance/2026-12-23/evaluator-statistical-validity-methodology.md)
- Remediation plan: [`docs/execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md`](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md)
- Claim type: methodology advisory; no model, strategy, or edge claim

## What changed

The typed model-claim and directional/prediction evaluators now use
dependence-aware uncertainty and controls: Newey-West Bartlett HAC inference on
calendar-bar influence series for typed contrasts, circular moving-block
bootstrap for risk bounds, block-preserving null controls, fail-closed
singleton directional clusters, distinct-instrument replication enforcement in
reading and interaction claims, and complete Monte Carlo resolution disclosure.
Deterministic synthetic calibration tests cover both evaluator paths. See the
methodology addendum for the frozen choices and tolerances.

## Evidence impact

Historical evidence, registry claims, `MODEL-2026-12-15-01`, and the 2026-12-23
exploratory screen are not rewritten. Historical numerical results produced
by the previous evaluator should not be cited as if they had been produced
under the remediated dependence/control/replication procedure. No claim or
baseline is accepted, rejected, upgraded, or invalidated by this advisory; the
human decides any baseline disposition or new research protocol.

Any rerun of historical hypotheses or a participation confirmation experiment
requires a separate human-approved pre-registration after evaluator verification
and is outside this remediation.
