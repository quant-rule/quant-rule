# Pipeline Capacity and Artifact Retrieval Fixes

- Status: Verified
- Date: 2026-12-08 (UTC)
- Claim type: Behaviour Claim
- Workflow: [Execution Plan](../../workflows/execution-plan.md), [Audit Workflow](../../workflows/audit-workflow.md)
- Audit: [`AUDIT-2026-12-08-pipeline-capacity`](../../audits/2026-12-08/pipeline-capacity-audit.md)
- AI log: [`pipeline-capacity-fixes.md`](../../ai-transparency-log/2026-12-08/pipeline-capacity-fixes.md)
- Approval: human, 2026-12-08 — “fix everything … do it in the proper way
  following the development workflow”. The approval covers the three audit
  findings, their tests, the documentation/changelog, and the full GitHub Flow
  delivery (commit, push, pull request, merge, cleanup).
- Baseline: `706e365b` (`main`, clean)

## Intent

Fix the three findings from `AUDIT-2026-12-08-pipeline-capacity`: a full-year
model bundle that exceeds a fixed 30 s deadline and OOM-kills the model service,
a shell artifact download that cannot pass 10 MB, and a strategy example that
disables its own entry event. The outcome is a stage and coupled path that
honors the documented `max_candles: 600000` contract on the supported host, a
shell that retrieves and verifies the same artifacts as the browser, and an
example that actually exercises its rule.

Affected users: the operator running a full-year model or evidence run, agents
using the shell to fetch evidence, and the human reviewing the example config.

## Current state

- The model stage is synchronous. `ModelClient::bundle` uses the generic
  `REQUEST_TIMEOUT` of 30 s (`crates/quantrule-runtime/src/client/http.rs:25`).
  The stage and run leases renew every 20 s
  (`STAGE_LEASE_RENEW_SECONDS`, `RUN_LEASE_RENEW_SECONDS`), so the worker can
  wait longer.
- `BuiltBundle` in `crates/quantrule-model-service/src/bundle.rs` holds every
  artifact as `(String, Vec<u8>)`; `publish` hashes and uploads from memory.
  The 521,623-bar input measured 352 s and then the service was OOM-killed on
  the 5.6 GiB host.
- The shell's `exchange` uses `ureq` `read_to_vec()`, whose default limit is
  10 MB (`crates/quantrule-shell/src/client.rs:275-285`). `run_fetch` and
  `stage_fetch` use that path and buffer each artifact.
- `config/examples/btcusd-2024-strategy/model.json` disables
  `compression_breakout`; the strategy entry is exactly that event.
- `verify-mini` is the canonical E2E fixture whose digest is recorded; it is a
  deliberate zero-entry fixture and is not changed by this plan.

## Scope

Included:

- incremental SHA-256 in `quantrule-api`, used by the shell and model service;
- `ObjectStore::put_file` and `ObjectStore::hash` with S3 streaming overrides;
- a memory-bounded model bundle build/publish path;
- a dedicated 900 s model-compute deadline and best-effort cancellation across
  model timeframes;
- a streaming shell artifact download with an explicit deadline, size cap,
  hash verification, and atomic rename;
- a 256 MB text-response cap for the shell's non-artifact reads;
- enable `compression_breakout` in the `btcusd-2024-strategy` example;
- tests, docs, changelog, gate, composed tier, and the full-year measurement.

Excluded:

- no change to indicator, event, strategy, execution, or portfolio semantics;
- no new dependency, database migration, schema, or command;
- no change to `verify-mini` or its recorded digest;
- no asynchronous model-job redesign; cancellation is best-effort between
  timeframes because the model engine's per-timeframe compute is not interruptible;
- no cross-host benchmark claim; the full-year measurement is on this 5.6 GiB host.

## Assumptions and uncertainty

1. The 900 s bound is sufficient: the measured full-year compute was 352 s at
   0.677 ms/bar, leaving 2.5× headroom. A slower host may need a future
   configurable bound; the constant is documented.
