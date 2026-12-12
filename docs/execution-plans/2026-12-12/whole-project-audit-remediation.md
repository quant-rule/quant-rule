# Whole-Project Audit Remediation

- Date: 2026-12-12 (UTC)
- Status: In Review
- Claim type: Behaviour Claim
- Audit: [`docs/audits/2026-12-12/whole-project-audit.md`](../../audits/2026-12-12/whole-project-audit.md)
- Issue: #1646
- Pull request: #1647 (merged as `d2120e4a`)
- Baseline: `main` at `0b47a2b1ed6c5c60255444153c8429b02a938b90`
- AI log: [`docs/ai-transparency-log/2026-12-12/whole-project-audit-remediation.md`](../../ai-transparency-log/2026-12-12/whole-project-audit-remediation.md)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) Stage 2 (Remediation Plan)

## 1. Intent

Close the ten findings of the 2026-12-12 whole-project audit without weakening
a test or changing model behavior by accident. The affected users are the
operator reading a model report, the agent or browser client reading the event
surface, the quant reviewer relying on the verification matrix, and the
release engineer relying on the local gate.

The outcome is a truthful model report, honest verification evidence for the
price-core events, a green browser suite, and a local full gate that cannot pass
while the browser suite is red.

## 2. Current state

All ten findings were re-read against the baseline. None is stale or a
duplicate. The evidence is in the audit; the current state is unchanged since
the audit baseline.

| Finding | Current state | Verified against |
|---|---|---|
| AUD-2026-12-12-01 | `labels.test.ts` expects 150 events / 49 indicators; the generated table has 158 / 52; `bun test` fails | `apps/web/src/lib/labels.test.ts:44-45`; `labels.generated.ts:155,316`; `bun test` |
| AUD-2026-12-12-02 | The model summary/JSON event total filters `source_code < 19`; 25 of 158 events count as total | `report/flat.rs:414-420`; `render_report/mod.rs:130-141`; `render_report/json.rs:167-170` |
| AUD-2026-12-12-03 | Risk events 156–158 have no golden fixture record; causality/determinism cite one-bar row tests | `verification.json`; `extended_events_golden.csv`; `event_validation.rs:459-467` |
| AUD-2026-12-12-04 | `momentum_zero_cross` suppresses a zero-side sign change; the registry does not | `extended/families.rs:37-55`; registry formula; price-core §3.2 |
| AUD-2026-12-12-05 | `information_ratio` uses `unwrap_or(0.0)` for a missing annualization factor | `metrics_risk.rs:437`; `analysis/mod.rs:405-412` |
| AUD-2026-12-12-06 | Missing execution summary/fills/rejections become zero costs/counts | `routes/runs/analysis.rs:465`; research `Costs` |
| AUD-2026-12-12-07 | The metric dictionary says “trade-order reshuffles”; the code bootstraps with replacement | `manual/21-metric-dictionary.md:163-166`; `metrics_helpers.rs:261-288` |
| AUD-2026-12-12-08 | The strategy-input module doc claims context values; the struct has none | `strategy/event_input.rs:1-8,40-66` |
| AUD-2026-12-12-09 | `tools/gate.sh` full mode does not run the web suite | `tools/gate.sh:55-61`; `.github/workflows/ci.yml:276-311` |
| AUD-2026-12-12-10 | The report subtype table stops at 24; subtype 25 exists in the registry | `report/flat.rs:190-196`; registry source 60 |

## 3. Scope

Included:

- Fix the stale browser label test and make the full gate run the web checks.
- Add an additive extended-event count/by-source block to the model report, so
  `summary.txt` and `report.json` no longer call a core-only count “total”.
- Add the missing price-core verification evidence for 156–158 and correct the
  causality/determinism citations.
- Correct the `momentum_zero_cross` contract to match the chosen behavior and
  add the boundary test; the recommended decision is the docs/contract
  correction, not a model behavior change.
- Make the information ratio and the missing-cost fields unavailable instead of
  zero.
- Correct the Monte Carlo and strategy-input documentation.
- Keep the report subtype table safe for the chosen report domain.

Excluded:

- No new dependency, service, database schema, migration, or deployment change.
- No model or strategy behavior change under the recommended decisions. If
  AUD-04 option A is chosen instead, this plan stops and is reissued under the
  Model Change workflow with the Quant Researcher, Quant Developer, and Quant
  Validator.
- No rewrite of a released document or an earlier audit. Corrections are dated
  notes or new fields.
- No commit, push, pull request, merge, release, or deployment is authorized by
  this plan alone; those remain separate human-gated operations.

## 4. Assumptions and uncertainty

