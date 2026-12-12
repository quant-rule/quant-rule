# Whole-Project Audit — 2026-12-12

- Date: 2026-12-12 (UTC)
- Status: Published
- Baseline: `main` at `0b47a2b1ed6c5c60255444153c8429b02a938b90` (2026-12-12 04:05:12 +0100)
- Scope: whole repository — engines, application service, contracts, services, gateway, shell, browser client, registry and verification evidence, documentation, and tooling
- Method: read-only inspection and command execution; no code, test, issue, or pull-request change
- Claim type: n/a (audit record; findings are Behaviour Claims about the current tree)

This audit was run fresh against the stated baseline. It does not reuse or
re-open any earlier audit document.

## Summary

| Severity | Count |
|---|---:|
| Critical | 0 |
| Major | 4 |
| Minor | 5 |
| Info | 1 |

The Rust workspace gate, documentation checks, browser type check, browser
build, Chromium end-to-end suite, and dependency audit pass. The browser unit
suite fails on a stale count test, and the model report and verification
evidence have contract-drift findings that the current gate does not detect.

### Planner note (2026-12-12)

Every finding was re-read against the baseline; none is stale or a duplicate.
The remediation plan is
[`docs/execution-plans/2026-12-12/whole-project-audit-remediation.md`](../../execution-plans/2026-12-12/whole-project-audit-remediation.md)
and was approved on 2026-12-12. Findings moved to `In progress` during
execution and to `Fixed` when PR #1647 merged as `d2120e4a`. The independent
Improvement Verifier pass that moves a finding to `Verified` remains separate.

## Verification run

| Command | Observed result |
|---|---|
| `git status --short --branch` | clean on `main` at the baseline commit |
| `tools/gate.sh` | `gate passed: full with CARGO_TARGET_DIR=.../target/gate` (exit 0) |
| `cargo fmt --all -- --check` | pass (inside the gate) |
| `cargo clippy --workspace --all-targets -- -D warnings` | pass (inside the gate) |
| `cargo test --workspace --no-fail-fast` | pass (inside the gate) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | pass (inside the gate) |
| `qr-governance check --all` | `governance check ok` (inside the gate) |
| `cd apps/web && bun run check` | 0 errors, 0 warnings |
| `cd apps/web && bun test` | **329 pass, 1 fail** — `labels.test.ts` expects 150 events, receives 158 |
| `cd apps/web && bun run build` | pass; one >500 kB chunk warning |
| `cd apps/web && bun run e2e` | 181 passed, 1 skipped (Chromium project) |
| `cargo audit` | no vulnerability; 5 allowed yanked-crate warnings |

