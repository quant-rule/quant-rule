# AI Transparency Log — Evaluator Statistical Validity Audit Scope

- Date: 2026-12-23 (UTC)
- Work item: evaluator statistical-validity audit scope (source `ASSESS-2026-12-23-01`)
- Tool: OpenCode agent (AI-assisted)
- Intent: Draft and register the bounded read-only audit scope, code surface, synthetic calibration matrix, and acceptance criteria for the statistical evaluator review approved after the 2026-12-23 diagnosis.
- Boundary: Scope record only; no audit executed, no findings recorded, no evaluator/model/strategy/portfolio/data code changed, no claim or baseline accepted, no validation or confirmation access.
- Verification (observed): `docs/audits/2026-12-23/evaluator-statistical-validity-audit.md` created with `Status: Draft`; six code/evaluation areas, synthetic DGP matrix, seven acceptance criteria, and prohibitions recorded; no findings or finding IDs assigned; `qr-governance check --all` -> `governance check ok`; `git diff --check` passed.
- Learning and limits: Concerns from the diagnosis are recorded as hypotheses to test, not confirmed findings. Finding IDs will be assigned only if the audit is separately approved and executed. The scope must not use the 2026-12-23 positive results to tune the evaluator, and any remediation requires separate Plan approval.

## Audit execution — 2026-12-23

- Intent: Execute the bounded read-only Evaluator Statistical Validity Audit against baseline commit `43813992e42d47cdb76b40784b0f371c40097849` per the approved scope.
- Boundary: Read code, contracts, tests; run targeted tests and deterministic external synthetic probes; no evaluator/model/strategy/data/config code or tests changed; no claim/baseline accepted or rejected; no validation/confirmation access; no production change.
- Observations: `cargo test -p quantrule-governance --lib model_claim` -> 40 passed; `--lib model_prediction` -> 17 passed; `--lib calibration` -> 2 passed (only model_characterization::v2). Found 7 findings `AUD-2026-12-23-01`..`07`: 1 Critical, 5 Major, 1 Minor, all `Status: Open`, in `docs/audits/2026-12-23/evaluator-statistical-validity-audit.md`.
- Synthetic probes (external evidence root `/home/zantgo/quant-rule-data/tmp/evaluator-audit-2026-12-23/`): replication probe with `--min-instruments 2` passed with second instrument rank IC 0.0257; permutation probe independent AR(1) phi 0.8 rejection 51/300 (17%) vs IID 15/300 (5%); block coverage probe nominal 95% empirical coverage 0.9300 (phi 0.8) and 0.8500 (phi 0.95) under overlapping windows. Probes are deterministic and do not use 2026-12-23 outcome data for tuning.
- Verification: Audit record status kept `Draft` with findings Open for Planner triage; `qr-governance check --all` and `git diff --check` results recorded in the execution report. No remediation was implemented and no finding was self-verified or published.
- Learning/limits: Reduced external DGP probes demonstrate mechanisms but do not replace the full synthetic calibration suite required in remediation. The Audit Agent pass is sequential same-agent; Planner/verifier separation and human remediation approval remain open.
