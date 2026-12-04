# AI transparency log — Full-application audit remediation plan, 2026-12-03

- Date: 2026-12-03 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), stage 2
  (Remediation Plan), and [Execution Plan](../../workflows/execution-plan.md).
  Claim type: `Behaviour Claim`; no model, strategy, edge, or profitability
  claim.
- Intent: turn the approved 2026-12-03 audit into one reviewable remediation
  plan with finding-to-work-item traceability, ordered dependencies, decisions,
  risks, stop conditions, and a verification table.
- Boundary: no code, test, configuration, registry, issue, pull request, or
  board item was changed. The only files added are the plan and this log. No
  commit, push, merge, release, deployment, or worktree was created. The audit
  document was moved from `Open` to `Triaged` by the Planner after the human
  approved the audit and the Planner re-read the findings; no finding is
  `Verified`.

## What was read

- The full audit document and its 31 findings, the 2026-11-29 and 2026-11-30
  audit records, the 2026-11-29 remediation plan, the 2026-11-29 refactor
  assessment and its follow-up plan, the v1.8.0 release/readiness records, and
  the 2026-12-03 v1.8.1 DinD plan.
- The Audit Workflow, Execution Plan Workflow, run contract, release/index,
  change-scope, data-lifecycle, backtest, and recordkeeping documents.
- The code paths cited in the audit for the Critical object deletion, the
  reference graph, stage fencing, strategy/risk, model events, gateway/runtime
  limits, the data ladder, browser state, and the governance checkers.

## Method and evidence

1. Re-read all 31 findings against `2a43a789`. None is `Stale` or `Duplicate`;
   the four prior `Fixed` findings `AUD-2026-11-30-02`, `-04`, `-36`, and `-38`
   are treated as incomplete closures, not duplicates.
2. Grouped the findings into ten work items: P1 retention, P2 reference graph,
   P3 stage fence, P4 data ladder/ingest, P5 transport, P6 strategy/risk, P7
   model events, P8 clients, P9 records/docs/gate, and P10 verification.
3. Recorded the decisions that are not already settled: the audit state model
   (D1), object-deletion ownership (D2), stage citation transaction (D3), stage
   manifest fence (D4), minimum holding (D5), per-trade risk (D6), model event
   semantics (D7), ladder cache (D8), browser state (D9), and closure records
   (D10). The model/strategy decisions are routed to the Quant roles.
4. Built the verification table with 21 rows, one or more per work item and
   closure step. Every row is `Pending`; no observed result is invented.
5. Updated the audit statuses from `Open` to `Triaged` after the human approved
   the audit and the Planner review. The audit document now records the Planner
   note and links this proposed plan.
6. Ran the governance link, document-length, term, execution-plan, and full
   `check --all` checkers on the new plan and log. `qr-governance check --all`
   passes with the audit triaged and the plan `Approved`; the plan rows stay
   `Pending` because the plan is not implemented.

## Verification

- Plan:
  [`docs/execution-plans/2026-12-03/full-application-audit-remediation.md`](../../execution-plans/2026-12-03/full-application-audit-remediation.md).
- AI log: this file.
- Audit:
  [`docs/audits/2026-12-03/full-application-audit.md`](../../audits/2026-12-03/full-application-audit.md).
- The plan is `Approved`; no implementation has started. The
  verification table has 21 `Pending` rows and no claimed result.
- The model/strategy work items P6 and P7.1–P7.3 require the Quant Researcher,
  Quant Developer, and Quant Validator; the plan does not claim independent
  validation.

## Learning and rejected suggestions

- The Planner did not split the 31 findings into 31 separate fix issues. The
  ten work items group findings that share a root cause, a schema boundary, or a
  single verification surface; the traceability table keeps every finding.
- The Critical object-deletion finding was not re-filed as several findings.
  The shared-blob path, the recreated-run path, and the missing TTL event are
  one retention lifecycle with one owner.
- The audit state model is not silently changed. D1 records the options and
  recommends one state machine; the human approval gate covers the methodology
  change, and the audit/release checkers are updated only after that approval.
- The plan does not propose a new model hypothesis or a strategy threshold
  change. The model findings are contract/implementation corrections; the Quant
  roles decide whether a behavior change needs re-baselining.

