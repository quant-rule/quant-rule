# #1586 — Full-Run Findings Remediation

- Date: 2026-12-09 (UTC)
- Status: In Review
- Issue: [#1586](https://github.com/quant-rule/quant-rule/issues/1586)
- Branch: `fix/1586-full-run-remediation`
- Claim type: Behaviour Claim
- Owner: Engineering (Implementation), Release / Operations (rerun), Human (acceptance)

## 1. Intent

Fix the seven findings from the v1.9.6 full run in the proper workflow, then
complete a second full run where every row is Pass or an accepted `UNVERIFIED`.
The 2026-12-09 report remains history; the rerun gets a new dated report.

## 2. Root cause already established

The full-year coupled run did not fail in the model service. The model service
completed two `/internal/v1/model/bundle` requests in 355 s and 350 s with
status 200. The backtest worker restarted immediately after each model return.
`crates/quantrule-backtest-service/src/backtest/model_input.rs` still calls
`ObjectStore::get` for every model artifact, materialising the whole file in a
`Vec`. The runtime already has streaming `get_file` and `put_file`; the stage
worker and model service use them. The full-year bundle's 470 MB events,
920 MB readings, and multi-GB simulation file are the memory spike.

## 3. Scope

Included:

- stream model-bundle materialisation with `get_file`/`put_file`;
- add a regression test proving `get` is not used for model artifacts;
- correct the full-run workflow for the strategy_dev simulation, registry
  fallback, baseline source, large fetch, host preflight, and stop template;
- reconcile the baseline registry with the living architecture;
- run simulation, large fetch, composed, multi-host, HA DIND, and accounts email;
- run the second full run and commit its report and manifest.

Explicit non-goals:

- no model, strategy, or portfolio behavior change;
- no rewrite of the 2026-12-09 report;
- no fabricated baseline or digest;
- no `Real HA` claim;
- no repository secret or token.

## 4. Decisions

| Decision | Consequence |
|---|---|
| Stream model artifacts, do not load them | Removes the multi-GB `Vec`; the worker keeps only one file on disk at a time |
| Keep the full-year coupled run in the matrix | The model stage proves the streaming fix; the coupled fold still exceeds 5.6 GiB and the report records the limit |
| Simulation uses a 2018 `strategy_dev` window | The label window is 2018-2019 and the check window is 2020-2022; a 2022 slice selects no windows, and the 2024 bundle is correctly refused |
| Baselines are read from the registry, not hardcoded | The report records the current set; the architecture and registry are reconciled |
| Published image identity is checked through the release workflow when GHCR pull is unauthorized | The local pull limitation is recorded, never claimed as verified |

## 5. Work breakdown

| Step | Work | Owner |
|---:|---|---|
| 1 | Stream model materialisation and add the regression test | Implementation |
| 2 | Run the deploy/backtest tests and the full gate | Test Engineer |
| 3 | Build and start the patched image | Release |
| 4 | Re-run the full-year coupled cell | Release |
| 5 | Correct the full-run workflow and records | Implementation |
| 6 | Reconcile the baselines and run the read-only research check | Release / Quant Validator |
| 7 | Run simulation, large fetch, composed, multi-host, HA DIND, accounts | Release |
| 8 | Run the second full run and commit the report | Release / Verifier |
| 9 | Board Done and cleanup | Release |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | F2 root cause | The worker restart is explained by non-streaming model materialisation | Model logs 355 s/350 s 200; `model_input.rs` `get` calls | Cause identified | Model completed twice; worker restarted after each; `get` used for every artifact | Pass | Release Verifier | 2026-12-09 | No model-service defect |
| V02 | Streaming fix | Model artifacts use `get_file`/`put_file`, not `get` | Code diff; `rg 'objects.get' model_input.rs` | No `get` in the model path | No `objects.get` in the model materialiser; streaming regression present | Pass | Code Reviewer | 2026-12-09 | Implementation complete |
| V03 | Regression test | A fake store proves the materialiser never calls `get` and streams each file | `cargo test -p quantrule-backtest-service model_input` | Test passes | `model_artifacts_stream_and_never_load_a_whole_file ... ok` in the full gate | Pass | Test Engineer | 2026-12-09 | New test |
| V04 | Workspace gate | Full gate passes | `tools/gate.sh` | `gate passed: full` | `gate passed: full`; exit 0 | Pass | Test Engineer | 2026-12-09 | After the fix |
| V05 | Full-year coupled run | 527k-bar run succeeds with artifacts and digest | `run submit` / `run status` | Succeeded | Model stage succeeded; coupled run cancelled after the backtest worker restarted once; no digest | Accepted risk | Release Verifier | 2026-12-09 | UNVERIFIED capacity-gated at 5.6 GiB |
| V06 | Simulation | 2018 strategy_dev simulation exercises windows/series/chart/oracle/check/exit-lab/meta/mark | `simulation *` commands | All pass | Windows/series/chart/oracle/exit-lab/meta/mark pass; `check_incomplete` because the check window is 2020-2022 and the bundle is 2018 | Accepted risk | Release Verifier | 2026-12-09 | UNVERIFIED check row only; 2024 bundle refused |
| V07 | Baselines | Registry and architecture reconcile; human decision recorded | `baseline list`; architecture README | Agree | `default` 3, active profile 0; decision B recorded in the audit | Pass | Quant Validator | 2026-12-09 | Profile-scoped |
| V08 | Large fetch | A >10 MB artifact downloads and verifies | `stage fetch` / `run fetch` | >10 MB verified | 30-day rerun `run fetch`: 303 MB, 29 files verified | Pass | Test Engineer | 2026-12-09 | `09-runs/fetch-30d/` |
| V09 | Environment | Published digest evidence and `swarm.sh validate` recorded | Release run; local descriptor validate | Verified or documented `UNVERIFIED` | Release workflow 48191941366 and local descriptor pass; GHCR pull `UNVERIFIED` | Pass | Release Verifier | 2026-12-09 | Token lacks `read:packages` |
| V10 | Remaining phases | Composed, multi-host, HA DIND, accounts email | `test_tiers`, lab, accounts | Pass or accepted `UNVERIFIED` | Composed and accounts pass; multi-host harness lacks `curl`; DIND lab lacks `patroni:lab` | Accepted risk | Release Verifier | 2026-12-09 | UNVERIFIED multi-host and HA rows with logs |
| V11 | Second full run | New dated report and manifest; no open Major finding | Report + `sha256sum -c` | Complete | Report written; manifest verifies | Pass | Release Verifier | 2026-12-09 | `all-runs-verification-rerun.md` |
| V12 | Closeout | Board Done; worktree/branches removed; main only | Board, `git branch -a` | Clean | Pending the merge and cleanup | Pending | Release Verifier | 2026-12-09 | Final step |

## 6. Risks and recovery

- The streaming fix removed the whole-file model load, but the full-year coupled
  fold still exceeds 5.6 GiB: the backtest worker restarted once after the model
  return and the run was cancelled. The second run records the limit and uses
  `UNVERIFIED` for the coupled cell; the model stage itself succeeds.
- GHCR pull cannot be fixed without a `read:packages` token; the release
  workflow evidence is the fallback, and the local pull stays `UNVERIFIED`.
- The baseline registry may be intentionally clean; the human decides between
  restoring the accepted set and correcting the expected value.

## 7. Stop conditions

Stop and ask only if the streaming fix requires a model/strategy behavior change,
if the baseline decision changes the research record, or if the host cannot run
the full-year cell and the human must accept the capacity limit.
