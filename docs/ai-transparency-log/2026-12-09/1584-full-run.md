# AI Transparency Log — #1584 Full-Run Verification

- Date: 2026-12-09 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: [#1584](https://github.com/quant-rule/quant-rule/issues/1584)
- Branch: `docs/1584-full-run`
- Related plan: [`docs/execution-plans/2026-12-09/1584-full-run.md`](../../execution-plans/2026-12-09/1584-full-run.md)

## Intent and boundary

The human asked the AI to execute the full-run workflow for the v1.9.6 release.
The AI rebuilt the 1.9.6 image from the CI release-binaries artifact because the
published GHCR tag returned `unauthorized`, started a healthy stack, and ran the
phases in order. It wrote the raw evidence under
`/home/zantgo/quant-rule-data/evidence/2026-12-09/all-runs/` and the committed
report at `docs/reports/2026-12-09/all-runs-verification.md`.

The run stopped at phase 9: the full-year `btcusd-2024-strategy` coupled run
failed with `the retry budget was exhausted` after the model service restarted
once and the backtest worker restarted four times under host memory pressure.
The AI did not turn that failure into a pass, and did not run the later
execution phases (composed, multi-host, HA DIND, accounts email) after the stop.

## Verification and evidence

| Check | Result |
|---|---|
| Local image | Built from `release-binaries-637f3e01…`; reports 1.9.6; id `89a165e1…` |
| Published image | `75686be7…`; pull `unauthorized`; recorded `UNVERIFIED` |
| Services | Ten healthy; one-shot jobs 0; queue/PostgreSQL/quorum pass |
| Data | verify-mini `83640c89…`; 7-day 10,080 bars/5; full-year 527,040 bars/5 |
| Model | 12 artifacts; rerun `created:false`; full-year 12 artifacts |
| Strategy | 1,440 holds; 7-day 77 entries/77 exits |
| Portfolio | 77 trades; ledger invariant within float rounding |
| Packs/signals | Three packs frozen; signal `254bd157…`; rerun `created:false` |
| Coupled v4 | `7b52e4c91c12…`, 29 artifacts, full/replica/promoted match |
| Coupled v5 | `f018e7df0d16…`, 29 artifacts |
| Full-year coupled run | Failed: `the retry budget was exhausted` |
| Simulation | 2022 model failed `model is unreachable`; no simulation |
| Research | 0 runs, 0 baselines; `research validate` four checks pass |
| Manifest | `manifest.sha256` sha256:`8d156e0d…`, 201 files |

## Learning

- A published registry digest is not verified merely because the code builds
  locally; the GHCR pull was refused and the report says so.
- The full-year model stage passed, but the coupled full-year run is a different
  memory/restart profile; the worker's retry budget was exhausted. The report
  keeps those two results separate.
- The model service restart invalidated the concurrent 2022 simulation model
  stage. The simulation was recorded `UNVERIFIED`, not silently retried into a
  pass.
- The expected 3 model baselines do not exist in this stack; the report records
  0 and leaves the finding open. No baseline was invented.
- The user's stop condition is explicit in the workflow; the AI stopped after
  the failed coupled run and did not run the dependent HA/accounts phases.