## Decisions left to the human

- Approve or reject this plan and decisions D1–D10.
- Approve the Quant protocol for P6 and P7.1–P7.3 before implementation.
- Accept or reject any residual risk that cannot reach `Pass`.

## P1 execution note (2026-12-03)

- P1 is implemented in `fix/full-application-audit-retention`:
  - `crates/quantrule-evidence-service/src/object_deletions.rs` rechecks the
    live run/stage owner before deleting a key, skips a whole event when its
    record id was recreated, and marks a pending event complete when every
    remaining key is owned;
  - `crates/quantrule-evidence-service/src/stage/postgres_retention.rs` carries
    the TTL transaction and writes a `stage.retention_events` row with the
    manifest and blob keys; the extraction keeps `postgres.rs` under the
    1,000-line limit;
  - `crates/quantrule-evidence-service/tests/stage_conformance.rs` adds the
    shared-blob sweep and TTL-event Postgres regressions; the new
    `retention_objects.rs` adds the recreated-run regression;
  - `CHANGELOG.md` records the fix.
- Verified locally: `cargo check -p quantrule-evidence-service --all-targets`,
  `cargo clippy -p quantrule-evidence-service --all-targets -- -D warnings`,
  `cargo test -p quantrule-evidence-service --lib` (98 passed), and
  `cargo test -p quantrule-evidence-service --test stage_conformance` (1 passed,
  3 ignored). The final isolated `tools/gate.sh` printed `gate passed: full`;
  201 `test result:` lines reported 3,788 passed, 0 failed, and 42 ignored.
- The Postgres regressions were executed against a disposable local
  `postgres:17` container: `stage_conformance` 3 passed (store conformance,
  shared-blob sweep, TTL event/failed-store/retry) and `retention_objects`
  1 passed (recreated run). V01 and V02 are `Pass`; the independent
  Improvement Verifier pass is still pending.
- One earlier gate run failed with seven missing test binaries because two
  gate processes shared the same `target/gate` directory; the final isolated
  run passed. This is a harness/process observation, not a code failure.
- P1 was committed as `b206cd28`; no push, PR, or merge was made.
- Post-merge closure hardening: the Postgres erase receipt now marks object
  deletion as deferred, so the route does not delete content-addressed blobs
  immediately. The sweep waits 15 minutes after the event before deleting a
  blob; a different run can therefore publish the same digest between its
  upload and artifact-row commit without losing the object. A new
  `retention_objects` regression proves a recent event leaves the blob and an
  aged event removes it. The memory store has no sweep and keeps its immediate
  best-effort delete.


## P2.1 execution note (2026-12-03)

- `pg_add_artifact_reference` now checks the profile-scoped
  `stage.runs.artifact_id` under a row lock before inserting; a missing stage
  returns 0 instead of creating a dangling citation.
- The stage internal add route returns `stage.not_found` on 0; run submission
  fails with `stage.not_found` and releases the unowned references; the startup
  reconciler skips a 0.
- The memory store applies the same ownership check.
- `stage_conformance` covers the missing artifact, the present citation, and the
  post-delete citation; memory and Postgres tests pass.
- P2.2 (durable stage/signal citation release tombstones and reconciler) is not
  implemented.


## P2.2 execution note (2026-12-03)

- Migration 29 adds `runs.artifact_reference_releases`.
- The run erase transaction writes stage/signal citation tombstones and re-arms
  an existing tombstone, so a repeated erase is not mistaken for a release.
- `release_citations_all` releases stage citations through the stage store and
  signal citations through the data client; a `404` confirms the signal is gone.
  A missing owner leaves the tombstone pending.
- The reconciler is spawned in the evidence service.
- `retention_objects` covers the tombstone, the stage sweep, the missing data
  client failure, and the signal retry; Postgres tests pass.
- Migration 29 is pinned in `deploy/postgres/migration-ledger.json`; the
  migration contract test passes.
- The final isolated `tools/gate.sh` printed `gate passed: full`; 202
  `test result:` lines reported 3,789 passed, 0 failed, and 44 ignored.
- P2.1/P2.2 were committed as `c6a1ccc7`; no push, PR, or merge was made.