Not run: the composed, multi-host, and HA tiers; the Firefox end-to-end project;
and the Windows client. Those are opt-in or platform tiers, not part of the
baseline fast gate.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-12-01 | Major | web / test | The browser unit suite is red: the generated label test still expects 150 events and 49 indicators, but the generator now produces 158 and 52 | `apps/web/src/lib/labels.test.ts:43-45`; `apps/web/src/lib/labels.generated.ts:155,316`; `docs/registry/indicators.json` (`.events`=158, `.indicators`=52); `bun test` output: expected 150, received 158 | A required client suite fails on `main`; the CI `web` job and the release gate fail; the local full gate does not include the suite, so the failure is invisible in `tools/gate.sh` | A: derive the expected counts from a generated constant or assert known new labels; B: update the literals to 158/52; C: remove the count assertion and let the Rust `labels` checker own completeness | A | `bun test` passes after the test no longer hardcodes a stale count; a deliberate registry count change still makes the test or the `labels` checker fail | Fixed | #1646, #1647 |
| AUD-2026-12-12-02 | Major | model / report | `summary.txt` and `report.json` publish an event `total` that counts only the 25 events with `source_code < 19`; the 133 extended-source events, including the 8 new price-core events, are silently excluded although the field is labelled total | `crates/quantrule-model/src/report/flat.rs:414-420` (filter); `crates/quantrule-model/src/report/flat.rs:174-175` (`total` doc); `crates/quantrule-app/src/artifact/render_report/mod.rs:130-141` (summary); `crates/quantrule-app/src/artifact/render_report/json.rs:167-170` (JSON); `docs/config/2026-11-06/engine-artifacts.md:125-126`; `jq` count: 25 core / 133 extended; `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs:198` publishes all events in `events.csv` | A human reading the model summary can see `total: 0` (or a small core count) for a run whose `events.csv` contains momentum, volatility, risk, session, and other extended events; the report and the full event artifact disagree | A: include every event and widen the subtype bins; B: keep the core bins and add a separate extended count/by-source block; C: rename `total` to `core_total` and document the v4 domain | B | A report test over a fixture that emits at least one price-core event shows either the event in `total` or a populated extended block; `summary.txt` and `report.json` agree with `events.csv` on the event domain | Fixed | #1646, #1647 |
| AUD-2026-12-12-03 | Major | model / verification | The verification manifest marks causality, determinism, and golden as covered for the eight price-core events, but the cited row tests call the detector once at one bar and the golden fixture contains no record for 156–158 | `docs/registry/verification.json:14450-14470,14520-14540,14590-14610`; `crates/quantrule-model/src/events/extended/families.rs:342-378` (single-bar assertions); `crates/quantrule-model/tests/fixtures/extended_events_golden.csv` (records: 151=25, 152=21, 153=54, 154=3, 155=10, 156=0, 157=0, 158=0); `crates/quantrule-model/tests/event_validation.rs:459-467` | A regression in the risk events’ numeric values or in the causality of the new events would pass the gate; the event-verification matrix shows evidence that the cited tests do not exercise | A: add row golden/causality/determinism tests for 151–158 and update the manifest; B: cite the family causality/determinism tests and mark the rows as family scope or partial; C: extend the family fixture so all eight events appear and regenerate | A | The fixture or a dedicated row test triggers 156–158; the manifest names the test that actually prefixes/repeats the series; `qr-governance check --checker verification` and the matrix agree | Fixed | #1646, #1647 |
| AUD-2026-12-12-04 | Major | model / event | `signal.momentum_zero_cross` suppresses a sign change when either ROC value is exactly zero, while the registry and price-core contract define the event as `sign(roc[t]) != sign(roc[t-1])` with both values available | `crates/quantrule-model/src/events/extended/families.rs:37-55` (`now_sign != 0 && previous_sign != 0`); `docs/registry/indicators.json` formula for `signal.momentum_zero_cross`; `docs/model/2026-12-12/price-core.md:51`; `crates/quantrule-model/src/events/extended/families.rs:277-287` (row test has no zero case) | A contract-defined signal event is missing at an exact-zero ROC boundary, so a strategy that reads the event misses a transition the registry says exists | A: make the code emit on any sign change, with direction 0 for a zero side, and add the boundary case; B: make the contract and registry explicitly say both sides must be non-zero and add a no-emit boundary test | B | A boundary test with `roc = [Some(0.0), Some(1.0)]` matches the chosen contract; the registry formula and the code agree; the matrix row is updated | Fixed | #1646, #1647 |
| AUD-2026-12-12-05 | Minor | analytics | `information_ratio` substitutes `0.0` for an unavailable annualization factor, fabricating a zero instead of publishing unavailable | `crates/quantrule-research/src/analysis/metrics_risk.rs:437` (`unwrap_or(0.0)`); `crates/quantrule-research/src/analysis/mod.rs:405-412` (returns `None` for fewer than two points or a zero-day period) | A degenerate or unsorted equity series can report a zero information ratio even though the ratio is not measurable; this contradicts the rule that a missing measurement is null, never zero | A: keep the factor optional and mark the metric unavailable; B: document the zero as intentional (not recommended) | A | A test with a same-day or unsorted equity series makes `information_ratio` unavailable with a stable reason; the metric dictionary agrees | Fixed | #1646, #1647 |
| AUD-2026-12-12-06 | Minor | analytics / evidence | The analysis route defaults missing execution totals to zero: `slippage_cost` is `summary.get("slippage").unwrap_or(0.0)`, and turnover, fill count, and rejection count default to empty/zero when their artifacts are absent | `crates/quantrule-evidence-service/src/routes/runs/analysis.rs:465`; `crates/quantrule-research/src/analysis/mod.rs:85-110` (`slippage_cost`, `turnover_notional`, `fill_count`, `rejection_count` are non-optional); `crates/quantrule-evidence-service/src/routes/runs/analysis.rs:110-155` (optional artifact reads) | A legacy or incomplete run can publish a cost-complete analysis with zero slippage/turnover/rejections, understating costs and hiding missing evidence | A: make these fields optional and publish unavailable reasons; B: require the execution summary/fills/rejections artifacts for a succeeded run and fail the analysis when one is absent | A | A run with the summary removed yields an unavailable cost metric, not zero; a complete run keeps the same values | Fixed | #1646, #1647 |
| AUD-2026-12-12-07 | Minor | docs / analytics | The metric dictionary says the Monte Carlo metrics are “trade-order reshuffles”, but the implementation resamples returns with replacement (a bootstrap), not a permutation of the trade order | `docs/manual/21-metric-dictionary.md:163-166`; `crates/quantrule-research/src/analysis/metrics_helpers.rs:261-288` (`generator.below(returns.len())` inside a resample loop); `crates/quantrule-research/src/analysis/mod.rs:36` (`MONTE_CARLO_PATHS`) | A reader interprets p05/p95 as a shuffled-order path distribution while the implementation samples the same return more than once; the method description is wrong | A: correct the dictionary to “seeded bootstrap resamples with replacement of the trade return series”; B: implement a true permutation if that was intended and re-baseline the metrics | A | The dictionary and `metrics_helpers.rs` use the same method name and describe the same sampling; no metric value changes | Fixed | #1646, #1647 |
| AUD-2026-12-12-08 | Minor | docs / strategy | `EventStrategyInput` says the snapshot carries “published progression and context values”, but the struct carries only bar identity, states, progression, and events; no context reading is exposed | `crates/quantrule-backtest/src/strategy/event_input.rs:1-8` (doc), `crates/quantrule-backtest/src/strategy/event_input.rs:40-66` (`EventTimeframeView` fields) | A reader may believe the strategy can read `ContextBar`; the actual boundary is narrower, and a future contributor could widen it by following the doc | A: correct the module doc to say context is available only as context events; B: expose `ContextBar` (a boundary change requiring human approval) | A | The module doc matches the struct fields; the boundary test in `input.rs` still passes | Fixed | #1646, #1647 |
| AUD-2026-12-12-09 | Minor | tooling / gate | `tools/gate.sh` full mode does not run the browser type check, unit tests, or build, so a local full-gate pass can coexist with a red `bun test`; the current baseline is exactly that state | `tools/gate.sh:55-61` (`full_gate` has no Bun step); `docs/workflows/change-scope.md:94` (web suite is separate); `.github/workflows/ci.yml:276-311` (CI `gate` requires the web jobs); `bun test` failure in AUD-01 | A release candidate can be locally “green” while the browser suite is red; the price-core merge is a concrete example | A: call the existing `web_gate` or a `bun run check && bun test && bun run build` step from full mode; B: keep the split and require an explicit web command before a release | A | A deliberately failing `bun test` fails `tools/gate.sh` in full mode; a passing web suite leaves the gate green | Fixed | #1646, #1647 |
| AUD-2026-12-12-10 | Info | model / report | `FlatSubtypeCounts.signal` has 24 bins (subtypes 1–24), but the registry now has signal subtype 25; an in-domain subtype 25 would be counted as `other` | `crates/quantrule-model/src/report/flat.rs:190-196`; `docs/registry/indicators.json` (source 60 events have subtype 25); current output is safe only because `AUD-02`’s source filter excludes them | If the report domain is widened, subtype 25 events silently land in `other`; the report has no explicit failure for an out-of-range in-domain subtype | A: replace the fixed array with a map or extend it to the supported range; B: keep the v4 array and add an assertion that the source filter still excludes every extended source | B alongside AUD-02 | A report test with an extended event either places it in a dedicated bin or proves the filter keeps it out; the count table has no silent `other` for a registered subtype | Fixed | #1646, #1647 |