- The report envelope can accept additive fields without a version bump. The
  report JSON has a view-contract constant; a reviewer must confirm whether
  additive fields require a view-contract date change.
- The API `Costs` type can gain optional fields. If the `quantrule.api/v1`
  response is frozen for this cycle, use AUD-06 option B (require the artifacts)
  instead.
- The risk event fixture can be made to trigger 156–158 with a synthetic or a
  selected dataset without changing the model. If not, a dedicated row golden
  test is the fallback.
- Bun is available on the gate host. Adding the web suite to full mode makes
  Bun a full-gate prerequisite; the README and the change-scope document must
  say so.
- The quant owner confirms AUD-04 option B (both signs non-zero) as the
  contract correction. If the owner prefers option A, the plan stops.

## 5. Decisions

| ID | Finding | Decision | Consequence | Approval |
|---|---|---|---|---|
| D1 | AUD-01 | A: derive the expected counts from a generated constant or assert the new known labels | The test no longer duplicates a registry count; the `labels` checker owns completeness | Plan approval |
| D2 | AUD-02 | B: keep the core bins and add an extended count/by-source block | Additive report fields; existing core counts stay stable | Plan approval |
| D3 | AUD-03 | A: add row golden/causality/determinism coverage for 151–158 | New fixtures/tests; no model behavior change | Plan approval + Quant Validator review of the evidence |
| D4 | AUD-04 | B: contract/registry says both sides non-zero; add the no-emit boundary test | No model behavior change; the contract matches the code | Plan approval + quant owner confirmation |
| D5 | AUD-05 | A: keep the annualization factor optional; publish unavailable | No zero substitution | Plan approval |
| D6 | AUD-06 | A: make slippage/turnover/fill/rejection optional with unavailable reasons | API type change; clients must tolerate null | Plan approval + API review |
| D7 | AUD-07 | A: correct the metric dictionary | No metric value change | Plan approval |
| D8 | AUD-08 | A: correct the strategy-input doc | No boundary change | Plan approval |
| D9 | AUD-09 | A: run the web checks from full mode | Bun becomes a full-gate prerequisite; CI and local behavior align | Plan approval |
| D10 | AUD-10 | B: assert the v4 filter while the extended block carries the extended events | No fixed-array widening; no silent `other` for a registered subtype | Plan approval |

Decisions D2, D4, and D6 change a contract type or a model contract text, not a
runtime signal. They still require the human approval recorded here before
implementation.

## 6. Acceptance criteria

- `cd apps/web && bun test` is green, and a deliberate registry count change
  still fails the `labels` checker.
- `tools/gate.sh` full mode fails when `bun test` fails and passes when the web
  suite passes.
- `summary.txt` and `report.json` name the core domain and publish an extended
  event count/source block; `events.csv` and the report agree on the total
  domain.
- The verification manifest and matrix cite tests that trigger 156–158 and name
  the tests that actually exercise causality and determinism.
- The registry, price-core contract, code, and boundary test agree on the
  `momentum_zero_cross` zero-side rule.
- `information_ratio` is unavailable, not zero, when it cannot be annualized.
- Missing execution cost artifacts produce unavailable fields, not zero.
- The Monte Carlo method description and the strategy-input doc match the code.
- The report subtype table has no silent `other` for a registered in-domain
  subtype.
- The workspace gate and the web suite are green on the merged tree.

## 7. Work breakdown

| Phase | Work | Finding | Paths | Role | Dependency |
|---|---|---|---|---|---|
| W1 | Fix the stale label test | AUD-01 | `apps/web/src/lib/labels.test.ts`, `labels.generated.ts` | Implementation / Test | — |
| W2 | Add the web suite to full mode | AUD-09 | `tools/gate.sh`, `docs/workflows/change-scope.md`, `README.md` | Implementation / Release | W1 |
| W3 | Add the extended event block | AUD-02, AUD-10 | `crates/quantrule-model/src/report/flat.rs`, `crates/quantrule-app/src/artifact/render_report/{mod,json}.rs`, tests | Implementation / Test | D2 |
| W4 | Add the price-core verification evidence | AUD-03 | `crates/quantrule-model/tests/{event_validation,per_row_*}.rs`, `tests/fixtures/`, `docs/registry/verification.json`, `docs/model/2026-11-06/event-verification.md` | Implementation / Test / Quant Validator | D3 |
| W5 | Correct the momentum zero-cross contract | AUD-04 | `docs/registry/indicators.json`, `docs/model/2026-12-12/price-core.md`, `crates/quantrule-model/src/events/extended/families.rs` tests, verification matrix | Implementation / Test / Quant Validator | D4 |
| W6 | Fix the information ratio and cost defaults | AUD-05, AUD-06 | `crates/quantrule-research/src/analysis/`, `crates/quantrule-evidence-service/src/routes/runs/analysis.rs`, API types, tests | Implementation / Test / Security (API review) | D5, D6 |
| W7 | Correct the two documentation defects | AUD-07, AUD-08 | `docs/manual/21-metric-dictionary.md`, `crates/quantrule-backtest/src/strategy/event_input.rs` | Implementation / Reviewer | — |
| W8 | Close the plan | all | gate results, PRs, changelog, AI log, worktrees, branches | Orchestrator / Reviewer / Human | W1–W7 |

