# AI Transparency Log — ELPM Verification and Ten-Premise Campaign

- Date: 2026-12-20 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash), implementation session in
  `quant-rule--elpm-production-verification`
- Work item: ELPM production verification and `PROGRAM-2026-12-20-01`
- Plan: [`docs/execution-plans/2026-12-20/elpm-verification-and-ten-premises.md`](../../execution-plans/2026-12-20/elpm-verification-and-ten-premises.md)
- Claim type: Behaviour Claim; verification + exploratory model research

## Intent and boundary

The human instruction `aproved proceed fix everything now` followed a read-only
verification report. The agent was to verify the approved ELPM production
integration, fix any defect found in its approved scope, and run a bounded
ten-premise model research campaign with recorded evidence. The agent did not
accept any claim or baseline, did not open Record B or validation/confirmation
data, did not change ELPM mathematics or existing model outputs, and did not
make ELPM strategy-eligible.

## Work performed

- Created the task worktree `quant-rule--elpm-production-verification` on
  branch `fix/elpm-production-verification` from `main` `90084c93`.
- Ran the plan's focused verification: governance `check --all`; registry
  tests; model, app, model-service, gateway, and shell tests; all passed.
- Reviewed ELPM registry/config/scope/artifact/bundle/report/strategy boundary
  behavior and found no new defect requiring a code change in the approved
  scope.
- Generated real-data ELPM production artifacts for five `model_dev`
  instrument-years (BTCUSDT 2018–2020, EURUSD 2018–2019) with a v5 config
  (`grid -100..4400`, anchor 1.0, multiplier 1.0025, scales 10000/100, 60-bar
  lookbacks) to exercise the production path; readings were available for
  8,631/8,669/8,701/6,083/6,015 bars with 59 unavailable bars each and no
  partial coverage on this cohort.
- Pre-registered `PROGRAM-2026-12-20-01` with ten new-typed, non-overlapping
  event premises; validated the manifest with `qr-governance research program
  --check`; ran each claim once with `qr-governance improvement model-claim`
  on the five archived full evaluation bundles using the cumulative
  897-opportunity Bonferroni correction (`alpha = 0.00005574136008918618`),
  seed 0, horizon 20, 0 bps, 2,000 requested draws (evaluator raised to 17,918
  for corrected-alpha resolution).
- Recorded raw results and manifests under
  `docs/reports/2026-12-20/model-verification-results/`, the evidence report
  `docs/reports/2026-12-20/model-verification-premise-campaign.md`, the
  governance charter, and the programme registry entry.
- Reran `CELL-04` to a second output directory; `claim.json` and `claim.md`
  were byte-identical.

## Verification and evidence

- Focused commands: `cargo run -q -p quantrule-governance -- check --all`;
  `cargo test -q -p quantrule-governance registry`; `cargo test -q -p
  quantrule-model -p quantrule-app -p quantrule-model-service -p
  quantrule-gateway -p quantrule-shell` (all passed; details in
  `docs/reports/2026-12-20/elpm-production-reverification.md`).
- Ten-premise result: all ten campaign verdicts fail; `CELL-04` has a nominal
  evaluator pass but fails the corrected LCB/control screen; all ten cells
  retired `no_edge`; no claim accepted; no baseline changed.
- Web checks: `svelte-check` 0 errors/0 warnings; 336 tests across 54 files
  passed; Vite build succeeded; Playwright program suite 4 passed.
- Full gate: `tools/gate.sh` passed full with local `target/gate`.
- Quant Validator record:
  `docs/reports/2026-12-20/model-verification-ten-premise-validation.md` is a
  disclosed sequential same-agent pass, not independent review.
- The Quant Validator pass is sequential same-agent and is disclosed as not
  independent review.

## Learning and corrections

- Initially considered using ELPM readings for the ten premises; rejected to
  keep ELPM predictive research under `ELPM-RD-001` / Record B rather than
  crossing the diagnostic boundary. The campaign therefore uses existing
  published 15-line outputs and separately exercises ELPM artifact production.
- Initial `program.json` draft put `execution` and `analytics` in
  `frozen`; `qr-governance research program` accepts only declared tiers, so
  the manifest was corrected to `frozen: [strategy, portfolio]` with
  `frozen_other: [execution, analytics]` and revalidated.
- The evaluator was invoked with `--primary-cells 897` (prior ledger 887 plus
  ten new cells) to compute cumulative-family corrected bounds and campaign
  verdicts; this is recorded explicitly in the charter and report.
- PR #1758 CI `web-e2e` failed on stale visual baselines left by the prior
  merged ELPM integration: the Programme screen had gained the ELPM report panel
  and Help had gained the `model elpm` command. The four affected snapshots
  (`programme-wide`, `programme-narrow`, `help-wide`, `help-narrow`) were
  regenerated and `visual.e2e.ts` passed 18/18 locally; the full gate was rerun.