## Detail

### AUD-2026-12-12-01 — Browser label test is stale

- Expected invariant: the web unit suite is green on `main`, and the generated
  label table test follows the registry rather than a copied count.
- Observed: `cd apps/web && bun test` reports 329 pass, 1 fail;
  `labels.test.ts:44` expects 150 events and receives 158. The generated table
  has 158 events (line 155) and 52 indicators (line 316). The registry has 158
  events and 52 indicators.
- Root cause: the 2026-12-12 price-core merge regenerated
  `labels.generated.ts` from the larger registry but did not update the two
  hardcoded counts in the web test. The Rust `labels` checker validates the
  generated table against the registry, not the web test’s literals, and
  `tools/gate.sh` full mode does not run `bun test`.
- Impact: the required browser suite and the CI `web` job fail; a release
  candidate cannot be accepted while this is red. The failure is not a product
  behavior defect, but it blocks the verification gate.
- Affected contracts/docs: `docs/registry/indicators.json`,
  `docs/registry/README.md`, `docs/workflows/change-scope.md`.
- Dependencies: none beyond the generated label table and the Bun toolchain.
- Effort: S. Update the test to derive its counts or to assert the new labels;
  avoid a second copied count.

#### Options
A. Derive the expected counts from a generated constant or assert the new
known labels, leaving completeness to the Rust `labels` checker.
B. Update the literals to 158 and 52.
C. Remove the count assertion and rely only on the checker.

