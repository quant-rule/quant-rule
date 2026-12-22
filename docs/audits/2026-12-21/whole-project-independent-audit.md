# Whole-Project Audit — Independent Pass

- Date: 2026-12-21 (UTC)
- Status: Published
- Baseline: `main` at `74b64d8a`
- Scope: whole repository, read-only
- Method: static source inspection only; prior audit and assessment documents were not used as evidence

## Summary

| Severity | Count |
|---|---:|
| Critical | 0 |
| Major | 4 |
| Minor | 6 |
| Info | 0 |

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-21-01 | Major | store | Accepted improvement baselines drop `model_version`, so v12 model-baseline checks cannot accept a newly accepted model baseline | `crates/quantrule-evidence-service/src/routes/research/decision.rs:80-96`; `crates/quantrule-evidence-service/src/research/ledger/postgres/decide.rs:154-171`; `crates/quantrule-evidence-service/src/routes/strategy_selection.rs:131-151`; `crates/quantrule-evidence-service/migrations/0038_baseline_model_version.sql:1-6` | Every API-accepted model baseline stores `NULL`; exact-model matching fails `model-baseline-mismatch` with `no model identity` | A / B / C | A | HTTP acceptance test and v12 strategy submission pass; Postgres integration checks stored column | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-21-02 | Major | store | Documented current model baseline `MODEL-2026-12-15-01` is absent from a fresh evidence ledger | `docs/improvement/baselines.md:3-23`; `docs/improvement/README.md:40-42`; `crates/quantrule-evidence-service/migrations/0016_research_ledger.sql:134-151`; `crates/quantrule-evidence-service/migrations/0035_reset_baseline_tombstone.sql:1-16`; `crates/quantrule-evidence-service/src/routes/research/mod.rs:237-256`; `rg -n 'MODEL-2026-12-15-01' crates --glob '!**/target/**'` returns only shell test fixtures | Fresh deployment returns `research.not_found` for `baseline show model`; v12 configs naming it fail `model-baseline-unknown` | A / B / C | A | Fresh migration test and `GET /research/baselines/model` return the accepted baseline with identity | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-21-03 | Major | analytics | `order_count` publishes `fill_count` and ignores rejections | `crates/quantrule-research/src/analysis/metrics_cost_statistics.rs:32-35,185-203`; `contracts/client-surface.json:20477-20485`; `apps/web/src/lib/generated/contract.ts:6713`; `docs/manual/21-metric-dictionary.md:180-183` | With any rejected order, the published order count is lower than orders submitted, contradicting the metric definition | A / B / C | A | Unit test with fills=3, rejections=2 reports `order_count=5`, `fill_rate=0.6`; contract/docs regenerated | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-21-04 | Major | security | `/auth/verify` shares one `verify:unknown` rate-limit bucket for all link-token sign-ins, enabling unauthenticated lockout | `crates/quantrule-gateway/src/auth/routes.rs:244-253`; `apps/web/src/lib/LoginPanel.svelte:30-39`; `apps/web/src/lib/auth.svelte.ts:74-90`; `crates/quantrule-gateway/src/auth/limiter.rs:12-50` | Ten invalid link-token requests per replica per minute make every legitimate link sign-in return `429 auth.rate_limited` | A / B / C | B | Gateway test proves invalid link attempts from one client do not block a valid link sign-in; limiter still bounds work | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-21-05 | Minor | analytics | Simulation check uses the wrong confirmation bar when `confirmation_bars > 1` | `crates/quantrule-simulation/src/check.rs:116-118,341-359,504-529` | `close_back` evaluates the first post-event bar instead of the last bar before entry, silently changing filtered rows and verdicts | A / B | A | Test with `confirmation_bars=2` checks both pass and fail cases through `close_back` | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-21-06 | Minor | model | ELPM `compute_with_activity` silently truncates when the activity slice is shorter than the bars slice | `crates/quantrule-model/src/elpm.rs:437-480` | Public method output length equals `activity.len()`; a short slice drops tail bars instead of failing closed as unavailable | A / B / C | A | Unit tests with shorter and longer activity slices return bars-aligned unavailable output | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-21-07 | Minor | backtest | Two-sided bracket entry cancels the opposite leg before the triggered leg is validated/filled | `crates/quantrule-backtest/src/execution/engine/bracket_entry.rs:139-163,204-338`; `crates/quantrule-backtest/src/execution/engine/mod.rs:42-44` | If the triggered leg is rejected (`RiskLimit`, `MissingAtr`, `InvalidBracket`), the opposite leg is already `OcoCancelled` without any fill; validity window greater than one loses a live leg | A / B / C | A | Bracket-entry test with a rejected first trigger and later opposite trigger; rejection records show correct leg state | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-21-08 | Minor | shell | `baseline list` and `baseline show` text output omit `model_version` | `crates/quantrule-shell/src/output/research.rs:258-309`; `crates/quantrule-api/src/improvement.rs:663-670`; `docs/architecture/command-surface.md:123-124`; `docs/manual/09-command-reference.md:63-64` | The CLI cannot display which model identity a baseline owns; multi-model diagnosis requires `--json` and the command contract/doc omit the field | A / B | A | Shell tests assert `model_version` in list/detail output; generated command contract and manual updated | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-21-09 | Minor | docs | `loss_count` dictionary formula contradicts the implementation for break-even trades | `docs/manual/21-metric-dictionary.md:96-101`; `crates/quantrule-research/src/analysis/metrics_trade_return.rs:10-21,86-95` | Dictionary says `count(net_pnl <= 0)`, code counts only `net_pnl < 0`; break-even trades are in neither wins nor losses while total includes them | A / B | A | Governance help-surface check passes; test with zero-PnL trade asserts documented classification | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |
| AUD-2026-12-21-10 | Minor | analytics | Simulation `best_cell` tie-break contradicts its documented table-order rule | `crates/quantrule-simulation/src/meta.rs:426-440` | Equal-mean cells are ordered by larger `n` rather than table order; documented deterministic tie differs when sample sizes differ | A / B | A | Tie test with equal mean and different `n` asserts the documented winner; port-parity behavior confirmed | Verified | [plan](../../execution-plans/2026-12-22/whole-project-independent-audit-remediation.md) |

