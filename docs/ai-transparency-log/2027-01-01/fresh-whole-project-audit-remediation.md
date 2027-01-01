# Fresh Whole-Project Audit Remediation — AI Transparency Log

- Date: 2027-01-01 (UTC)
- Work item: Planner and implementation stages — remediation plan for the fresh whole-project audit
- Plan: `docs/execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md`
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)

## Intent and boundary

- After the human approval message `aprove proceed`, performed the Planner stage
  of the Audit Workflow for the newly published audit:
  `docs/audits/2027-01-01/whole-project-audit.md`.
- Re-verified the 26 recorded findings against the current baseline
  `c0346d85`; recorded no stale or duplicate finding.
- Published the audit (status `Draft` to `Published`), moved every finding from
  `Open` to `Planned`, linked each finding to the proposed remediation plan,
  and wrote one `Proposed` execution plan with decisions, work packages,
  traceability, risks, stop conditions, and a verification table.
- Boundary: no implementation, code/test change, commit, push, issue/PR
  creation, merge, release, or deployment was performed. No issue number was
  invented; proposed issue titles are recorded as `pending` until plan approval
  and later issue creation.

## Verification and evidence

- The audit document's evidence was re-read against current files and commands;
  all 26 findings remain reproducible on baseline `c0346d85`.
- `cargo run --quiet -p quantrule-governance -- check --all` passed after the
  audit status/link update, plan, and this transparency log were written.
- `git status --short --branch` shows only the audit/plan/log artifacts in the
  dedicated worktree; no source code or tests were modified.
- The plan verification table has one `Pending` row per finding plus model,
  cross-cutting gate, documentation, traceability, and cleanup closure rows.
- Live composed, multi-host, HA, and DR lab tiers were not executed; the plan
  records them as explicit verification gaps/limitations rather than claiming
  observed results.

## Learning

- Model correctness fixes cannot be mixed with ordinary code fixes without the
  Quant Researcher / Quant Developer / Quant Validator route and a new frozen
  model edition; the plan keeps WP-01 gated on a human edition-date decision.
- The audit's findings cluster into repeated structural causes: hand-maintained
  duplicate route/deadline/navigation/format tables, stale frozen-date paths,
  and tests that cover only the happy-path baseline; the plan addresses each
  cluster with targeted regression tests first and shared tables where useful.
- No issue numbers may be invented; the plan uses proposed issue titles and
  leaves issue/PR references pending until the human approves the plan.

## Implementation stage

- After the human approved proceeding, implemented WP-02 through WP-12 in the
  dedicated worktree without creating commits, pushes, issues, PRs, releases,
  deployments, or destructive Git operations. WP-01 (`chaikin_oscillator` zero
  range and `confirmed_pivot_rejection` pivot-kind semantics) was stopped at
  the plan's stop condition because the human has not selected the new frozen
  model edition date or registry revision; no model behavior, model contract,
  registry, or model golden was changed. The full workspace gate passes for the
  implemented work.
- Implemented fixes: gateway compute/render GET deadlines and event path
  deadline preservation; PDF `Content-Length` forwarding and production schema
  assertion; shell profile exclusive symlink-safe temp writes; model-service
  event inspection at `EXTENDED_SERIES`; evidence-service streaming staging and
  narrow-column projection for large `model/readings.csv` in analysis/charts;
  change-scope classification and model contract test include at
  `docs/model/2027-01-06/price-core.md`; browser binding route metadata, shared
  palette/Help navigation and focus, Overview baseline query loading, Strategy
  notice wording; shared browser/shell metric formatting fixture and shell
  dataset history default; manual/config/deadline documentation corrections;
  gateway `/ready` backtest probing, Compose/render configuration, and soak
  `/ready` sampling; scratch DR bucket-scoped policy, clean-restore queue rule,
  and readiness gate; local rendered queue secret fallback; object-archive
  restore direction/defaults; and runtime compute-limit allowlist
  documentation.
- Added or updated regression tests: gateway deadline/readiness/PDF tests,
  shell profile/history/metric tests, model-service 100,001-row event test,
  evidence 128 MiB streamed fixture test, browser Playwright palette/Help/
  Overview/strategy/dashboard tests, runtime variable tests, deploy render/
  MinIO/DR/stateful/object-archive/soak tests. No test was deleted, weakened,
  or skipped.

## Implementation verification and evidence