#### Recommendation
A. The test should prove the table is usable and that representative new labels
exist; the registry-to-table completeness is already owned by
`qr-governance check --checker labels`.

#### Verification
`cd apps/web && bun test` passes. A deliberate one-event registry change still
fails the `labels` checker, and a deliberate label-table mutation still fails
the web test’s known-label assertions.

#### Links
None yet.

### AUD-2026-12-12-02 — The model report’s event total is core-only

- Expected invariant: a field named `total` in `summary.txt` and `report.json`
  counts the events the model published, and the artifact contract describes
  the domain it counts.
- Observed: `FlatReport` builds its event series from `timeframe.events()`
  filtered by `source_code < 19`. Only 25 of the 158 registered events have a
  source below 19; 133 are extended-source events. The eight price-core events
  have sources 58–60. `summary.txt` prints `timeframe.events.total`, and
  `report.json` writes `"total": events.total`. The full `events.csv` uses
  `timeframe.all_events()`, so the artifact set disagrees.
- Root cause: the flat report was deliberately frozen to the “v4 event domain”
  when extended events were added. The new price-core events reuse the
  extended mechanism, and the report field names and artifact contract were not
  re-evaluated. The comment at `flat.rs:414` records the filter, but the public
  field docs and `docs/config/2026-11-06/engine-artifacts.md` still call the
  value an event count and a total.
- Impact: a human reading `summary.txt` or `report.json` can conclude that a run
  emitted few or no momentum, volatility, risk, session, or other extended
  events while `events.csv` contains many. The report is materially
  misleading about the current model.
- Affected contracts/docs: `docs/config/2026-11-06/engine-artifacts.md`,
  `docs/manual/03-model.md`, `docs/model/2026-12-12/price-core.md`, and the
  public `FlatReport`/`FlatEventSeries` types.
- Dependencies: the report JSON envelope and the model bundle renderer.
- Effort: M. Additive extended counts are the smallest contract change; the
  all-events option changes existing core counts and needs a broader fixture and
  report update.

#### Options
A. Include every event in the flat report; replace the fixed subtype array with
a map or a larger table.
B. Keep the core bins unchanged and add a separate extended count/by-source
block to `FlatEventSeries`, `summary.txt`, and `report.json`.
C. Rename `total` to `core_total`, document the v4 domain, and leave extended
visibility to `events.csv`.

#### Recommendation
B. It makes the report truthful without changing the historical core counts or
the report’s cone of responsibility.

#### Verification
A report test over a fixture that emits at least one momentum or risk event
shows a populated extended block; `summary.txt`, `report.json`, and `events.csv`
agree on the total and the source breakdown. The existing v4 counts remain
unchanged.

#### Links
None yet.

### AUD-2026-12-12-03 — Price-core verification evidence overstates coverage