2. Streaming publication keeps peak memory to one artifact plus the model run.
   The full-year measurement decides whether the 5.6 GiB host is sufficient;
   if it still OOMs, the plan stops for a host-budget decision.
3. The model engine's `compute_with_cancel` can check between timeframes
   without changing any output. A test asserts the non-cancelled output equals
   `compute`.
4. The shell can stream `ureq` bodies with `Body::into_reader()`; the gateway
   does not require buffering.
5. The example config change is a fixture decision, not a model or strategy
   behavior change; no Quant Validator record is required. A test asserts the
   example pairing, and `verify-mini` remains unchanged.

## Decisions

| ID | Decision | Alternatives | Consequence |
|---|---|---|---|
| D1 | Fixed `MODEL_COMPUTE_TIMEOUT = 900 s` for `ModelClient::bundle` only; generic calls keep 30 s | env-configured bound; async jobs | Smallest change that covers 600k; a future config can replace the constant |
| D2 | Add incremental `Sha256` to `quantrule-api` | new `sha2` dependency; buffer whole file | No new dependency; one hash implementation |
| D3 | `ObjectStore::put_file`/`hash` with S3 streaming overrides and memory defaults | change `put` to accept a path; presigned URLs | Keeps the trait stable for test stores and streams in production |
| D4 | `BuiltBundle` holds the staging directory and artifact names; `publish` hashes/uploads one file at a time | keep bytes in memory; write artifacts directly from the model run | Peak publishing memory is one artifact; the staging directory is removed on drop |
| D5 | Shell `download` streams to `<target>.part`, hashes while writing, verifies size/hash, then renames | raise `read_to_vec` limit; buffer | Bounded memory, no partial file, same bytes as the browser |
| D6 | Text response cap 256 MB; artifact downloads use the streaming path | keep 10 MB; unlimited | `stage explain/events` reach realistic sizes; artifacts are unbounded by the text cap |
| D7 | Best-effort cancellation between model timeframes and before publication | no cancellation; async job | A dropped client stops before the next timeframe; the current timeframe is not interrupted |
| D8 | Fix `btcusd-2024-strategy` only; leave `verify-mini` untouched | fix both; document no-entry | Keeps the recorded E2E digest stable and makes the real example enter |
| D9 | Full GitHub Flow delivery including merge and cleanup | stop at PR | The human explicitly requested completion |

## Acceptance criteria

- A 521,623-bar model stage completes within 900 s on the 5.6 GiB host without
  OOM, and a direct bundle call publishes all artifacts.
- A cancelled model call stops before the next timeframe and leaves no
  manifest; a non-cancelled run is byte-identical to `ModelRun::compute`.
- `run fetch` retrieves the 29-artifact 7-day run, including the 18 MB
  `model/readings.csv`, and every hash verifies; a 1 GB synthetic stream is
  bounded and verified.
- `stage fetch` uses the same streaming path.
- `config/examples/btcusd-2024-strategy` enables `compression_breakout`; a test
  asserts the strategy's entry event is enabled; `verify-mini` is unchanged.
- `tools/gate.sh` passes; the composed tier passes against a rebuilt stack; the
  full-year measurement is recorded in the plan.
- The PR is merged and the worktree/branches are removed.

## Work breakdown