## Detail blocks

### AUD-2026-12-21-01 — Accepted improvement baselines drop `model_version`

- Expected invariant: a model-tier acceptance records the exact model identity the baseline belongs to; a `quantrule.strategy/v12` selection can reference that baseline by that identity. `crates/quantrule-evidence-service/migrations/0038_baseline_model_version.sql:1-3` states that a multi-model strategy baseline must name its selected model identity, and `crates/quantrule-api/src/improvement.rs:668-670` documents `BaselineRecord.model_version` as the exact model identity.
- Observed: `crates/quantrule-evidence-service/src/routes/research/decision.rs:80-96` constructs every accepted `BaselineRecord` with `model_version: None`. The Postgres decision transaction in `crates/quantrule-evidence-service/src/research/ledger/postgres/decide.rs:154-171` inserts into `research.baselines` without `model_version` in the column list, so a non-null value would also be discarded on that path. `crates/quantrule-evidence-service/src/routes/strategy_selection.rs:131-151` requires `record.model_version == Some(model)` for every selected model.
- Root cause: baseline creation never resolves the owning model identity from the linked pipeline run/config, and the SQL insert was not updated when migration `0038` added the column.
- Impact: every baseline accepted through the research API is unusable by the v12 exact-owner gate; the supported multi-model acceptance-and-use workflow fails closed on the later strategy stage/run with `model-baseline-mismatch` (`no model identity`). Existing tests seed baselines directly through `add_baseline`, hiding the decision-route defect.
- Affected contracts/docs: `quantrule.api` `BaselineRecord.model_version`; research decision route; Postgres research ledger; v12 strategy selection gate; improvement baseline registry.
- Dependencies: linked run provenance/config selection; findings AUD-2026-12-21-02 and AUD-2026-12-21-08.
- Effort: Small to Medium.