- Expected invariant: a verification row’s `causality`, `determinism`, and
  `golden` claims name tests that actually exercise those properties for that
  event, and every active event has at least one checked-in numeric lock.
- Observed: the manifest for 151–158 names the one-bar row tests for
  causality/determinism. Those tests construct two synthetic readings, call the
  detector at one bar, and assert the event appears; they do not append future
  bars or repeat the run. The `golden` scope names the family fixture test, but
  the fixture contains no 156–158 record at all. The event-verification matrix
  shows a check for causality/determinism on those rows.
- Root cause: the manifest maps properties to test names, and the checker only
  proves the named test exists. The new row tests were written as construct
  tests, not as causality/determinism/golden tests. The family fixture was not
  extended to trigger the risk thresholds.
- Impact: a numerical or condition regression in `signal.risk_expansion`,
  `signal.risk_contraction`, or `signal.risk_regime_change` would not fail the
  golden test; a causality regression in the new detectors would not fail the
  cited row test. The matrix overstates the evidence and the audit trail is
  weaker than it claims.
- Affected contracts/docs: `docs/registry/verification.json`,
  `docs/model/2026-11-06/event-verification.md`, and the price-core validation
  boundary.
- Dependencies: the extended event fixture and the family causality test.
- Effort: M. Add the missing records/row tests, then regenerate the matrix and
  run the verification checker.

#### Options
A. Add per-row tests for 151–158 that prefix/repeat the series and lock the
numeric record for 156–158; update the manifest and matrix.
B. Point causality/determinism to the family tests
(`appending_bars_does_not_change_past_events`,
`repeated_model_runs_publish_the_same_events`) and mark the golden row
`partial`/`n/a` until risk records exist.
C. Extend `extended_events_golden.csv` until all eight events appear, then cite
the family test as the golden evidence.

#### Recommendation
A, or B+C if the family scope is acceptable. The matrix must not show a check
for a property that the cited test does not exercise.

#### Verification
The fixture or a dedicated test triggers 156, 157, and 158; the manifest’s
causality and determinism tests append bars or repeat the run; the matrix is
regenerated from the manifest and the checker passes.

#### Links
None yet.

### AUD-2026-12-12-04 — Momentum zero-cross guard contradicts the registry

- Expected invariant: `signal.momentum_zero_cross` follows the published
  formula `sign(roc[t]) != sign(roc[t-1])` when both values are available.
- Observed: `momentum_events` additionally requires
  `now_sign != 0 && previous_sign != 0`. A transition from exactly `0.0` to a
  positive or negative ROC, or from a non-zero ROC to exactly `0.0`, is
  suppressed even though the two values are available and their signs differ.
  The row contract in `families.rs:277-287` exercises only `-1.0 -> 1.0`, so the
  zero boundary is untested.
- Root cause: an implementation edge-case guard was added without updating the
  registry formula or the price-core contract. The guard avoids a direction-0
  signal event, but that decision is not documented.
- Impact: a strategy that reads the event misses a contract-defined sign
  change at an exact-zero ROC. Exact zero is uncommon but reachable whenever the
  close returns to the same value after the momentum window.
- Affected contracts/docs: `docs/registry/indicators.json`,
  `docs/model/2026-12-12/price-core.md`, and the event verification row.
- Dependencies: quant review, because either option changes the event’s
  behavior or its contract.
- Effort: S.

#### Options
A. Change the code to emit on any sign change, with `direction_code = 0` for a
zero side, and add the boundary test.
B. Change the registry and price-core contract to say both sides must be
non-zero and add a no-emit boundary test.

#### Recommendation
B for the immediate correction, because a neutral zero-side signal event is not
clearly actionable; A only after the quant owner decides a zero-side event is
intended. Either way, the code, registry, matrix, and test must agree.

#### Verification
A test with `roc = [Some(0.0), Some(1.0)]` matches the chosen contract; the
registry formula and the code agree; the verification matrix row is updated.

#### Links
None yet.

### AUD-2026-12-12-05 — Information ratio fabricates zero

- Expected invariant: a metric that cannot be annualized is unavailable with a
  reason, never zero.