## P3 execution note (2026-12-03)

- `StageManifest::term_key` scopes every attempt's manifest to its lease term;
  the legacy shared key remains a read-only compatibility fallback.
- The worker writes and removes only its own term key. A stale attempt's
  cleanup therefore cannot remove the live attempt's manifest.
- The verifier and the upstream strategy, portfolio, and promoted-model readers
  try the live term key first and fall back to the legacy key only when the
  term key is missing.
- Stage erase and TTL name every possible attempt manifest plus the legacy key;
  the object-deletion sweep classifies `stages/{id}/manifest-{term}.json` as a
  stage manifest.
- `a_stale_attempt_cleanup_keeps_the_live_term_manifest` claims term 2 while
  term 1 publishes, then proves term 1 removed only its own key.
- `stage_conformance` Postgres tests, `stage_citation`, and `retention_objects`
  pass against a disposable Postgres 17.
- The isolated `tools/gate.sh` printed `gate passed: full`; 202
  `test result:` lines reported 3,791 passed, 0 failed, and 44 ignored.
- P3 is included in the same change; no push, PR, or merge was made.


## P4 execution note (2026-12-03)

- Dataset erase writes every source and derived ladder key into the retention
  tombstone; a new Postgres sweep retries a failed delete under the source and
  ladder guards. Migration 10 adds `object_keys` and `objects_deleted_at` and is
  pinned in the migration ledger.
- The ladder cache is versioned (`ladder/v1`) with a manifest that carries the
  content hash. A read verifies the hash before serving; a missing or corrupt
  cache is recomputed. A read that started before an erase rechecks the source
  under the ladder guard and does not recreate the cache.
- `LadderSummary::push` validates the whole row, including every bucket volume
  sum, before it mutates the summary. A rejected row leaves the summary equal to
  one that never saw it.
- Config upload rejects a pack cited under the wrong kind. Spool and ingest I/O
  failures map to `500 internal`; a malformed CSV still maps to
  `400 dataset.invalid`.
- Postgres `retention_objects` 3 passed, `catalog_conformance` 1 passed, and the
  migration contract 5 passed against a disposable Postgres 17.
- The isolated `tools/gate.sh` printed `gate passed: full`; 204
  `test result:` lines reported 3,801 passed, 0 failed, and 47 ignored.
- P4 is included in the same change; no push, PR, or merge was made.


## P5 execution note (2026-12-03)

- The gateway strips the documented `/api/v1` base before selecting a transfer
  deadline, so uploads, downloads, model computes, and signal routes get the
  15-minute bound on both the official and root forms.
- A paused-time route test sends a 31-second upstream response through
  `/api/v1/catalog/datasets` and `/api/v1/model/compute` and receives `200`.
- The internal client keeps the 8 MiB typed JSON cap and gives pack reads a
  separate 64 MiB cap. Signal reads are content-addressed and exempt from the
  pack cap: a >8 MiB and a >64 MiB `signal_bytes` read resolve, while a >64 MiB
  pack `get_bytes` read and a typed JSON body over 8 MiB are still refused.
- The gateway test target uses Tokio's `test-util` feature for paused time; this
  is a dev-only feature of the existing dependency.
- The isolated `tools/gate.sh` printed `gate passed: full`; 204
  `test result:` lines reported 3,807 passed, 0 failed, and 47 ignored.
- P5 is included in the same change; no push, PR, or merge was made.


## P6 execution note (2026-12-03)

- The human approved the P6 protocol before implementation; it is recorded at
  `docs/governance/2026-12-03/p6-strategy-risk-protocol.md`.
- An early strategy exit is latched in runner state and emitted at the first
  eligible bar. A flat position clears the latch, so a protective stop or target
  ends the pending exit with the trade. The coupled and signal-mode runners use
  the same `gate_exit` decision.
- ATR risk sizing subtracts two operation commissions from the risk budget and
  includes entry/exit slippage and execution fees in the per-unit loss. The
  post-merge Quant Validator found that a next-open stop gap and a large entry
  gap could still exceed the cap. The fix recomputes the quantity from the actual
  entry fill and uses a guaranteed protective stop when the cap is active; the
  engine tests cover both gap paths and the two-sided bracket path. An absolute
  price stop remains rejected with `unbounded_price_stop` while the cap is
  enabled.