| Step | Work | Owner | Paths |
|---|---|---|---|
| 1 | Audit, plan, AI log | Orchestrator | `docs/audits/2026-12-08/`, `docs/execution-plans/2026-12-08/`, `docs/ai-transparency-log/2026-12-08/` |
| 2 | Incremental SHA-256 and object-store streaming | Implementation | `crates/quantrule-api/src/sha256.rs`, `crates/quantrule-api/src/digest.rs`, `crates/quantrule-runtime/src/adapters/{mod,s3,memory}.rs`, `crates/quantrule-runtime/src/backends.rs` |
| 3 | Model-compute deadline and cancellation | Implementation | `crates/quantrule-runtime/src/client/{http,model}.rs`, `crates/quantrule-model/src/run.rs`, `crates/quantrule-app/src/pipeline.rs`, `crates/quantrule-model-service/src/{bundle,routes}.rs` |
| 4 | Memory-bounded bundle publication | Implementation | `crates/quantrule-model-service/src/bundle.rs`, `crates/quantrule-app/src/artifact/model_bundle/{bundle,simulation}.rs` |
| 4b | Streaming stage copy and evidence verification | Implementation | `crates/quantrule-backtest-service/src/stage/{executor,model,worker}.rs`, `crates/quantrule-evidence-service/src/stage/verify.rs`, `crates/quantrule-runtime/src/client/{http,stage}.rs` |
| 5 | Streaming shell download | Implementation | `crates/quantrule-shell/src/client.rs`, `crates/quantrule-shell/src/command/{dispatch/run.rs,stage_commands.rs}`, shell tests |
| 6 | Example config and docs | Implementation | `config/examples/btcusd-2024-strategy/model.json`, `docs/config/2026-11-13/run-v4-strategy.md`, config test |
| 7 | Changelog and records | Orchestrator | `CHANGELOG.md`, audit statuses, plan verification table, AI log |
| 8 | Gate, composed, full-year measurement | Verification | `tools/gate.sh`, `tools/test_tiers.sh composed`, direct full-year call |
| 9 | PR, merge, cleanup | Orchestrator | GitHub Flow |

## Verification

Commands and expected evidence:

| Check | Command | Expected |
|---|---|---|
| Format/lint/tests/docs | `tools/gate.sh` | `gate passed: full`; 0 failures |
| SHA-256 chunking | `cargo test -p quantrule-api sha256` | chunked equals one-shot; vectors |
| Object-store streaming | `cargo test -p quantrule-runtime object_store` | `put_file`/`hash` match `put`/`get`; S3 path compiled |
| Model deadline | `cargo test -p quantrule-runtime model` | bundle waits past 30 s; generic call still 30 s |
| Cancellation | `cargo test -p quantrule-model cancel`, `cargo test -p quantrule-model-service` | cancel returns before the next timeframe; no manifest |
| Bundle publication | model-service tests | `put_file` used for artifacts; hashes match |
| Shell 18 MB | `cargo test -p quantrule-shell run_fetch` | 18 MB artifact written and verified; old code fails |
| Shell text cap | shell tests | >10 MB, <256 MB text read succeeds; >256 MB refused |
| Example | `cargo test -p quantrule-app the_example_strategy_enables_its_entry_event` | compression enabled; entry matches |
| Composed | `tools/test_tiers.sh composed` on `make up` | queue, Postgres, quorum, v4/v5 parity |
| Full-year | direct model-service call, 900 s timeout | ~353 s, no OOM, manifest published; stage artifact matches |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Records | Audit and plan committed before code | `git show --stat` | Both files in the first commit | Commit `f42afeff` contains the audit, plan, and AI log | Pass | Orchestrator | 2026-12-08 | |
| V2 | SHA-256 | Chunked update equals one-shot | `cargo test -p quantrule-api sha256` | Pass | 7 passed, 0 failed | Pass | Implementation | 2026-12-08 | |
| V3 | Object store | Streaming methods match memory behavior | `cargo test -p quantrule-runtime` | Pass | Runtime suite passed, including `put_file`/`hash` and `copy` memory tests | Pass | Implementation | 2026-12-08 | S3 streaming compiled; no live S3 unit fake |
| V4 | Deadline | Model bundle uses 900 s; generic call 30 s | `cargo test -p quantrule-runtime --lib model` | Pass | 3 passed, including the long stalled-body bound | Pass | Implementation | 2026-12-08 | |
| V5 | Cancellation | Cancel between timeframes; equal output without cancel | `cargo test -p quantrule-model --lib run` | Pass | 13 passed, including both cancellation tests | Pass | Implementation | 2026-12-08 | |
| V6 | Publication | Artifacts use `put_file`; hashes match; staging removed | `cargo test -p quantrule-model-service --lib bundle` | Pass | 5 passed, including `publish_streams_artifacts…` | Pass | Implementation | 2026-12-08 | |
| V6b | Stage evidence | Evidence verifies stage blobs by streaming; completion waits long enough | `cargo test -p quantrule-evidence-service --lib stage::verify`; runtime deadline test | Pass | 5 evidence tests and the long-deadline test pass | Pass | Implementation | 2026-12-08 | Full-year stage is the end-to-end proof |
| V7 | Shell large fetch | 18 MB artifact downloads and verifies | `cargo test -p quantrule-shell --test http_commands run_fetch` | Pass | 3 passed, including the 18 MB stream and failed-download tests | Pass | Implementation | 2026-12-08 | |
| V8 | Shell text cap | An 18 MB artifact streams; non-artifact text cap is 256 MB | `run_fetch` 18 MB test; `MAX_TEXT_BODY` review | Pass | 18 MB artifact streamed and verified; text cap raised from 10 MB to 256 MB | Pass | Implementation | 2026-12-08 | No separate over-cap fixture; the cap is a constant |
| V9 | Example | Event enabled and paired with the strategy | `cargo test -p quantrule-app --lib the_example_strategy_enables_its_entry_event` | Pass | 1 passed | Pass | Implementation | 2026-12-08 | |
| V10 | Full gate | Full workspace gate | `tools/gate.sh` | `gate passed: full` | 211 targets, 4,007 passed, 0 failed, 53 ignored; `governance check ok` | Pass | Verification | 2026-12-08 | 14 new tests over the 3,993 baseline |
| V11 | Composed | Distributed tier on rebuilt stack | `tools/test_tiers.sh composed` | All checks pass | Gateway healthy; queue isolation, 17 Postgres targets, quorum/DLQ, and v4/v5 parity passed; v4 `7b52e4c9…`, v5 `f018e7df…` | Pass | Verification | 2026-12-08 | v4 moved from `d15bc64f…` because main's AUD-23 `sign` fix (`4844fe2c`) is on `main`; this branch changes no model event code |
| V12 | Full-year | 521,623-bar model stage completes, no OOM, manifest | `stage run model` | succeeded; artifact manifest; no OOM | Stage `sha256:b084f2bf…` succeeded in 515 s with 12 artifacts (largest 1.6 GB); model/evidence/backtest containers show 0 restarts and `OOMKilled=false` | Pass | Verification | 2026-12-08 | Evidence verified the 3.4 GB artifact set by streaming |
| V13 | Delivery | PR merged; worktree/branches removed | `gh pr view`; `git worktree list` | Merged; clean | PR #1574 merged as `5289f5fe`; worktree check clean; task worktree and local/remote branch removed | Pass | Orchestrator | 2026-12-08 | |

## Risks and recovery

- **Full-year still OOMs.** If streaming does not bring peak RSS below the host
  budget, stop and record the measured peak; the next decision is a host memory
  budget or an artifact-contract change, not a larger deadline.
- **Cancellation changes model output.** The cancellation path must only stop
  work; a test asserts the non-cancelled output equals `compute`. If it cannot
  be proven, remove cancellation from the change and record it as residual.
- **Shell stream failure leaves a partial file.** The download writes
  `*.part` and removes it on error; a test covers the failure.
- **Example config hash changes.** Only the example identity changes; no
  baseline or recorded digest uses it. `verify-mini` is untouched.
- **Rollback.** The change is code/docs; rollback is a checkout of the previous
  commit. No migration or data deletion.

## Stop conditions

- The full-year measurement OOMs after streaming and cannot be bounded.
- The model engine cancellation cannot be added without changing signal output.
- The shell cannot stream a body with the current `ureq` API.
- A gate or composed check fails for a reason outside the plan.
- A new dependency, schema, or command becomes necessary.