- Observed: `add_benchmark_metrics` computes
  `(periods_per_year(...).unwrap_or(0.0)).sqrt()`. `periods_per_year` returns
  `None` for fewer than two equity points or a zero-day period. The product then
  becomes `0.0`, so `information_ratio` is `Some(0.0)` whenever the mean active
  return and standard deviation are usable.
- Root cause: a convenience fallback for an optional annualization factor.
- Impact: a degenerate or unsorted equity artifact can show an information
  ratio of zero instead of unavailable. The metric is evaluation-only and does
  not enter the signal path, but the numeric contract is still violated.
- Affected contracts/docs: `docs/manual/21-metric-dictionary.md`.
- Dependencies: none.
- Effort: S.

#### Options
A. Keep the factor optional and mark the metric unavailable when it is absent;
add a same-day/unsorted test.
B. Document zero as intentional (not recommended).

#### Recommendation
A.

#### Verification
A test with a same-day or unsorted equity series makes `information_ratio`
unavailable with a stable reason; a normal series keeps the same value.

#### Links
None yet.

### AUD-2026-12-12-06 — Missing execution artifacts become zero costs

- Expected invariant: a cost or count that is not published is unavailable,
  not a fabricated zero.
- Observed: `costs()` reads `slippage` from `execution/summary.txt` with
  `unwrap_or(0.0)`. `turnover_notional`, `fill_count`, and `rejection_count`
  likewise default to zero/empty when their optional artifacts are missing.
  The analysis response is still marked available.
- Root cause: the analysis route treats every optional artifact as an empty
  input and the `Costs` struct uses non-optional numbers.
- Impact: a legacy or incomplete successful run can report zero slippage,
  turnover, fills, and rejections even though the evidence is missing. The
  analysis then understates costs and hides the missing evidence.
- Affected contracts/docs: the analysis response and
  `docs/manual/21-metric-dictionary.md`.
- Dependencies: the evidence-service artifact reader and the research `Costs`
  type.
- Effort: S/M. Making the fields optional touches the API contract and the
  renderer.

#### Options
A. Make these fields optional and publish unavailable reasons.
B. Require the execution summary, fills, and rejections artifacts for a
succeeded run and fail the analysis when one is absent.

#### Recommendation
A. It keeps a partial analysis useful while making the missing evidence
explicit.

#### Verification
A run with the summary removed yields an unavailable cost metric, not zero; a
complete run keeps the same values.

#### Links
None yet.

### AUD-2026-12-12-07 — Monte Carlo method is misdescribed

- Expected invariant: the metric dictionary names the method the code runs.
- Observed: the dictionary says “trade-order reshuffles”; the code draws
  `returns[generator.below(returns.len())]` in a loop, which is a bootstrap
  sample with replacement, not a permutation of the trade order.
- Root cause: documentation drift when the metric implementation was ported.
- Impact: a reader interprets the p05/p95 interval as a permutation
  distribution when it is a resampling distribution; the method description is
  wrong even though the code is deterministic and seeded.
- Affected contracts/docs: `docs/manual/21-metric-dictionary.md`.
- Dependencies: none.
- Effort: S.

#### Options
A. Correct the dictionary to “seeded bootstrap resamples with replacement of the
trade return series”.
B. Implement a true permutation if that was intended and re-baseline the
metrics.

#### Recommendation
A. A method change would alter metric values and is not a documentation fix.

#### Verification
The dictionary and `metrics_helpers.rs` use the same method name and describe
the same sampling; no metric value changes.

#### Links
None yet.

### AUD-2026-12-12-08 — Strategy input doc claims context values

- Expected invariant: the module doc describes the strategy boundary exactly.
- Observed: `EventStrategyInput` says the snapshot carries “published
  progression and context values”, but `EventTimeframeView` has bar identity,
  states, progression, and events; it has no `ContextBar`. Context is available
  only through context events.
- Root cause: the module doc was not narrowed when the snapshot was built.
- Impact: a reader may believe raw context readings are available to a strategy;
  following the doc could widen the boundary without approval.
- Affected contracts/docs: `crates/quantrule-backtest/src/strategy/event_input.rs`.
- Dependencies: none.
- Effort: S.