- `the_portfolio_stage_waits_for_the_minimum_holding` now uses one exit at bar 1
  with `min_holding_bars = 3` and fills at bar 5. A price-stop fixture records
  `unbounded_price_stop` and opens no position. The coupled/stage parity test
  passes.
- The post-merge gap fix adds `RiskBudget` in
  `crates/quantrule-backtest/src/execution/risk.rs`, applies it after the actual
  entry fill in `engine/entry.rs` and `engine/bracket_entry.rs`, and makes
  `engine/exit.rs` fill a gapped protective stop at its guaranteed trigger when
  the budget is active. The engine tests
  `a_guaranteed_stop_caps_a_next_open_gap`,
  `a_guaranteed_stop_caps_a_short_next_open_gap`,
  `an_entry_gap_is_sized_on_the_actual_fill`, and
  `a_risk_budget_caps_a_gapped_bracket_entry` cover both sides and both entry
  paths. The Quant recheck then found that a favorable mark before a stop gap
  could enlarge the exit commission. The ledger now charges both commissions on
  the position's entry equity, so the reserve is exact; the ledger tests and the
  golden fixture were updated deliberately. The protocol amendment records the
  gap convention and the entry-equity commission basis.
- Quant Validator pass was run sequentially by the same agent, not by an
  independent agent: `quantrule-app` policy 14 passed; the two portfolio-stage
  fixtures and the coupled parity test passed.
- The isolated `tools/gate.sh` printed `gate passed: full`; 204
  `test result:` lines reported 3,815 passed, 0 failed, and 47 ignored.
- Existing baselines did not change in the gate; no re-baseline was required.
- P6 is included in the same change; no push, PR, or merge was made.


## P7 execution note (2026-12-03)

- The human approved the P7 protocol before implementation; it is recorded at
  `docs/governance/2026-12-03/p7-model-event-protocol.md`.
- The registry formula now names `context_code=2` for compression and the
  two-close VWAP break predicate. Gap continuation and fade are symmetric
  body-relative events; concentration requires a strict 0.5 crossing.
- A contiguous `session_age=0` boundary emits the prior close and new open and
  never compares the prior session's range.
- Structure break/BOS/CHOCH compare the previous close with the current pivot.
  A missing panel timestamp resets the previous pivot, as a missing reading does.
- `effective_json` writes `defaults`, `structure.scale`, and the MACD predicate
  list; `parse_v4` reproduces the effective settings.
- The extended event golden fixture and the generated verification matrix were
  regenerated deliberately for the changed predicates.
- Quant Validator pass was run sequentially by the same agent, not independently:
  the model tests, the named fixtures, including the two-close VWAP fixture, and
  the full gate passed.
- The isolated `tools/gate.sh` printed `gate passed: full`; 204
  `test result:` lines reported 3,820 passed, 0 failed, and 47 ignored.
- No strategy baseline was re-run; the model event fixture changed, not a
  strategy backtest result.
- P7 is included in the same change; no push, PR, or merge was made.


## P8 execution note (2026-12-03)

- The central profile scope now exposes one revision that changes on a profile
  switch, a lost gateway, or a contract mismatch. Overview, Programme, Inspect,
  Configs, and Runs observe it, clear their panel-local selection, and drop a
  response that started before the revision moved. The stage store also bumps
  its generation on select, back, and delete, and its event, explanation,
  decision, and portfolio reads require the selected stage id.
- The Inspect dataset falls back to the active profile's first dataset when the
  previous data version leaves the list, closing the second half of the same
  race.
- The shell now gives `run trades` the contract's 1000-row maximum while the
  other table commands keep 200.
- Deferred-response Playwright cases cover Overview, Programme, Inspect, config
  inspection, bulk archive, model-stage events, and strategy-stage explanation.
  Each keeps B selected and asserts that A's content and ids do not land.
- `bun run check` reported 0 errors and 0 warnings; `bun test` passed 274;
  `bun run build` completed; Chromium e2e passed 122. The targeted shell HTTP
  fixture passed 3, including `--limit 500`, `1000`, and the `1001` refusal.