- `cargo test -p quantrule-gateway --test proxy --test gateway --test evidence_proxy` -> passed.
- `cargo test -p quantrule-shell` -> passed.
- `cargo test -p quantrule-model-service --test events` -> passed (6 tests).
- `cargo test -p quantrule-evidence-service --test analysis_routes` -> passed (11 tests).
- `cargo test -p quantrule-model --test session_scope_events` -> passed.
- `cargo test -p quantrule-deploy --bin qr-deploy --test dr_tool --test object_archive --test stateful_tool --test render_golden` (and ignored golden regeneration for the new gateway env) -> passed.
- `cargo test -p quantrule-governance --test soak_tool` -> passed.
- `cargo test -p quantrule-runtime` -> passed.
- `bun run check` and targeted `bun test` -> passed; targeted Playwright tests (palette, help, overview, strategy-stage, dashboard-data) -> 46 passed across Chromium and Firefox.
- `bash tools/tooling-checks.sh` -> `tooling checks ok`.
- `cargo run --quiet -p quantrule-governance -- check --all` -> `governance check ok`.
- `bash tools/gate.sh` -> `gate passed: full` (fmt, workspace clippy with
  `-D warnings`, workspace tests, rustdoc with `-D warnings`, governance
  checkers, 400 browser unit tests, browser check/build, tooling checks).
- Live composed, multi-host, HA, and scratch DR lab tiers were not run; the DR
  tests are fake-Docker/shell fixtures, and that limitation remains recorded in
  the plan.

## Implementation learning

- Streaming `readings.csv` through the existing evidence `stage_blob` guard
  avoided adding a new object-store API and kept hash verification intact; the
  parser now projects only the three needed columns while reading one line at a
  time.
- The event proxy rewrites `/inspect/events` before forwarding, so the deadline
  must be chosen from the public request before the handler rewrites it; the
  test caught the initial mismatch.
- Browser/WASM and shell formatting now share one fixture but still have two
  small implementations; the fixture is the parity guard until a generated
  formatter is justified.
- WP-01 cannot be folded into the engineering fixes: it changes published model
  values, so it remains a Quant Researcher/Developer/Validator change awaiting a
  human model-edition decision.

## WP-01 model corrections after human approval

- After the human instruction `aprove proceed` approved the proposed
  `model:price-core@2027-01-07` / registry `2027-01-07.1` freeze exception, the
  agent performed sequential same-agent Quant Researcher, Quant Developer, and
  Quant Validator passes (not independent review) and recorded them in
  `docs/governance/2027-01-01/fresh-whole-project-audit-quant-validation.md`.
- Quant Researcher pass: treated both findings as contract corrections, not
  new hypotheses. `chaikin_oscillator` uses the shared accumulation/distribution
  line so `AD` seeds at `0` on the first bar only when usable money flow exists,
  and the reading is null at and after the first zero-range or missing-volume
  bar; EMAs never seed from or bridge that null. `confirmed_pivot_rejection`
  evaluates the latest confirmed major pivot high and low independently, with
  bearish high rejection precedence on a same-bar tie.
- Quant Developer pass: changed
  `crates/quantrule-model/src/readings/extended/flow.rs` (shared
  `accumulation_distribution`), `oscillators.rs`, and `domain_extra.rs`; added
  unit, row-contract, reading, event, causality, and determinism regressions;
  deliberately regenerated `extended_domain_readings_golden.csv` (only the
  `chaikin_oscillator` and `confirmed_pivot_rejection` columns changed) and
  `extended_events_golden.csv` (+20 records: 13 code 171, 7 code 172; no
  existing record removed or altered); updated the registry to `2027-01-07.1`
  with revised formulas, precedence, and implementation revisions; created
  `docs/model/2027-01-07/price-core.md` and
  `volume-profile-fibonacci.md`; updated the living contract/index/docs and
  model-service oracle (`sha256:13fc7211…`, 67,624 bytes); updated the golden
  lock (`sha256:752a54a8…`) and dated freeze exception.
- Quant Validator pass: reproduced the model, governance, model-service, app,
  and simulation tests; reviewed the fixture diff and golden-lock digest; and
  ran `qr-governance check --all` and `tools/gate.sh` before final reporting.
  The validation record lists the observed commands and remains explicitly not
  independent.
- Learning: a single shared helper (`accumulation_distribution`) prevents the
  Chaikin and AD-line implementations from diverging again; the intentional
  golden change is bounded to the two corrected columns and the expected new
  rejection events, while all prior event records remain unchanged.