#### Options
A. On an accepted model-tier decision, derive the owning model identity from the linked run/config (one baseline per selected model if a run selects multiple models), store it in both memory and Postgres baseline inserts, and reject acceptance if it cannot be determined.
B. Accept an explicit `model_version` (or map of model to baseline identity) in the decision request, validate it against the linked run's model selection/provenance, and persist it through both stores.
C. Keep `None` for legacy baselines but enforce a non-null model identity for all model-tier accepts; add a separate admin/import path for historical rows.

#### Recommendation
A: the linked run already carries the authoritative model identity, so deriving it on acceptance preserves the one-use-case contract and prevents a client from asserting an unverified identity. Option B is acceptable if per-model baselines for multi-model runs need an explicit human mapping.

#### Verification
Add an evidence-service integration test that runs the HTTP `research create` -> `research submit` -> `research decide accepted` path for a model-tier improvement, asserts the returned baseline has `model_version == <linked model identity>`, and exercises Postgres storage of the column. Add a stage/run test that a v12 strategy naming that baseline passes `require_accepted_model_baselines`.

#### Links
—

### AUD-2026-12-21-02 — Documented current model baseline absent from a fresh ledger

- Expected invariant: the committed baseline registry claims `MODEL-2026-12-15-01` is the current accepted model baseline, and the evidence service's baseline reads and strategy baseline gate can resolve it in a fresh deployment.
- Observed: `docs/improvement/baselines.md:3-23` declares `MODEL-2026-12-15-01` current and accepted on 2026-12-15; `docs/improvement/README.md:40-42` repeats it. The only baseline seed is `crates/quantrule-evidence-service/migrations/0016_research_ledger.sql:134-151`, which inserts three pre-reset rows dated 2026-11-04. Migration `0035` (`crates/quantrule-evidence-service/migrations/0035_reset_baseline_tombstone.sql:1-16`) only inserts the reset tombstone. `current_baseline` in `crates/quantrule-evidence-service/src/routes/research/mod.rs:237-256` filters out rows with `accepted_on < "2026-12-12"`. `rg -n 'MODEL-2026-12-15-01' crates --glob '!**/target/**'` finds only shell test fixtures, and `rg -n 'INSERT INTO research\.baselines' crates/quantrule-evidence-service` finds only migration 0016 plus the decision/add paths, neither of which creates the documented row. `crates/quantrule-evidence-service/src/routes/research/registry.rs:26-42` returns `research.not_found` when no current row exists.
- Root cause: the 2026-12-12 reset migration retained pre-reset history and added the date filter, but no migration or startup reconciliation seeded the post-reset accepted baseline recorded in the human-owned registry.
- Impact: a fresh default profile has no current model baseline; `baseline show model` returns 404, `research compare` cannot default to it, and a `quantrule.strategy/v12` config naming `MODEL-2026-12-15-01` fails `model-baseline-unknown` in `strategy_selection.rs:141-145`.
- Affected contracts/docs: `docs/improvement/baselines.md`; `docs/improvement/README.md`; evidence migrations; baseline registry route; v12 baseline gate.
- Dependencies: the baseline acceptance record and its exact model identity; finding AUD-2026-12-21-01 for newly accepted rows.
- Effort: Small.

#### Options
A. Add an idempotent migration (or startup reconciliation) that seeds `MODEL-2026-12-15-01` with its accepted date, scope, and exact model identity from the acceptance record, using `ON CONFLICT DO NOTHING`.
B. Provide an explicit operator import path from `docs/improvement/baselines.md` into the evidence ledger, keeping migration history limited to test fixtures.
C. Update the committed registry/docs to stop claiming the row is present in the ledger and require re-acceptance through the API; explicitly document the fresh-deployment state.

#### Recommendation
A: the committed registry and README name the baseline as current production evidence; a fresh deployment should resolve it without manual database work. B is reasonable if future baselines must always be re-created through the API.

