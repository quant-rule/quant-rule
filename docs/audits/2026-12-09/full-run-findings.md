# Full-Run Findings Audit — v1.9.6

- Date: 2026-12-09 (UTC)
- Status: Published; remediation complete, verification pending
- Scope: the seven findings from `docs/reports/2026-12-09/all-runs-verification.md`
- Contract: [Audit Workflow](../../workflows/audit-workflow.md)
- Claim type: Behaviour Claim
- Related: [#1586](https://github.com/quant-rule/quant-rule/issues/1586), [execution plan](../../execution-plans/2026-12-09/1586-full-run-remediation.md)

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-09-F1 | Major | release / registry | The published v1.9.6 image could not be pulled from GHCR (`unauthorized`) | `00-preflight/identity.txt`; release workflow 48191941366 | The local run uses a local image, not the registry digest | A: read-only `read:packages` token; B: public package; C: local fallback plus release-workflow evidence | A for a faithful pull; C as the recorded environment fallback | `docker pull` by published digest; `/version` matches | Fixed (pull remains UNVERIFIED) | [#1586](https://github.com/quant-rule/quant-rule/issues/1586) |
| AUD-2026-12-09-F2 | Major | backtest / capacity | The full-year coupled run failed `the retry budget was exhausted` after the model service and backtest worker restarted | Model logs 355 s and 350 s 200; `model_input.rs` used `ObjectStore::get`; container restarts | The full-year coupled cell cannot complete on the 5.6 GiB host | A: stream model artifacts with `get_file`/`put_file`; B: larger host; C: reduce the artifact set | A, then re-run the cell; B only if A is insufficient | Streaming test passes; full-year model stage succeeds; full-year coupled fold remains `UNVERIFIED` at 5.6 GiB | Fixed (model stage pass; coupled fold UNVERIFIED) | [#1586](https://github.com/quant-rule/quant-rule/issues/1586) |
| AUD-2026-12-09-F3 | Major | simulation / workflow | The 2024 bundle is outside `strategy_dev`; the 2022 model failed `model is unreachable` during the restart | `08-simulation/strategy-dev-model-show.txt` | No simulation evidence | A: 2018 `strategy_dev` bundle; B: retry after the service is stable; C: remove the simulation phase | A plus B; the 2024 bundle stays refused | `windows`, `series`, `chart`, `oracle`, `exit-lab`, `meta`, mark/unmark pass; `check` is `UNVERIFIED` because the check window is 2020-2022 | Fixed (partial; check UNVERIFIED) | [#1586](https://github.com/quant-rule/quant-rule/issues/1586) |
| AUD-2026-12-09-F4 | Major | research record | The full-run profile reported 0 model baselines against an expected 3 | `10-research/full-run-baselines.txt`; `default-baselines.txt` | The expectation did not distinguish profile scope | A: seed a fresh profile (rejected); B: record the default profile's 3 and the active profile's 0; C: hardcode 3 (rejected) | B; baselines are profile-scoped | `baseline list` on `default` (3) and the run profile (0) | Fixed | [`docs/improvement/baselines.md`](../../improvement/baselines.md) |
| AUD-2026-12-09-F5 | Minor | verification | The 18 MB fetch was not observed; the mini fetch was 8.3 MB | `09-runs/fetch-v4-promoted.txt` | The large-artifact regression was not exercised | A: 30-day run (`strategy/decisions.ndjson` 12.6 MB, total 303 MB); B: full-year stage fetch; C: skip | A; it exercises the shell limit and verifies 29 artifacts | `run fetch` of the 30-day rerun: 303 MB, 29 files | Fixed | `09-runs/fetch-30d.txt` |
| AUD-2026-12-09-F6 | Minor | deployment / secrets | `swarm.sh validate` needed `/etc/quantrule/secrets` | `01-static/swarm_validate.log` | The static descriptor check was unverified | A: stage the host secrets; B: local static descriptor; C: schema-only validate | A for a live host; B for the local static check | `swarm.sh validate` and `render` with the local descriptor | Fixed (local static); live staging is a host precondition | `01-static/swarm_validate_local.txt` |
| AUD-2026-12-09-F7 | Minor | verification | Composed, multi-host, HA DIND, and accounts email were not run after the stop | Report phase table | Four verification rows are unexecuted | A: run them; B: accept `UNVERIFIED` with a recorded host reason | A where the preflight passes; B otherwise | Composed and accounts pass; multi-host and HA DIND `UNVERIFIED` with logs; `.eml` saved | Fixed (composed/accounts pass; multi-host/HA UNVERIFIED) | [#1586](https://github.com/quant-rule/quant-rule/issues/1586) |

## Detail — F2

The first full-year run returned the bundle twice with status 200, and the
backtest worker restarted after each return. `model_input.rs` read each artifact
with `ObjectStore::get`, creating a `Vec` for the 470 MB events, 920 MB readings,
and multi-GB simulation files. The runtime already exposes streaming
`get_file`/`put_file`; the stage worker and model service use them. The fix
streams each artifact to the workspace, verifies size/hash during the stream,
and streams the run's content-addressed copy. The regression test proves `get`
is never called for a model artifact.

The patched rerun still exceeded 5.6 GiB: the kernel OOM-killed `qr-model`
(2,245,492 kB anon-rss) at 01:56:04 and `qr-backtest` (2,410,660 kB and
2,339,884 kB) at 02:03:28 and 02:11:07. The run was cancelled. A standalone
full-year model stage on the patched image then succeeded with 12 artifacts and
no restart. The streaming fix is therefore proven for model materialisation, but
the combined model-plus-fold working set needs a host above 5.6 GiB; the coupled
cell remains `UNVERIFIED` with `09-runs/kernel-oom.txt`.

## Detail — F1

The release workflow built, scanned, and verified `v1.9.6` at
`sha256:75686be7…`. The local host cannot pull the package because the current
GitHub token lacks `read:packages`. The second full run records the release
workflow evidence and the local image separately; it does not present the local
id as the published digest.

## Detail — F4

The evidence migration seeds three model baselines for the `default` profile:
`MODEL-2026-11-04-04..05`, `MODEL-2026-11-04-06..07`, and
`MODEL-2026-11-04-10..11`. The full-run profile is a fresh profile and correctly
has none. Seeding a fresh profile would duplicate the historical chain; the
workflow now records both the active profile and the default reference.

## Detail — F3

The first correction named a 2022 `strategy_dev` 7-day slice. The service refused
to select windows because the declared label window is 2018-01-01..2019-12-31,
not 2022. A 2018 90-day slice (`sha256:f507bf96…`) selected 48 deterministic
windows with seed 7, and the same inputs reproduced the same window file. The
2024 bundle remains refused. The oracle, exit lab, chart, marks, and meta pass.
`check` requires a bundle that covers the 2020-2022 check window; the 2018 slice
does not, and a 2018-2022 model bundle exceeds the 5.6 GiB host. The check row is
therefore `UNVERIFIED`, not a pass. The full-run workflow now states this span
instead of the impossible 2022 slice.

## Detail — F5

The 30-day rerun (`sha256:1de9bcfc…`) produced 29 artifacts and a canonical
digest `sha256:25b4c2b8…`. `run fetch` downloaded 303 MB and verified every
artifact; `strategy/decisions.ndjson` alone is 12.6 MB. The fetched bytes are
kept under `09-runs/fetch-30d/` for the manifest. The earlier 8.3 MB mini fetch
was too small to exercise the path.

## Detail — F6

The local static descriptor uses the main repository's PKI plus distinct local
static credentials for the v3 role rules. `swarm.sh validate` and `render` pass
with `DESCRIPTOR=<local>`. The values are not committed and are not the live v3
host secrets; a live deployment still stages its own files at
`/etc/quantrule/secrets`.

## Detail — F7

The composed tier passed on the patched image: gateway healthy, product 1.9.6,
queue isolation and quorum/DLQ verified, and the v4/v5 canonical digests
matched. The accounts stack passed seeding, 17 isolation checks, five delivered
sign-in messages, admin sign-in, an admin run, `run email` (`sent:true`), and a
9 MB `.eml`; the inbox survived a Mailpit restart. The multi-host harness failed
before any run: its `wait_http` runs `docker exec <service> curl`, and the
product image contains no `curl`, so the data service was reported as not
answering even though it had started. The HA Docker-in-Docker lab started three
Swarm nodes but `dind.sh --images` stopped because the `patroni:lab` source image
is absent. Both rows are `UNVERIFIED` with their logs; no `Simulated HA` claim is
made.

## Verification and roles

The implementation is a sequential engineering pass, not an independent review.
The full gate, the second full run, the full-year model stage, the streaming
regression, the simulation bundle, the 30-day fetch, the local static
descriptor, and the second full-run report are the evidence. The Improvement
Verifier role remains separate; a finding moves to `Verified` only after that
check. The 2026-12-09 first report is unchanged.