- The isolated `tools/gate.sh` printed `gate passed: full`; 204
  `test result:` lines reported 3,821 passed, 0 failed, and 47 ignored.
- No model, strategy, execution, portfolio, or analytics behavior changed, so no
  Quant Validator record is required for P8.
- P8 is included in the same change; no push, PR, or merge was made.


## P9 execution note (2026-12-03)

- D1 was implemented as approved with the plan: a draft audit may publish
  `Open` findings and `audit-backlog` ignores them until the document is
  published; `release-audit` requires a Critical/Major on a release note dated
  2026-12-03 or later to be `Verified` or a dated human `Won't fix`. The v1.8.0
  note is historical and carries a dated correction withdrawing its closure
  claim. The 2026-11-29 plan is `Superseded`; refactor findings 04/05/07 are
  `Refactored` until the Refactor Verifier passes V15.
- `AGENTS.md` now names the v3 `research.improvement_runs` record and defines
  `data_version` as the catalog digest, with the config's caller-set string
  named as a source/coverage label. `docs/workflows/run-contract.md` and the
  data contract use the same distinction.
- The client-conformance page names 107 views and a governance check compares
  that count to the contract. The links checker validates local fragments. The
  registry anchor now points to section 1, the Backtest Workflow lists
  `metrics.json`, and a manual check compares the two digest documents.
- ADR-13 is superseded by the five-test-tier decision; `characteristics.md` and
  the ADR index use the new decision. The supply-chain boundary is the released
  `v1.6.0` tag, and the change-scope table says the local `full` mode runs the
  workspace gate while the browser suite runs separately.
- The etcd client leaf is now `clientAuth` only. A regenerated leaf under a
  temporary directory showed `TLS Web Client Authentication`; the server and
  peer leaves still show both usages.
- Coupled strategy provenance records `config.model_input_hash`, and the worker
  guard compares it with the model bundle's `config_hash`; the worker fixture
  reads both provenance files and fails on a mismatch.
- The isolated `tools/gate.sh` printed `gate passed: full`; 204
  `test result:` lines reported 3,829 passed, 0 failed, and 47 ignored.
  `qr-governance check --all` printed `governance check ok`.
- No web code changed in P9, so the browser suite was not rerun. No model,
  strategy, execution, portfolio, or analytics computation changed; no Quant
  Validator record is required.
- P9 is included in the same change; no push, PR, or merge was made.


## P10 execution note (2026-12-03)

- The verification pass ran the full gate, browser suite, the official
  disposable Postgres tier, and the composed Compose tier. The full gate
  printed `gate passed: full`; 204 `test result:` lines reported 3,836 passed,
  0 failed, and 48 ignored. The browser suite reported `svelte-check` 0 errors
  and 0 warnings, 274 `bun test` passes, a successful build, and 122 Chromium
  e2e passes.
- `tools/postgres_composed.sh` passed 15 targets plus the four-database
  owner/app role bootstrap. The script now includes the data and evidence
  retention suites and the stage-citation suite; the shared-table tests are
  serialized so a global sweep cannot consume another test's event.
- The composed tier ran against a separate `quantrule-p10` Compose project with
  fresh volumes; the existing `quantrule` volume was left untouched. It reported
  queue isolation, the Postgres tier, and v4/v5 canonical-digest parity. The
  disposable project and its volumes were removed afterward.
- The independent review sessions found gaps that were fixed before closure:
  the stage delete now locks the stage row across the citation check and
  delete; the failed-submission and stage-release tombstones have failure
  injection tests; the AGENTS run-record check is a governance test; the
  gap-fade verification path and session formulas were corrected; the coupled
  decision record keeps the execution bar and adds explicit condition fields;
  the coupled parity test now exercises a latched early exit. The
  Improvement Verifier recheck passed; the Quant Validator passed after the
  golden and clippy regressions were removed; the Refactor Verifier passed V15
  and REF-04/05/07 are `Verified`.
- The reviewers were fresh subagent sessions in the same model family
  (DeepSeek V4.1 Flash), not different-model reviews and not human reviews.
  The human remains the final acceptance authority. The audit statuses remain
  `In progress` until the branch is merged; the post-merge Improvement
  Verifier is the only route to `Verified`.