Each phase is its own sub-issue and pull request. A phase that changes only
documentation may be combined with its nearest code phase only when the diff
remains one logical change; otherwise it stays separate.

## 8. Verification

Commands and expected evidence:

- `cd apps/web && bun test` — green; the label test no longer hardcodes 158/52.
- `cd apps/web && bun run check && bun run build` — green.
- `tools/gate.sh` — green, including the web suite; a deliberate `bun test`
  failure fails the gate.
- `cargo test -p quantrule-model --lib` and the relevant integration tests —
  green; the new boundary and report tests pass.
- `cargo test -p quantrule-model --test event_validation` — green; 156–158 appear
  in the fixture or in a dedicated golden test.
- `qr-governance check --all` — green, including the verification,
  execution-plan, and doc-length checkers.
- `cargo test -p quantrule-research` and `cargo test -p quantrule-evidence-service`
  — green; the unavailable cases are asserted.
- `cargo doc` — no warning.

Limitations: the composed, multi-host, and HA tiers remain opt-in; this plan
does not exercise them. The Firefox e2e project remains a release-tier check.
No benchmark is expected because no performance-sensitive path changes.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | W1 label test | `bun test` no longer fails on a stale count | `cd apps/web && bun test` | 330 pass, 0 fail |  | Pending |  |  |  |
| V02 | W1 label completeness | A registry count change still fails the `labels` checker | mutate one registry count; `qr-governance check --checker labels` | checker fails |  | Pending |  |  |  |
| V03 | W2 full gate | A red web suite fails `tools/gate.sh` full mode | deliberately break `bun test`; `tools/gate.sh` | gate fails with the web error |  | Pending |  |  |  |
| V04 | W2 full gate | A green web suite leaves full mode green | `tools/gate.sh` | gate passes |  | Pending |  |  |  |
| V05 | W3 report block | `summary.txt` and `report.json` publish the extended count/source block | model report fixture; `cargo test -p quantrule-app render_report` | extended block present; core counts unchanged |  | Pending |  |  |  |
| V06 | W3 report truth | The report total and `events.csv` agree on the event domain | fixture with a momentum event; compare report and CSV | both name the same domain and counts |  | Pending |  |  |  |
| V07 | W3 subtype safety | A registered subtype 25 is not silently `other` | report test with source 60 event | the event is either filtered by the documented core domain or placed in a named block |  | Pending |  |  |  |
| V08 | W4 risk golden | Events 156–158 have a checked-in numeric lock | `cargo test -p quantrule-model --test event_validation` | fixture or row golden contains all three |  | Pending |  |  |  |
| V09 | W4 causality/determinism | The cited tests prefix and repeat the series | targeted model tests; inspect the manifest | manifest cites tests that append/repeat |  | Pending |  |  |  |
| V10 | W4 matrix | The event-verification matrix matches the manifest | regenerate the matrix; `qr-governance check --checker verification` | matrix says row/family exactly as the evidence |  | Pending |  |  |  |
| V11 | W5 momentum boundary | The code, registry, and boundary test agree on the zero-side rule | `cargo test -p quantrule-model --lib momentum_zero_cross` | test passes; formula matches |  | Pending |  |  |  |
| V12 | W5 contract | The price-core contract states the zero-side rule | doc review | no contradiction |  | Pending |  |  |  |
| V13 | W6 information ratio | A non-annualizable series is unavailable, not zero | `cargo test -p quantrule-research` | unavailable with reason |  | Pending |  |  |  |
| V14 | W6 cost defaults | Missing execution artifacts yield unavailable cost fields | `cargo test -p quantrule-evidence-service` | unavailable, not zero |  | Pending |  |  |  |
| V15 | W7 docs | Monte Carlo and strategy-input docs match the code | doc review; `qr-governance check --all` | no contradiction |  | Pending |  |  |  |
| V16 | W8 gate | The full workspace gate is green | `tools/gate.sh` | pass |  | Pending |  |  |  |
| V17 | W8 web | The web suite is green | `bun run check && bun test && bun run build` | pass |  | Pending |  |  |  |
| V18 | W8 records | Changelog and AI log are updated; the audit statuses are current | `git diff --check`; record review | entries present |  | Pending |  |  |  |
| V19 | W8 cleanup | Worktrees and branches are removed after merge | `git worktree list`; `git branch -a` | no task worktree or branch remains |  | Pending |  |  |  |