#### Verification
Run evidence migrations on a clean database and assert `GET /research/baselines/model` returns `MODEL-2026-12-15-01` with the acceptance date and exact `model_version`; submit a v12 strategy naming that baseline and assert the baseline gate succeeds. Add a migration test that re-running the migration is idempotent.

#### Links
—

### AUD-2026-12-21-03 — `order_count` reports fills instead of orders

- Expected invariant: the metric definition in `contracts/client-surface.json:20477` says `order_count` is "Orders submitted to execution." The same module computes submitted orders as `fill_count + rejection_count` at `crates/quantrule-research/src/analysis/metrics_cost_statistics.rs:32-35` and uses that value as the observation count for `fill_rate`.
- Observed: the `order_count` row at `metrics_cost_statistics.rs:194-203` emits `costs.fill_count.map(|count| count as f64)` and uses `costs.fill_count` as its observation count. The local `order_count` is used only for `fill_rate`'s observations at lines 185-193. The contract formula (`contracts/client-surface.json:20485`), generated client (`apps/web/src/lib/generated/contract.ts:6713`), and metric dictionary (`docs/manual/21-metric-dictionary.md:181`) all say `fill_count`, contradicting the definition.
- Root cause: the builder call used `costs.fill_count` instead of the computed `order_count`; the contract/dictionary formula was generated or written to match the wrong emission.
- Impact: whenever execution rejects an order, published analysis understates orders submitted and `order_count != fill_count + rejection_count`; the metric definition and formula disagree for every run with rejections.
- Affected contracts/docs: `contracts/client-surface.json` metric definition/formula; generated client contract; `docs/manual/21-metric-dictionary.md`; `quantrule-research` analysis.
- Dependencies: none.
- Effort: Small.

#### Options
A. Emit the computed `order_count` (`fill_count + rejection_count`), mark it `derived`, mark it unavailable with `no_execution_summary` when either count is absent, and update the contract, generated TS, and dictionary formula to `fill_count + rejection_count`.
B. Treat the metric as a fill count by renaming/redescribing it and adding a separate submitted-order metric, if the product contract actually intends `order_count` to mean fills.
C. Keep the current emission and only fix the definition to "filled orders"; this hides the local `order_count` computation and duplicates `fill_count`.

#### Recommendation
A: the definition and the existing local calculation both establish that orders submitted means fills plus rejections.

#### Verification
Add a unit test with `fill_count = Some(3)` and `rejection_count = Some(2)` asserting `order_count = 5.0`, `fill_rate = 0.6`, and the proper observation count; update the contract fixture/generation and run the governance contract/help-surface checks.

#### Links
—

### AUD-2026-12-21-04 — Shared `/auth/verify` bucket lets unauthenticated callers lock out link sign-ins

- Expected invariant: the public verification endpoint is rate-limited without allowing one unauthenticated caller to make a primary sign-in flow unavailable to everyone on a replica; per-code attempts remain capped in the account store.
- Observed: `crates/quantrule-gateway/src/auth/routes.rs:247` builds the per-address key as `format!("verify:{}", email.as_deref().unwrap_or("unknown"))`, and lines 249-251 apply a limit of 10 per key and a global limit. Link-token sign-in from the browser sends only `token` in `apps/web/src/lib/LoginPanel.svelte:30-39`; `apps/web/src/lib/auth.svelte.ts:82-89` sends `email: null`. The `VerifyLoginRequest.email` field is optional (`crates/quantrule-api/src/auth.rs:98-109`), and the code hash check only requires email when a code is supplied (`routes.rs:238-243`). `AttemptLimiter::allow` (`crates/quantrule-gateway/src/auth/limiter.rs:35-50`) records every allowed attempt, including invalid tokens, and refuses once the key has 10 entries in the 60-second window.
- Root cause: the limiter key assumes every verification request carries an email, but link-token verification has no email; the `"unknown"` fallback merges all link-token attempts into one bucket per replica.
- Impact: an unauthenticated attacker can send 10 invalid `/api/v1/auth/verify` requests per minute with a token but no email, filling `verify:unknown`; every legitimate link-token sign-in on that replica then receives `429 auth.rate_limited` for the rest of the window. Repeating the burst sustains the lockout. This is an availability/security defect in a primary sign-in path.
- Affected contracts/docs: gateway auth routes; limiter; browser link sign-in; `VerifyLoginRequest`; accounts security expectations.
- Dependencies: none; per-code attempts in `AuthStore` remain a separate backstop.
- Effort: Small to Medium.