#### Options
A. Correct the module doc to say bar identity, states, progression, and events;
context is available only as context events.
B. Expose `ContextBar` in the snapshot, which is a boundary change requiring
human approval and boundary tests.

#### Recommendation
A.

#### Verification
The module doc matches the struct fields; the boundary test in `input.rs` still
passes.

#### Links
None yet.

### AUD-2026-12-12-09 — The local full gate omits the web suite

- Expected invariant: a green local full gate means the release-candidate
  client suite is green, or the gate documentation says exactly what it omits.
- Observed: `tools/gate.sh` full mode runs Rust formatting, clippy, tests,
  rustdoc, and the governance checkers; it does not run `bun run check`,
  `bun test`, or `bun run build`. `docs/workflows/change-scope.md` says the web
  suite is separate, but the baseline’s `bun test` is red while
  `tools/gate.sh` is green.
- Root cause: the gate scope split predates the current web suite; CI’s `gate`
  aggregator does require the web jobs, so the failure is caught only in CI.
- Impact: a local release candidate can look green while the browser suite is
  red. The price-core merge is a concrete example.
- Affected contracts/docs: `tools/gate.sh`, `docs/workflows/change-scope.md`,
  and the release checklist.
- Dependencies: the Bun toolchain on the local gate host.
- Effort: S.

#### Options
A. Call the existing `web_gate` or a `bun run check && bun test && bun run build`
step from full mode.
B. Keep the split and require an explicit web command before a release.

#### Recommendation
A. The web gate already exists; wiring it into full mode closes the blind spot
without changing the tiers.

#### Verification
A deliberately failing `bun test` fails `tools/gate.sh` in full mode; a passing
web suite leaves the gate green.

#### Links
None yet.

### AUD-2026-12-12-10 — The report subtype table stops at 24

- Expected invariant: every registered in-domain subtype has a bin, or the
  report fails loudly instead of calling it `other`.
- Observed: `FlatSubtypeCounts.signal` has 24 bins (subtypes 1–24). The registry
  now has signal subtype 25 on source 60. The current report is safe only
  because AUD-02’s `source_code < 19` filter excludes source 60; if the report
  domain is widened, subtype 25 lands in `other`.
- Root cause: a fixed-size table sized for the v4 domain while the registry
  continued to grow.
- Impact: latent. No current wrong output, but a future report change would
  silently mislabel a registered event.
- Affected contracts/docs: `crates/quantrule-model/src/report/flat.rs`.
- Dependencies: the AUD-02 decision.
- Effort: S.

#### Options
A. Replace the fixed array with a map or extend it to the supported range.
B. Keep the v4 array and add an assertion that the source filter excludes every
extended source.

#### Recommendation
B alongside AUD-02. If AUD-02 chooses the all-events option, take A.

#### Verification
A report test with an extended event either places it in a dedicated bin or
proves the filter keeps it out; the count table has no silent `other` for a
registered subtype.

#### Links
None yet.

## Limitations and unexamined areas

- The composed, multi-host, and HA tiers were not run; they are opt-in and
  require the Compose or Swarm lab. The fast gate and the Chromium browser suite
  are the evidence for this audit.
- The Firefox end-to-end project and the Windows client were not run. The
  Chromium project passed 181 tests with 1 skipped.
- The security sample covered the gateway auth/profile boundary, request header
  filtering, static-file and artifact path validation, upload spooling, config
  bundle paths, and the admin/email surfaces. No new Critical or Major security
  finding was confirmed in that sample; a dedicated security review remains a
  separate record when a change touches those boundaries.
- `cargo audit` reported no vulnerability and five yanked-crate warnings. The
  release note’s container CVE counts are not re-derived here.
- The audit did not consult earlier audit documents, by instruction. The
  findings and evidence above are from the current baseline only.

## Green criteria status

The audit is not green: `bun test` fails and four Major findings remain
unresolved. The Planner has re-read and verified every finding and written the
remediation plan with finding-to-fix traceability. The plan is `Proposed` and
implementation does not start until the human approves it. No code, test, issue,
or pull-request change was made by this audit.
