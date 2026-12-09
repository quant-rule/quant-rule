# AI Transparency Log — #1586 Full-Run Remediation

- Date: 2026-12-09 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: [#1586](https://github.com/quant-rule/quant-rule/issues/1586)
- Branch: `fix/1586-full-run-remediation`
- Related plan: [`docs/execution-plans/2026-12-09/1586-full-run-remediation.md`](../../execution-plans/2026-12-09/1586-full-run-remediation.md)

## Intent and boundary

The human asked the AI to fix the seven findings from the v1.9.6 full run and
complete a second full run. The AI root-caused the full-year coupled-run failure
to the backtest worker's non-streaming model materialisation, then changed the
worker to stream each model artifact with the runtime's `get_file`/`put_file`
path. It added a regression test that proves the model path never calls `get`.
It also corrected the full-run workflow, validated a local static v3 descriptor,
confirmed the profile-scoped baseline set, and proved a 303 MB `run fetch` with
a 30-day coupled run.

The AI did not change model, strategy, or portfolio behavior. It did not seed a
fresh profile's baselines or claim the local image is the published digest.

## Verification and evidence

| Check | Result |
|---|---|
| Model streaming regression | `model_artifacts_stream_and_never_load_a_whole_file ... ok` in the full gate |
| Backtest service | 61 tests passed |
| Clippy (backtest service) | clean |
| Full gate | `gate passed: full`; exit 0 |
| Full-year model stage on the patched image | Succeeded, 12 artifacts, no model restart |
| Full-year coupled run on the patched image | Cancelled after the kernel OOM-killed `qr-model` (2.2 GiB) and `qr-backtest` (2.3-2.4 GiB); no digest; capacity limit |
| 30-day run fetch | 303 MB, 29 files verified; `strategy/decisions.ndjson` 12.6 MB |
| Local v3 descriptor | `swarm.sh validate` and `render` pass with local static credentials |
| Default baselines | 3 seeded model baselines |
| Full-run profile baselines | 0; expected for a fresh profile |
| Coupled matrix | v4/v5 full+replica and promoted runs succeeded with 29 artifacts and the expected digests |
| Composed tier | Gateway healthy, product 1.9.6, queue/quorum/DLQ and v4/v5 parity verified |
| Simulation | 2018 90-day bundle: 48 windows, chart, oracle, exit lab, meta, mark/unmark pass; `check` `UNVERIFIED` because it needs a 2018-2022 bundle |
| Multi-host | `UNVERIFIED`: harness runs `docker exec <service> curl`, and the product image has no `curl` |
| HA DIND | `UNVERIFIED`: the three-node lab starts, but `dind.sh --images` needs a `patroni:lab` source image |
| Accounts and email | 17 isolation checks pass; admin sign-in, admin run, `run email` `sent:true`, 9 MB `.eml`; Mailpit restart preserved the inbox |

## Learning

- The model service was not the failed component. Its two 355 s/350 s model
  calls returned 200; the worker restarted after each, which pointed at the
  worker's model materialisation rather than the model engine.
- The runtime already had the right streaming API; the worker simply did not use
  it. The fix is a switch to `get_file`/`put_file`, not a new dependency.
- The 1.4 GB stage fetch is not the right regression for the shell limit; a
  30-day run produced a 303 MB fetch that exercises the same path with a
  manageable artifact.
- The baseline finding was an expectation bug: the `default` profile carries the
  three seeded baselines, while a fresh run profile correctly carries none.
- The `swarm.sh validate` failure was the descriptor's host secret paths, not a
  descriptor defect. The local static check uses distinct local credentials; the
  values are not committed.
- The simulation phase initially repeated the plan's 2022 slice, but the service
  refused it: the label window is 2018-2019, not 2022. A 2018 slice selects
  windows; the `check` window is 2020-2022, so a complete check needs a bundle
  spanning 2018-2022, which this host cannot model. The workflow now states the
  span and marks the check row `UNVERIFIED`.
- The streaming fix is real and test-proven, but it is not a capacity fix for the
  full-year coupled run. The kernel OOM-killed both the model (2.2 GiB) and the
  backtest worker (2.3-2.4 GiB) on the 5.6 GiB host; the standalone model stage
  succeeds. The report distinguishes the streaming result from the capacity
  result instead of presenting the cancelled run as a pass.
- The multi-host failure was a harness defect, not a service defect: the harness
  probes with `docker exec ... curl`, and the product image has no `curl`. The
  host `curl` to the same container address works. The row is `UNVERIFIED` with
  the log, not a product finding.
- The HA DIND preflight starts three Swarm nodes but stops at the missing
  `patroni:lab` source image. No `Simulated HA` claim is made.

## Pending

The report and manifest are written. The merge, board `Done`, and worktree/branch
cleanup remain.