#### Options
A. Split code and link verification limits: key code attempts per normalized email, and key link-token attempts by a non-shared client/source identity if available plus a per-token-hash attempt budget in the store; do not fold missing-email requests into one `"unknown"` bucket.
B. Keep a bounded global link-token limiter with a materially higher cap and add a store-level failure cap keyed by link hash/token row so an attacker cannot consume a shared per-address bucket; keep the 10/min per-email limit only for code verification.
C. Require the email on link-token verification and key by email, validating it against the matched login row; document that link-token sign-in requires the address as well as the token.

#### Recommendation
B or A: the limiter must bound work without making one caller's invalid attempts a shared deny key. Option C changes the link flow contract and still lets an attacker who knows a victim address target it, so it is weaker unless paired with per-row limits.

#### Verification
Add a gateway test that sends 10 invalid link-token verifies with no email from one client, then verifies a valid link token still signs in (or that only the attacker's source key is limited), while a burst of wrong codes for one address still hits the per-address/per-row cap. Add a test that a fifth wrong code consumes the login row.

#### Links
—

### AUD-2026-12-21-05 — Simulation check reads the wrong confirmation bar for delays above one

- Expected invariant: `confirmation_bars` is the number of bars between the event and the entry (`crates/quantrule-simulation/src/check.rs:116-118`); `Row.confirmation_bar` is the confirmation bar the rule reads (`check.rs:159`), and `close_back` evaluates that bar's close (`check.rs:504-529`).
- Observed: `event_rows` computes `entry_index = index + 1 + confirmation_bars` at `check.rs:341-346`, but sets `confirmation_bar` to `Some(bundle.bars[index + 1])` whenever `confirmation_bars > 0` (`check.rs:355-359`). With `confirmation_bars = 2`, the entry is at index+3 open while `close_back` reads the close of index+1 instead of the last closed bar before entry (index+2).
- Root cause: the confirmation bar is hard-coded to the first bar after the event rather than the last bar of the confirmation window before entry.
- Impact: `close_back` filters the wrong bar whenever the configured confirmation delay exceeds one, silently changing the filtered row set and the survives/no-pattern verdict. Default `confirmation_bars = 1` is unaffected, and PORT-001 fixtures use 0.
- Affected contracts/docs: simulation check `CheckConfig`/`Row` contract; `close_back` filter; simulation check tests.
- Dependencies: none.
- Effort: Small.

#### Options
A. Set `confirmation_bar` to `bundle.bars[entry_index - 1]` when `confirmation_bars > 0` (with the existing bounds check guaranteeing `entry_index <= len - 1`), and add tests for delays above one.
B. Define `confirmation_bar` as the first post-event bar and introduce a separate field for the pre-entry bar read by `close_back`; update the contract and port-parity fixtures.

#### Recommendation
A: it matches the field's documented meaning and the single-bar behavior exactly.

#### Verification
Add a `confirmation_bars = 2` fixture with an event, a first post-event bar whose close does not cross back, and a second bar that does; assert the `close_back` filter passes/fails on the second bar's close. Add a causality/prefix test and confirm PORT-001 remains unchanged for `confirmation_bars = 0`.

#### Links
—

### AUD-2026-12-21-06 — ELPM `compute_with_activity` does not fail closed on length mismatch

- Expected invariant: `ElpmSeriesConfig::compute_with_activity` documents that "[a] length mismatch fails closed as unavailable rather than indexing outside either slice" (`crates/quantrule-model/src/elpm.rs:441-442`). Published series are aligned to input bars; an unavailable output is `ElpmBarOutput::Unavailable(...)`.
- Observed: the method iterates over `activity` (`elpm.rs:449-480`), not over `bars`, so its result length is `activity.len()`. If `activity.len() < bars.len()`, the output is silently shorter and missing tail bars are not represented. If `activity.len() > bars.len()`, each extra activity item yields `Unavailable(InvalidPressure)` because `bars.get(index)` is `None`, but the output is longer than the input bars. There is no upfront length check.
- Root cause: output length is driven by the activity argument; the documented mismatch guard was not implemented.
- Impact: callers of the public API that pass a mismatched activity slice get a misaligned/truncated pressure series instead of a fail-closed series aligned to bars, violating the output-length invariant. Production scoped computation currently derives activity from the same bars (`crates/quantrule-model/src/timeframe/scoped.rs:393-395`), so current model runs are not affected, but the public contract is wrong.
- Affected contracts/docs: `quantrule-model` ELPM series API; output-length/causality expectations.
- Dependencies: none.
- Effort: Small.

#### Options
A. Check lengths at entry; on mismatch return `bars.len()` entries all `ElpmBarOutput::Unavailable(ElpmUnavailableReason::InvalidPressure)` (or a dedicated reason if the enum permits), preserving the bars-aligned length.
B. Iterate over `bars` by index and map `activity.get(index)` to an unavailable output when missing; extra activity entries are ignored.
C. Change the API to return `Result<Vec<ElpmBarOutput>, ElpmSeriesError>` and fail outright on mismatch.

#### Recommendation
A: the doc already promises a fail-closed unavailable result; returning one unavailable record per bar preserves the series contract without changing the return type.

#### Verification
Add unit tests with `activity.len() < bars.len()` and `activity.len() > bars.len()` asserting output length equals `bars.len()`, every missing/extra position is unavailable, and equal-length behavior is unchanged.

#### Links
—

### AUD-2026-12-21-07 — Bracket entry cancels the opposite OCO leg before the fill succeeds

- Expected invariant: the execution module says "The first fill is the entry and cancels the other leg" (`crates/quantrule-backtest/src/execution/engine/mod.rs:42-44`); a leg that is rejected before opening a position is not a fill and must not cancel the still-live opposite leg (its `valid_for_bars` window is independent).
- Observed: `apply_bracket_entry` calls `reject_bracket_leg(... RejectReason::OcoCancelled)` for the other leg at `crates/quantrule-backtest/src/execution/engine/bracket_entry.rs:139-150` before calling `fill_bracket_leg` at lines 151-159. `fill_bracket_leg` can reject the triggered leg without opening a position for `RiskLimit` at lines 205-218, missing/invalid bracket at lines 283-320, or risk-budget exhaustion at lines 323-338, returning `Ok(())`. The opposite leg has already been emitted as `OcoCancelled`, and the pending bracket was taken, so both sides are gone with no position.
- Root cause: OCO cancellation is emitted before the triggered leg's quantity, bracket, and risk checks are proven to produce a position.
- Impact: if a triggered boundary cannot fill (for example, missing ATR or a risk cap that rejects the quantity), the opposite boundary's still-valid order is cancelled and a later valid trigger within `valid_for_bars` is lost. Public `BracketIntent`/signal artifacts allow `valid_for_bars > 1` (`crates/quantrule-backtest/src/intent.rs:116-118`, `crates/quantrule-app/src/signal/artifact/parse.rs:77`), even though the current compression strategy config restricts it to 1. Even with a one-bar window, the rejection log falsely says `OcoCancelled` when no fill occurred.
- Affected contracts/docs: execution engine bracket/OCO contract; signal/decision bracket intent; order/rejection records.
- Dependencies: none.
- Effort: Small.

#### Options
A. Validate/cap the triggered leg and construct its fill and position first; only after success emit the filled order, the `OcoCancelled` opposite-leg record, and the position. On rejection, emit only the triggered-leg rejection and return the bracket to pending with its remaining validity.
B. Keep cancellation-before-fill but explicitly define rejection as consuming the bracket, change the rejection reason to reflect the trigger failure rather than `OcoCancelled`, and disallow `valid_for_bars > 1` everywhere.
C. On triggered-leg rejection, leave the opposite leg pending as a single remaining order for the rest of the validity window.

#### Recommendation
A: it matches the documented "first fill cancels the other leg" rule and preserves the opposite boundary when no position opened.

#### Verification
Add a bracket-entry test with `valid_for_bars > 1`, a first boundary trigger that is rejected (for example missing ATR or a quantity below the risk cap), and a later opposite-boundary trigger that fills; assert the second leg fills and the first leg carries the trigger rejection, not `OcoCancelled`. Add a test asserting a successful fill still cancels exactly the opposite leg.

#### Links
—

### AUD-2026-12-21-08 — Baseline CLI output omits `model_version`

- Expected invariant: the shell command contract exposes the fields of `BaselineRecord` needed to inspect accepted baselines; `BaselineRecord.model_version` is the exact model identity ownership field added by migration `0038` (`crates/quantrule-api/src/improvement.rs:663-670`).
- Observed: `baseline_list` and `baseline_detail` in `crates/quantrule-shell/src/output/research.rs:258-309` print baseline id, tier, run/improvement ids, accepted_by/on, scope, supersedes, and created_at, but never `model_version`. The command contract in `docs/architecture/command-surface.md:123-124`, the generated command table (`crates/quantrule-shell/src/command/generated.rs:1709-1738`), and `docs/manual/09-command-reference.md:63-64` also omit `model_version`.
- Root cause: the field added for multi-model baseline ownership was wired into the API and ledger but not into the shell presentation or its generated contract/docs.
- Impact: the CLI text view cannot show which model identity a baseline belongs to, making multi-model baseline diagnosis incomplete without `--json`; the documented command contract omits an important baseline field.
- Affected contracts/docs: shell output; generated command contract; command reference; architecture command surface.
- Dependencies: findings AUD-2026-12-21-01 and AUD-2026-12-21-02 determine whether the field is populated.
- Effort: Small.

#### Options
A. Add `model_version` (or `model=none` when absent) to `baseline list` and `baseline show` text output, update the generated command contract, command reference, architecture surface, and shell tests.
B. Keep the text output unchanged and document that `--json` is required to read `model_version`; ensure the browser baseline detail exposes it.

#### Recommendation
A: the shell is the agent interface and baseline ownership is a core identity field once multi-model selection exists.

#### Verification
Extend shell fixture tests to assert `model_version` appears in `baseline list` and `baseline show`; update contract generation and run the command-surface/client-docs checks.

#### Links
—

### AUD-2026-12-21-09 — `loss_count` dictionary formula contradicts code for break-even trades

- Expected invariant: the metric dictionary formula matches the emitted metric; a zero-PnL trade must have one documented classification.
- Observed: `docs/manual/21-metric-dictionary.md:99` defines `loss_count` as `count(net_pnl <= 0)`, while `crates/quantrule-research/src/analysis/metrics_trade_return.rs:15-19` filters losses with `net_pnl < 0.0`, and `loss_count` at lines 86-95 emits `losses.len()`. `loss_rate` uses the same `< 0.0` filter, and `win_rate` uses `> 0.0`; a zero-PnL trade is therefore included in `total_trades` but in neither `win_count` nor `loss_count`.
- Root cause: the dictionary formula was written with `<=` while the trade classifier treats zero as neither win nor loss.
- Impact: documentation drift and ambiguous metric semantics at the break-even boundary; consumers cannot know whether `win_rate + loss_rate` should equal one.
- Affected contracts/docs: metric dictionary; generated contract if it carries the formula; `quantrule-research` trade metrics.
- Dependencies: none.
- Effort: Small.

#### Options
A. Change the dictionary formula to `count(net_pnl < 0)` and add an explicit note that zero-PnL trades are neither wins nor losses.
B. Change the code to classify `net_pnl <= 0` as losses, updating `loss_rate`, `average_loss`, and `gross_loss` consistently; this changes metric values for runs with break-even trades.

#### Recommendation
A: it matches the existing win/loss/expectancy definitions and preserves current metric arithmetic.

#### Verification
Update the dictionary and generated contract; add a test with a zero-PnL trade asserting its classification and formula agreement; run the help-surface/metric-dictionary governance check.

#### Links
—

### AUD-2026-12-21-10 — `best_cell` tie-break differs from its documented table-order rule

- Expected invariant: `best_cell` chooses the highest-mean eligible cell; for ties, its doc says "Ties keep the table order, which is side, stack, and bucket order, so the choice is deterministic" (`crates/quantrule-simulation/src/meta.rs:426-429`).
- Observed: `best_cell` at `meta.rs:431-440` sorts by `mean_return` descending and then by `n` descending (`.then_with(|| right.n.cmp(&left.n))`). Two cells with equal mean return but different mark counts therefore select the larger cell, not the earlier table-order cell. The table order comes from the `BTreeMap` grouping in `cell_table` (side, EMA stack, ATR bucket).
- Root cause: an undocumented sample-size tie-break was added to the sort comparator while the doc still states table-order ties.
- Impact: ties with different sample sizes select a different candidate than the documented deterministic rule; the behavior is still deterministic, but the contract and potential port-parity expectations are ambiguous. Current fixture tests do not cover equal-mean ties with different `n`.
- Affected contracts/docs: simulation meta candidate-selection contract; port-parity expectations; tests.
- Dependencies: none.
- Effort: Small.

#### Options
A. Remove `.then_with(|| right.n.cmp(&left.n))` so Rust's stable sort preserves the documented table order on equal means; add a tie test.
B. Keep the larger-`n` tie-break and update the doc, tests, and port-parity contract to state that preference explicitly.

#### Recommendation
A if the Python reference/document is authoritative; B is acceptable only with an explicit contract/port-parity update.

#### Verification
Add cells with equal `mean_return` and different `n` in `crates/quantrule-simulation/src/meta/tests.rs` and assert the chosen cell matches the documented rule; check PORT-001 parity tests remain green.

#### Links
—

## Closure verification

- Date: 2026-12-22 (UTC).
- Merge: PR #1813 merged into `main` as merge commit `e644c683`; pre-merge commits were `4e3b1534` and `4f1c30d0`.
- Merged-tree evidence: local `tools/gate.sh` returned `gate passed: full`, `qr-governance check --all` returned `governance check ok`, and all PR checks passed (`plan_and_check`, `rust`, `web`, `web-e2e`, `web-cross-browser`, `Gate`); local Chromium E2E passed 187 tests with 1 skipped. Postgres-only tests remain ignored without `QR_TEST_DATABASE_URL`.
- Cleanup: generated ignored build directories were cleared; `qr-governance worktree check` returned `status: clean`; the audit worktree and local/remote `docs/whole-project-audit` branches were removed. No issue or board item existed to close.
- Verifier pass: a disclosed sequential same-agent Improvement Verifier pass (not an independent agent or external audit) checked each merged regression guard, diff, documentation update, and Quant/Security/Validator record in the remediation plan verification table. Every finding is `Verified`; residual limitation: Postgres-only conformance was not executed locally without a disposable database.
- This section is a closure update to the published audit record; the original finding evidence above is unchanged.

## Limitations and unexamined areas

- The initial audit pass was static, read-only source inspection at commit `74b64d8a`. No build, test suite, gate, Compose stack, database migration, browser E2E, or live service call was executed during the audit itself; closure verification evidence is recorded above and in the remediation plan.
- Prior records under `docs/audits/**` and `docs/assessments/**` were not read or used as evidence per the request; all findings and evidence above were derived from the current source tree and the cited repository contracts.
- Coverage was targeted rather than exhaustive: every command, UI screen, migration, deployment profile, and adapter was not traced. Candidate issues that were checked and rejected included the standalone stage execution bracket error (the strategy stage already refuses the compression-bracket engine before producing and consuming such decisions) and route-level mark deletion after a decision (the simulation store enforces `Locked` transactionally).