### Execution evidence (2026-12-12)

- `cargo test -p quantrule-model --lib price_core` — 2 passed.
- `cargo test -p quantrule-model --test event_validation` — 9 passed, 1 ignored.
- `cargo test -p quantrule-model-service --test model` — 8 passed; the
  model-object baseline digest and byte count were updated deliberately for the
  additive report fields.
- `cargo test -p quantrule-app --lib the_event_block_carries_the_extended_counts`
  — 1 passed.
- `cargo test -p quantrule-research` — 64 passed.
- `cargo test -p quantrule-evidence-service` — passed.
- `cargo clippy --workspace --all-targets -- -D warnings` — passed.
- `qr-governance check --all` — passed.
- Full gate (`tools/gate.sh`, including the Bun check, unit suite, and build) —
  passed; the web unit suite reports 330 pass and 0 fail.
- `cd apps/web && bun run e2e` — 181 passed, 1 skipped (Chromium).
- CI run `48935990479` — all jobs passed (`plan_and_check`, `rust`, `web`,
  `web-e2e`, `web-cross-browser`, `Gate`).
- CI run `48936561868` — all jobs passed on the final head; PR #1647 merged as
  `d2120e4a`.

## 9. Risks and recovery

- **Report contract addition.** A consumer that rejects unknown JSON fields
  breaks. Recovery: add the block under a new view-contract date and update the
  consumer, or take AUD-02 option C (rename `total` to `core_total`).
- **API optional cost fields.** A client that assumes a number breaks. Recovery:
  take AUD-06 option B (require the artifacts) or add a client compatibility
  default with an explicit unavailable reason.
- **Quant contract correction.** If the quant owner chooses AUD-04 option A, the
  model behavior changes; stop this plan and open the Model Change workflow with
  the Quant Researcher, Quant Developer, and Quant Validator.
- **Bun on the gate host.** Full mode becomes Bun-dependent. Recovery: document
  the prerequisite and fail with a clear message; do not silently skip the web
  suite.
- **Fixture data.** If no existing fixture triggers 156–158, a dedicated row
  golden is the fallback; do not weaken the event conditions to make a fixture
  fire.
- **Rollback.** Revert the phase PRs. No migration or stored data changes are
  expected.

## 10. Stop conditions

- The human chooses AUD-04 option A.
- A report or API consumer cannot accept the additive/optional contract change
  and the fallback option changes the approved scope.
- A verification row fails in a way that requires a new dependency, schema,
  architecture decision, or model behavior change.
- Bun is unavailable on the gate host and the human does not approve the
  prerequisite.
- A worktree or branch cannot be cleaned safely after merge.

## 11. Traceability

| Finding | Planned sub-issue | Branch | PR | Verification |
|---|---|---|---|---|
| AUD-01 | W1 label test | `fix/whole-project-audit-01-label-test` | pending | V01, V02 |
| AUD-02 | W3 report block | `fix/whole-project-audit-03-report-block` | pending | V05, V06 |
| AUD-03 | W4 verification evidence | `test/whole-project-audit-04-verification` | pending | V08, V09, V10 |
| AUD-04 | W5 momentum contract | `fix/whole-project-audit-05-momentum-contract` | pending | V11, V12 |
| AUD-05 | W6 analytics | `fix/whole-project-audit-06-analytics` | pending | V13 |
| AUD-06 | W6 cost defaults | `fix/whole-project-audit-06-analytics` | pending | V14 |
| AUD-07 | W7 docs | `docs/whole-project-audit-07-metric-dictionary` | pending | V15 |
| AUD-08 | W7 docs | `docs/whole-project-audit-08-strategy-doc` | pending | V15 |
| AUD-09 | W2 full gate | `chore/whole-project-audit-02-full-gate` | pending | V03, V04 |
| AUD-10 | W3 report block | `fix/whole-project-audit-03-report-block` | pending | V07 |

The approved programme is tracked by #1646. The phase names in the table are the
delivery map; the combined worktree is verified as one tree, and the delivery can
split it into phase commits or pull requests without redoing the verification.
The execution records fill the PR column.