- Residual model assumptions are disclosed rather than hidden: the capped
  protective stop is a guaranteed execution convention, not a venue guarantee;
  funding is a separate holding cost outside the initial-stop sizing budget;
  and `per_trade_risk = 1.0` keeps the normal gap-fill convention. The earlier
  sizing-unit ATR assertion is now backed by engine-fill gap fixtures for long,
  short, entry-gap, favorable-mark, and bracket-entry paths.
- P10 is included in the same change; no push, PR, merge, tag, or deployment was
  made.


## Post-merge closure (2026-12-03)

- The post-merge Improvement Verifier re-read the merged tree at `0aec1306`
  and found seven Major findings that could not move to `Verified`: the >64 MiB
  signal read, the run-blob publish race, the ATR gap paths, the missing
  independent Quant pass, the record drift, the bare `Won't fix` acceptance, and
  the final tier evidence.
- The closure fixes:
  - content-addressed signal reads use `get_signal_bytes`, which is exempt from
    the 64 MiB pack cap; the pack read keeps its cap;
  - a database run erase leaves content-addressed object deletion to the sweep,
    which waits 15 minutes before deleting a blob; the receipt reports the bytes
    that became unreferenced;
  - `release-audit` accepts `Won't fix` only in a dated human status cell;
  - the ladder-key, Planner, and V20 record drift is corrected.
- The fresh Quant Validator independently reproduced `-05` and `-12` through
  `-15`. Its first `-06` recheck still failed: a next-open stop gap and an entry
  gap could exceed the budget. The closure added `RiskBudget` and a guaranteed
  protective stop. A second recheck found the exit commission could be charged
  on a marked-up equity; the ledger now charges both operation commissions on
  the position's entry equity. The final Quant recheck passed all six findings:
  the no-gap, stop-gap, entry-gap, favorable-mark, and bracket-entry cases stay
  within the 100.00 budget, and the total commission is exactly
  `2 * rate * entry_equity`. The Quant disclosed that funding is a separate
  holding cost and that the guaranteed stop is an execution-contract
  assumption.
- The full `quantrule-backtest` library suite passed 223 tests; the ledger
  golden fixture changed by exactly one trade and one equity row to the
  entry-equity commission values. The app library, v5 goldens, and worker suite
  passed. The browser suite reported `svelte-check` 0/0, 274 `bun test` passes,
  a successful build, and 122 Chromium e2e passes.
- The final full gate printed `gate passed: full`; 204 `test result:` lines
  reported 3,848 passed, 0 failed, and 49 ignored. The final disposable Postgres
  tier passed 15 targets plus the four-database owner/app role bootstrap. The
  composed tier reported queue isolation and v4/v5 canonical-digest parity from
  the `quantrule-closure` stack. The disposable stack and its volumes were
  removed. The fresh Improvement Verifier recheck is recorded after this note,
  followed by the branch/worktree cleanup.

## Final post-merge verifier (2026-12-03)

- A fresh Improvement Verifier subagent in the same model family (DeepSeek
  V4.1 Flash) reviewed `HEAD 0aec1306` plus the staged closure tree. This is not
  a different-model review and not a human review; no human approval is claimed.
- The verifier returned **PASS**. It confirmed all 31 findings are `Verified`
  with 0 `Open`/`Fixed`/`Triaged`, the seven post-merge gaps are closed, the
  ledger golden diff is exactly the two documented commission rows, no test was
  weakened or newly ignored except the new Postgres-only grace test, and the
  Quant disclosure is honest.
- Commands reported by the verifier: `governance check ok`; runtime HTTP tests
  10 passed; risk unit tests 4 passed; risk engine tests 10 passed; the gapped
  bracket test 1 passed; ledger tests 23 passed; policy tests 17 passed;
  release-audit tests 10 passed. Supporting suites: backtest 223 passed, app 381
  passed, evidence service 100 passed.
- Cleanup state at verification: only the `main` and closure worktrees remain;
  the task worktree and branch are gone; no `quantrule-closure` containers or
  volumes remain. The closure branch is the delivery branch and is removed after
  merge.
- Residual model assumptions remain the disclosed funding exclusion and the
  guaranteed-stop execution convention; no blocking functional gap remains.
