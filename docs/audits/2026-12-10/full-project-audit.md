# Full Project Audit — 2026-12-10

- Status: Published; the human approved the remediation plan on 2026-12-10. Findings are `In progress`; implementation is complete in the task worktree and the verification gate has passed.
- Baseline: `79a51121da23a075801d3674e5be49cfc2abb8ac` (`main`, 2026-12-10)
- Scope: full repository — data, model, backtest, app, contracts, services, shell,
  browser, deployment, governance, tests, and documentation
- Method: read-only code and document inspection, the full workspace gate, the
  web gate, the port-parity tier, the composed tier against the running v1.9.7
  stack, live shell reads, and dependency audits
- Prior audits: this is an independent pass. No prior audit findings were used
  as input; `docs/audits/` and `docs/refactors/` were excluded from the review.
- Remediation plan: [`docs/execution-plans/2026-12-10/full-project-audit-remediation.md`](../../execution-plans/2026-12-10/full-project-audit-remediation.md) (`Proposed`).
- Result: 0 Critical, 17 Major, 8 Minor, 1 Info. All findings are `Open`.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-10-01 | Major | model | `signal.pattern_engulfing` does not require the prior body to be engulfed and fires on ordinary bars | `crates/quantrule-model/src/readings/extended/anatomy.rs:59-66`; `crates/quantrule-model/src/events/extended/signals.rs:462-487`; live `inspect events` 411/730 hourly bars and 23/23 verify-mini hourly bars | A context event advertised as an engulfing pattern is false on most bars; it also takes precedence over the other pattern codes | A / B / C | A | A negative detector test plus regenerated golden fixture | In progress | — |
| AUD-2026-12-10-02 | Major | model | `level.gap_test` emits on every ATR-eligible bar with no gap | `crates/quantrule-model/src/events/extended/levels.rs:295-311`; live `inspect events` 730/730 hourly bars, 346 with `gap_atr == 0.0` | An always-true context event cannot distinguish a gap from a continuous open; the claim describes a gap | A / B / C | A | A no-gap negative test and a nonzero-gap test | In progress | — |
| AUD-2026-12-10-03 | Major | docs/release | `v1.9.4` release note is a stale draft and materially understates the release | `docs/releases/2026-12-08/v1.9.4.md:5-8,20-22,39`; tag `346de4f9`; `CHANGELOG.md:81-90`; `git diff --stat v1.9.3..v1.9.4 -- apps/web` = 196 files | The release record cannot say what shipped, what to roll back, or which evidence applies | A / B / C | A | Tag, note status, changelog, and browser diff agree | In progress | — |
| AUD-2026-12-10-04 | Major | docs/release | `docs/releases/notes.md` is a stale release index linked as authoritative | `docs/releases/notes.md:3-18` ends at v1.8.0; 32 release notes exist; `docs/releases/README.md:171` links it as the index | Readers cannot discover v1.9.x or v1.4–v1.6 from the linked index | A / B / C | A | The index lists every tag in `docs/releases/README.md` | In progress | — |
| AUD-2026-12-10-05 | Major | docs/workflow | `AGENTS.md` omits the current Full-Run workflow from its inventory and intake routing | `docs/workflows/README.md:53,80` lists Full-Run as Current; `grep -c full-run AGENTS.md` = 0; `AGENTS.md:200` and `:1153-1159` omit it | A release verifier following the normative instructions can miss the ordered all-surface workflow | A / B / C | A | The inventory, routing table, and Stage 0 list name Full-Run | In progress | — |
| AUD-2026-12-10-06 | Major | docs/recordkeeping | The record map omits simulation and verification records and its release statuses do not match shipped notes | `docs/workflows/recordkeeping.md:20-37`; `docs/workflows/simulation-research.md:110-120`; `docs/workflows/end-to-end-verification.md:46`; actual release statuses `Prepared`, `Tagged`, `Withdrawn` | Records produced by current workflows have no map-defined identity; release statuses cannot be validated | A / B / C | A | Every current record kind and actual release status has a map row | In progress | — |
| AUD-2026-12-10-07 | Minor | docs/workflow | The workflow index points historical records at a page with no history index | `docs/workflows/README.md:26`; `docs/README.md` has no `## History`; the table is `docs/architecture/README.md:126` | A reader is sent to the wrong page | A / B / C | A | The link lands on the History table | In progress | — |
| AUD-2026-12-10-08 | Minor | docs/command | `AGENTS.md` omits the implemented `research validate` command | `AGENTS.md:78`; `README.md:307`; `contracts/client-surface.json:2419`; `docs/architecture/command-surface.md:108` | An agent may not discover the read-only preflight before `research create` | A / B / C | A | The Research surface list names `research validate` | In progress | — |
| AUD-2026-12-10-09 | Minor | docs/length | `docs/manual/08-operations.md` is 337 lines, over the 330-line reference cap, and the checker does not scan the manual | `wc -l docs/manual/08-operations.md` = 337; `AGENTS.md:188`; `crates/quantrule-governance/src/checks/doc_length.rs:16-45` excludes `docs/manual/` | The cap and the checker disagree at the manual boundary | A / B / C | A | The manual chapter is at or under the chosen cap and the checker covers it | In progress | — |
| AUD-2026-12-10-10 | Minor | model/docs | `level.vwap_test` claims a bar-range intersection but implements a close-distance test | `crates/quantrule-model/src/events/extended/vwap.rs:23-39`; `docs/registry/indicators.md:84`; `docs/registry/indicators.json:2216` | A wick-only touch is missed and a close-only near test is reported as a range test | A / B / C | A | A wick-only and a close-only case each produce the documented result | In progress | — |
| AUD-2026-12-10-11 | Minor | security | Evidence, stage, and model-bundle temporary files are not created with the private permissions used by uploads and the worker workspace | `crates/quantrule-evidence-service/src/evidence/staged.rs:129-141`; `crates/quantrule-backtest-service/src/stage/model.rs:158-169`; `crates/quantrule-backtest-service/src/stage/portfolio.rs:361-374`; `crates/quantrule-backtest-service/src/stage/strategy.rs:349`; `crates/quantrule-model-service/src/bundle.rs:337-352`; `crates/quantrule-app/src/artifact/write.rs:68-73` | On a shared host, another local user could read or pre-create predictable staging paths; the host is trusted today, so this is defense in depth | A / B / C | A | Directory `0700`, file `0600`, and symlink-refusal tests | In progress | — |
| AUD-2026-12-10-12 | Info | docs/contract | The canonical digest contract names `results.json`, but the current model writes `model/result.json` and excludes it by design | `crates/quantrule-service-api/src/manifest.rs:217-234`; live run has `model/result.json` and no `results.json`; `docs/manual/06-backtest.md:109-113` | The contract name is stale; a reader may assume the model result is covered when it is not | A / B / C | A | The contract names the current artifact or states it is intentionally excluded | In progress | — |
| AUD-2026-12-10-13 | Major | security | Local secrets and CA private keys enter the Docker build context | `.dockerignore:1-18`; `Makefile:36-38`; `compose.yaml:22-24`; `tools/secrets.sh:93-116`; `tools/pki.sh:78-89` | A remote or shared builder receives database credentials and root/intermediate CA keys; build cache/context storage can retain them | A / B / C | A | `.dockerignore` excludes the secret and PKI trees and a guard fails if they are added | In progress | — |
| AUD-2026-12-10-14 | Major | security | Sign-in rate limits are check-then-insert and bypassable under concurrency | `crates/quantrule-gateway/src/auth/routes.rs:64-107`; `crates/quantrule-gateway/src/adapters/postgres/auth.rs:315-367` | Concurrent unauthenticated requests all observe a count below the cap, then all record and send; open registration permits email flooding and rapid table growth | A / B / C | A | A concurrency test at the cap accepts one request and rejects the rest | In progress | — |
| AUD-2026-12-10-15 | Major | security/data | Gateway auth tables have no retention or cleanup | `crates/quantrule-gateway/migrations/0008_accounts.sql:9-53`; no runtime `DELETE FROM gateway.*` for requests, tokens, sessions, or users | Expired sessions and consumed tokens remain; login requests and open-registration users grow without bound, retaining email PII | A / B / C | A | A retention sweep and its row-count test | In progress | — |
| AUD-2026-12-10-16 | Major | data/performance | Dataset upload materializes the source, candle vector, canonical text, and content bytes at once | `crates/quantrule-runtime/src/config.rs:43-44`; `crates/quantrule-data-service/src/routes/datasets.rs:96-117`; `crates/quantrule-data-service/src/ingest.rs:144-252` | One 512 MiB upload can hold multiple copies and concurrent uploads can exhaust memory and OOM the data service or host | A / B / C | A | A bounded-memory upload path and an aggregate/concurrency test | In progress | — |
| AUD-2026-12-10-17 | Minor | security | The repository config scanner follows symlinks and does not enforce root containment | `crates/quantrule-data-service/src/configs/scan.rs:85-109` | A symlink under the read-only config mount can be catalogued as a config body or make the scanner traverse outside the root; a cycle can hang startup | A / B / C | A | Symlink and root-escape tests | In progress | — |
| AUD-2026-12-10-18 | Major | client parity | The browser computes the simulation human-versus-oracle review in TypeScript, with no command or shell equivalent | `apps/web/src/lib/simulationReview.ts:193-328`; `apps/web/src/lib/SimulationReviewPanel.svelte:32-34`; `contracts/client-surface.json` has no review command | A research comparison is reachable only from the browser and the client holds research logic, contrary to the thin-client boundary | A / B / C | A | A server review use case, a command, and both clients rendering it | In progress | — |
| AUD-2026-12-10-19 | Major | client correctness | The review panel claims every mark agrees when there are zero matched pairs | `apps/web/src/lib/SimulationReviewPanel.svelte:204-207`; `apps/web/src/lib/simulationReview.ts:321-327`; origin filter at `SimulationRunDetail.svelte:108-110` | A false research-agreement claim can be shown with only human-only or oracle-only marks | A / B / C | A | The agreement message requires at least one matched pair and shows unmatched counts | In progress | — |
| AUD-2026-12-10-20 | Major | client correctness | The browser config diff ignores `references` and can report equality for different configs | `apps/web/src/lib/ConfigDiff.svelte:28-35,85-98`; `apps/web/src/lib/types.ts:130-140`; no `config diff` command | A reference-only change is reported as equal, which is a false provenance comparison | A / B / C | A | A reference-only diff is reported, and a server/command comparison exists | In progress | — |
| AUD-2026-12-10-21 | Major | tests/parity | The “exercises every command” parity test exercises about 15 use cases and checks only the 98-row length | `apps/web/src/lib/clientParity.test.ts:836-890`; `crates/quantrule-shell/tests/client_parity.rs:362-518` | A dead binding or an uncalled command route can pass the named parity test, so the parity claim is not supported | A / B / C | A | A table-driven test invokes every command’s declared route | In progress | — |
| AUD-2026-12-10-22 | Major | model/strategy | The staged event filter trusts the triple, and a strategy can name a registered event absent from the model feed without an error | `crates/quantrule-app/src/stages/strategy/bundle.rs:489-495`; `crates/quantrule-backtest/src/strategy/event_input.rs:209-217`; `crates/quantrule-backtest/src/strategy/event.rs:392-412`; `crates/quantrule-app/src/stages/strategy/context.rs:57-91` | A diagnostic code can enter the public snapshot on a signal triple; a valid signal on an absent session/panel event silently never fires | A / B / C | A | Exact-key filter plus a strategy-event availability check with a typed refusal | In progress | — |
| AUD-2026-12-10-23 | Major | backtest | A stop-entry’s same-bar protective bracket can record a pre-entry stop fill | `crates/quantrule-backtest/src/execution/engine/mod.rs:292-297`; `crates/quantrule-backtest/src/execution/engine/exit.rs:21-75`; `crates/quantrule-backtest/src/execution/bracket_entry_tests.rs:339-357`; `docs/config/2026-11-06/engine-artifacts.md:215-221` | The backtest can silently record a stop that was not live before the intrabar trigger, biasing bracket results and contradicting “never invents a fill” | A / B / C | A | A stop-entry bar whose low precedes the trigger is refused or resolved without a stop | In progress | — |
| AUD-2026-12-10-24 | Major | app/evidence | The local staged backtest does not verify the model bundle’s data identity against the run config | `crates/quantrule-app/src/stages/backtest_from_model.rs:83-96`; `crates/quantrule-app/src/stages/backtest.rs:545-555,740-745`; the distributed worker verifies its manifest at `crates/quantrule-backtest-service/src/backtest/worker.rs:120-140` | A model bundle from dataset A can be backtested under a config naming dataset B, mislabelling local evidence | A / B / C | A | A mismatched bundle/config data identity is refused with a typed error | In progress | — |
| AUD-2026-12-10-25 | Minor | client parity | Residual browser/shell divergences: absence handling, dry-run JSON, note requirement, omitted fields, and chart origin | `apps/web/src/lib/lineage.ts:13-20`; `crates/quantrule-shell/src/command/dispatch/history.rs:110-116`; `SimulationDecisionPanel.svelte:58-73`; `RunCompare.svelte:136-169`; `SimulationChart.svelte:211-219` | The two clients return different shapes, require different inputs, or show different fields for the same use case | A / B / C | A | Each divergence has a contract test or is removed | In progress | — |
| AUD-2026-12-10-26 | Minor | model/evaluation | Residual evaluation/provenance gaps: benchmark notional, recomputed state columns, and FNV panel identity | `crates/quantrule-backtest/src/benchmark/mod.rs:367`; `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs:65-68,624-650`; `crates/quantrule-app/src/artifact/model_bundle/provenance.rs:200-212` | The random null is not fixed-notional, the CSV can drift from the model’s state mapping, and panel provenance uses a non-cryptographic 64-bit hash | A / B / C | A | Each value is derived from one authority and covered by a test | In progress | — |

## Detail

### AUD-2026-12-10-01 — Engulfing event is over-broad

- **Expected invariant.** `signal.pattern_engulfing` is registered as a context
  event whose claim is “A bar that engulfs the prior body marks an engulfing
  pattern” (`docs/registry/indicators.md:174`; registry code 110). A bullish
  engulfing pattern requires the prior candle to be bearish and the current body
  to contain the prior body; the mirror applies to a bearish pattern.
- **Observed.** The detector uses only
  `close > open && open <= previous.close && close >= previous.open`
  (`crates/quantrule-model/src/readings/extended/anatomy.rs:59-66`). It does not
  require the previous candle to be opposite, does not require strict body
  containment, and uses inclusive bounds. The event is emitted whenever
  `pattern_code` is 1 or 2
  (`crates/quantrule-model/src/events/extended/signals.rs:462-487`).
- **Reproduction.** The verify-mini hourly series reports code 110 on all 23
  hourly bars. The 30-day BTC hourly series reports 411 code-110 events over 730
  bars (56.3%). On the verify-mini reset bars the prior body is 100.0→109.5 and
  the current body is 100.0→109.2, which does not contain the prior body, yet
  the event is emitted:
  `cargo run --quiet -p quantrule-shell -- inspect events sha256:83640c89e8098bafb4ce2b291bf4b06edb6149aed3ef585376869ad4e3846e8a --timeframe 1h`
  and the same command with `sha256:4dae691bac2619ae28d50a71074b4e6f882ebb47ef0e1c45bf742a36d2c131a2`.
- **Root cause.** The formula and the claim disagree. The checked-in formula
  (`docs/model/2026-11-05/indicator-coverage.md:113`) is an endpoint comparison,
  not a body-engulfing definition, and the only detector test is the positive
  case `crates/quantrule-model/src/readings/extended/tests.rs:625-634`. No test
  asserts that an ordinary rising bar is not engulfing.
- **Impact.** The model publishes a false context event on ordinary bars. The
  pattern precedence then starves later patterns on those bars. A strategy that
  names context event 110 can react to a pattern that did not occur. The golden
  fixture locks the current behavior, so a fix requires a deliberate fixture
  regeneration and Quant validation.
- **Affected contracts/docs.** Registry code 110; `docs/model/2026-11-05/indicator-coverage.md`;
  `docs/model/2026-11-06/event-verification.md` (pattern family marked partial).
- **Dependencies.** The fix changes model behavior, so the Quant Researcher,
  Quant Developer, and Quant Validator are required in addition to this audit.
- **Effort.** Small code change, small test change, golden regeneration, and a
  Quant validation record.

#### Options

A. Define engulfing correctly: prior candle opposite, current body strictly
   contains the prior body; add negative tests for equal bounds and same-color
   bars; regenerate the pattern goldens. (Recommended)
B. Keep the endpoint formula and rewrite the claim to describe a directional
   open/close overlap; this is a documentation change only and leaves the event
   broad.
C. Retire the event or make it a non-default context flag.

#### Recommendation

A. The current claim is false for the implemented formula, and the event should
not be published as an engulfing pattern until it satisfies the claim.

#### Verification

Add a detector test with two consecutive bullish bars whose bodies overlap but
do not contain one another; assert code 110 is absent. Regenerate the extended
event goldens deliberately and run the model golden and edge-case suites. The
Quant Validator records the before/after counts on the fixed fixtures.

#### Links

None yet; the Planner owns the fix issue and plan.

### AUD-2026-12-10-02 — Gap-test event fires with no gap

- **Expected invariant.** `level.gap_test` claims “A gap within the test band
  marks a test of the prior close” (`docs/registry/indicators.md:147`; registry
  code 83). A bar whose open equals the prior close has no gap and should not be
  a gap event.
- **Observed.** After the gap-fill branch, the detector emits when
  `gap.abs() <= 0.2` (`crates/quantrule-model/src/events/extended/levels.rs:295-311`).
  Zero satisfies the predicate. On the 30-day BTC hourly series, code 83 is
  emitted on all 730 ATR-eligible bars; 346 of those bars record
  `primary_value = 0.0`.
- **Reproduction.** The same `inspect events` command as AUD-01 on
  `sha256:4dae691bac2619ae28d50a71074b4e6f882ebb47ef0e1c45bf742a36d2c131a2`
  with `--timeframe 1h`, filtered to `event_code == 83`.
- **Root cause.** The registered formula uses an absolute band with no lower
  bound, so the event is true for a continuous open as well as for a gap. The
  claim and the name describe a gap that the predicate does not require.
- **Impact.** A context event that is always true adds no information and can
  mislead a strategy author. It is also a direct claim/behavior contradiction.
- **Affected contracts/docs.** Registry code 83;
  `docs/model/2026-11-05/indicator-coverage.md` (gap row);
  `docs/model/2026-11-06/event-verification.md`.
- **Dependencies.** The fix changes model behavior; the Quant roles are
  required.

#### Options

A. Require a nonzero (and optionally configured minimum) gap before emitting;
   add a zero-gap negative test and regenerate the gap golden. (Recommended)
B. Keep the predicate and rename the event and claim to “prior-close test”,
   documenting that a zero gap is included.
C. Retire the event.

#### Recommendation

A. The event is named and claimed as a gap event; it should not be emitted for
a zero gap. If the model owner intends a prior-close test, B is the honest
documentation-only alternative.

#### Verification

A no-gap bar and a bar opening exactly at the prior close must not emit code 83;
a bar with a nonzero gap inside the band must emit it. Update the registry and
the golden fixture, then run the event edge-case suite.

#### Links

None yet.

### AUD-2026-12-10-03 — `v1.9.4` release note is stale

- **Expected invariant.** A release note is the immutable record of one tag:
  its commit, status, scope, image, and evidence.
- **Observed.** `docs/releases/2026-12-08/v1.9.4.md:5-8` says
  `Commit: pending`, `Status: Prepared; tag pending`, and `Release: pending`.
  The tag exists at `346de4f9` (`git rev-list -n1 v1.9.4`;
  `docs/releases/README.md:95`). The note says the release changes no browser
  behavior (`:20-22,39`), while `CHANGELOG.md:81-90` lists simulation series and
  chart, report email, design tokens, overview, and deep links, and
  `git diff --stat v1.9.3..v1.9.4 -- apps/web` reports 196 files and 21,403
  insertions.
- **Root cause.** The note was published in the prepared state and never moved
  to its released form; the scope statement was not reconciled with the
  changelog and the web diff.
- **Impact.** The release record cannot be used to determine what shipped, what
  to roll back, or which evidence applies. The README and architecture index
  repeat the understated description.
- **Affected contracts/docs.** `docs/releases/2026-12-08/v1.9.4.md`;
  `docs/releases/README.md`; `README.md`; `docs/architecture/README.md`.
- **Dependencies.** Release records are append-only; the correction must be a
  dated addendum or a future note, not a silent rewrite of published evidence.

#### Options

A. Add a dated addendum to the v1.9.4 note recording the tag, commit, released
   status, and the corrected browser scope; update the index description.
   (Recommended)
B. If the note is still an unpublished draft, rewrite it before publication;
   the existing tag makes this unlikely.
C. Publish a superseding correction note that links forward.

#### Recommendation

A. Preserve the original record and add the dated correction.

#### Verification

The note carries the real tag and commit, its status is consistent with the tag
map, and its scope matches the changelog and the web diff.

#### Links

None yet.

### AUD-2026-12-10-04 — Release notes index is stale

- **Expected invariant.** The release index named by the release README lists
  every release note and does not contradict the tag map.
- **Observed.** `docs/releases/notes.md:3-18` has 14 rows ending at `v1.8.0`;
  the repository has 32 release-note files. `docs/releases/README.md:171` links
  it as the release notes index. Its last update is `705f6b4a` on 2026-12-02.
  It also says the listed releases describe surfaces removed by P3 while
  including post-cutover releases `v1.7.0` and `v1.8.0`.
- **Impact.** A reader cannot discover v1.9.x or v1.4–v1.6 through the linked
  index and is given a false historical boundary.
- **Affected contracts/docs.** `docs/releases/notes.md`;
  `docs/releases/README.md`.
- **Dependencies.** Release records are append-only; regenerate the index from
  the tag map rather than editing historical notes.

#### Options

A. Regenerate `notes.md` from `docs/releases/README.md` and state its historical
   boundary explicitly. (Recommended)
B. Remove the link and point readers to the authoritative release README.
C. Mark `notes.md` as a historical pre-v1.9 index and add a current index.

#### Recommendation

A, or B if the duplicate index is not worth maintaining.

#### Verification

Every release tag in the README maps to one row in the notes index, and the
index’s historical note is true.

#### Links

None yet.

### AUD-2026-12-10-05 — Full-Run workflow is missing from AGENTS.md

- **Expected invariant.** The normative instructions route every current
  workflow, and the workflow index is the authority.
- **Observed.** `docs/workflows/README.md:53,80` lists `full-run.md` as
  `Current` and usable now. `grep -c 'full-run' AGENTS.md` returns 0. The
  workflow inventory at `AGENTS.md:200` and the Stage 0 intake list at
  `AGENTS.md:1153-1159` omit it. The shell `help workflows` selection guide also
  omits it.
- **Impact.** A release verifier following AGENTS.md may use only end-to-end
  verification and miss the ordered every-surface verification introduced for
  v1.9.6.
- **Affected contracts/docs.** `AGENTS.md`; `docs/workflows/README.md`;
  `crates/quantrule-shell/src/command/help.rs`.
- **Dependencies.** A workflow change or a change to the Stage 0 routing is a
  human-approved methodology change.

#### Options

A. Add Full-Run to the inventory, the workflow-selection table, the Stage 0
   list, and the `help workflows` guide. (Recommended)
B. Add one pointer in AGENTS.md that the workflow index is the complete list and
   leave the detailed tables unchanged.
C. Remove Full-Run from the current index (not recommended; the workflow is
   current and used by the v1.9.6/v1.9.7 release evidence).

#### Recommendation

A.

#### Verification

`grep -n 'full-run' AGENTS.md` returns the routing entries, and the help guide
names the workflow.

#### Links

None yet.

### AUD-2026-12-10-06 — Record map omits current record kinds and uses stale release statuses

- **Expected invariant.** A record not in the record map is a defect; the map
  names the record kind, path, ID, owner, and statuses.
- **Observed.** `docs/workflows/recordkeeping.md:20-37` has no simulation
  record and no verification-report record. `docs/workflows/simulation-research.md:110-120`
  says one simulation run is one record in the `simulation` schema.
  `docs/workflows/end-to-end-verification.md:46` requires a verification record;
  `docs/manual/19-records.md:59` places it at `docs/reports/<date>/<file>.md`.
  The release status row (`:32`) lists `Planned, Ready, Released, Rolled back,
  Superseded`, while actual release notes use `Prepared`, `Tagged`, `Withdrawn`,
  and `Released`; those values are not in the map.
- **Impact.** Current workflows produce records with no map-defined identity,
  owner, or status. Status consistency cannot be enforced, and the
  `qr-governance` checks do not catch it.
- **Affected contracts/docs.** `docs/workflows/recordkeeping.md`;
  `docs/workflows/simulation-research.md`;
  `docs/workflows/end-to-end-verification.md`;
  `docs/manual/19-records.md`.
- **Dependencies.** The simulation record lives in the `simulation` schema, not
  a Markdown file; the map can name the schema and the read path.

#### Options

A. Add the simulation and verification records to the map and align the release
   status vocabulary with the template and actual notes. (Recommended)
B. Move the release status definition to `docs/releases/README.md` and have the
   record map reference it.
C. Leave the map as an overview and remove the “not in the map is a defect”
   claim.

#### Recommendation

A.

#### Verification

Every record kind produced by a current workflow has a map row, and every status
used by a release note appears in the map.

#### Links

None yet.

### AUD-2026-12-10-07 — Historical-records link points at the wrong page

- **Expected invariant.** A workflow-index link lands on the document that
  actually holds the historical-record index.
- **Observed.** `docs/workflows/README.md:26` says “Historical records are
  indexed by `docs/README.md`.” `docs/README.md` has no `## History` section;
  the table is at `docs/architecture/README.md:126`.
- **Impact.** A reader looking for historical records is sent to a page that
  only describes document kinds and status ownership.
- **Affected contracts/docs.** `docs/workflows/README.md`;
  `docs/architecture/README.md`.
- **Dependencies.** None.

#### Options

A. Point the sentence at `docs/architecture/README.md#history`. (Recommended)
B. Add the History table to `docs/README.md` and keep the link.
C. Remove the sentence.

#### Recommendation

A.

#### Verification

The link target resolves to a page containing `## History`.

#### Links

None yet.

### AUD-2026-12-10-08 — AGENTS.md omits `research validate`

- **Expected invariant.** The Research surface list names every implemented
  research command.
- **Observed.** `AGENTS.md:78` lists `research create`, `submit`, `list`,
  `show`, `compare`, `decide`, `baseline list`, `baseline show`, and
  `invalidation list`, but not `research validate`. The command is implemented
  in `contracts/client-surface.json:2419`, `README.md:307`, and
  `docs/architecture/command-surface.md:108`.
- **Impact.** An agent may not discover the read-only preflight that the manual
  requires before `research create`.
- **Affected contracts/docs.** `AGENTS.md`.
- **Dependencies.** None.

#### Options

A. Add `research validate` to the list. (Recommended)
B. Leave the detailed list to the command reference and replace it with a
   pointer.
C. Remove the list from AGENTS.md.

#### Recommendation

A.

#### Verification

The list contains exactly the research commands in the client contract.

#### Links

None yet.

### AUD-2026-12-10-09 — Manual chapter exceeds the reference cap and the checker does not cover it

- **Expected invariant.** A current reference document may reach 330 lines, and
  the doc-length checker enforces the cap on current documents.
- **Observed.** `docs/manual/08-operations.md` is 337 lines. `AGENTS.md:188`
  sets the 330-line reference cap. `crates/quantrule-governance/src/checks/doc_length.rs:16-45`
  scans the docs index, release README, run contract, architecture set, ADRs,
  and tutorials, but not `docs/manual/`.
- **Impact.** The cap and the checker disagree at the manual boundary; a seven-
  line overrun is currently invisible to the gate.
- **Affected contracts/docs.** `docs/manual/08-operations.md`;
  `AGENTS.md`; `doc_length.rs`.
- **Dependencies.** Whether a manual chapter is a “reference document” is a
  documentation-scope decision; the cap wording should be explicit.

#### Options

A. Trim the chapter to 330 lines and add `docs/manual/` to the checker.
   (Recommended)
B. Treat the manual as a separate kind with an explicit cap and update both the
   AGENTS wording and the checker.
C. Record the manual as out of scope for the cap.

#### Recommendation

A, or B if the manual is intentionally allowed to be longer.

#### Verification

`wc -l` is at or under the chosen cap, and the checker fails a temporary
overrun in `docs/manual/`.

#### Links

None yet.

### AUD-2026-12-10-10 — VWAP test claim says range, implementation says close

- **Expected invariant.** A registered event's claim, formula, and detector
  describe the same condition.
- **Observed.** `level.vwap_test` claims “A bar range that intersects the
  session VWAP marks a test” (`docs/registry/indicators.md:84`). The detector
  uses `abs(close - vwap) <= 0.2 * ATR`
  (`crates/quantrule-model/src/events/extended/vwap.rs:23-39`), and the
  registry formula is the same close-distance form
  (`docs/registry/indicators.json:2216`). A wick-only touch is missed; a bar
  whose close is near the VWAP but whose range does not test it is reported.
- **Impact.** The context event does not measure the claimed relationship.
  This is a Minor semantic defect because the implemented condition is explicit
  and the event is context, not signal.
- **Affected contracts/docs.** Registry code 20; `docs/registry/indicators.md`.
- **Dependencies.** None for the documentation correction; a code change would
  be model behavior and require the Quant roles.

#### Options

A. Reword the claim to “a close within the test band of the session VWAP” so
   claim and formula agree. (Recommended)
B. Change the detector and formula to a bar-range intersection; this is model
   behavior and needs Quant validation.
C. Leave it.

#### Recommendation

A, unless the model owner intended the range definition.

#### Verification

A wick-only touch and a close-only near test each produce the documented
result, and the registry claim matches the test.

#### Links

None yet.

### AUD-2026-12-10-11 — Temporary staging is not private

- **Expected invariant.** Artifact staging and atomic writes use a private
  directory and a file created with `O_EXCL`, as the upload and worker paths do
  after the 2026-12-09 hardening.
- **Observed.** `crates/quantrule-evidence-service/src/evidence/staged.rs:129-141`
  creates a predictable temporary directory with `std::fs::create_dir` and a
  file with `OpenOptions::create_new` but no explicit mode. The stage executors
  in `crates/quantrule-backtest-service/src/stage/model.rs:158-169`,
  `crates/quantrule-backtest-service/src/stage/portfolio.rs:361-374`, and
  `crates/quantrule-backtest-service/src/stage/strategy.rs:349` use a
  predictable `temp_dir()` path with `create_dir_all`. The model service's
  `Staging` path is the same pattern (`crates/quantrule-model-service/src/bundle.rs:337-352`),
  and its config loader creates directories under the process temp directory
  (`crates/quantrule-model-service/src/model/config.rs:72`). The atomic writer
  uses `.tmp.<pid>` and `File::create`
  (`crates/quantrule-app/src/artifact/write.rs:68-73`), which follows a
  pre-created symlink.
- **Impact.** On a shared host, another local user could read staged artifacts
  or pre-create a path to redirect a write. The current security model says the
  host is trusted, so this is defense-in-depth and a consistency gap, not an
  internet-facing vulnerability.
- **Affected contracts/docs.** `docs/architecture/security.md`; the staging
  modules above.
- **Dependencies.** None.

#### Options

A. Use `DirBuilder` with mode `0700` and `OpenOptionsExt` with mode `0600` /
   `create_new` on every staging and atomic-write path; add permission and
   symlink tests. (Recommended)
B. Document the host-trust assumption and keep the current paths.
C. Harden only the evidence download path, which carries the most sensitive
   bytes.

#### Recommendation

A, matching the already-hardened upload and worker workspace paths.

#### Verification

A test creates a staging directory and asserts `0700`/`0600`, and a
pre-created symlink at the target is refused.

#### Links

None yet.

### AUD-2026-12-10-12 — Canonical digest contract names an absent artifact

- **Expected invariant.** The canonical-digest contract names the artifacts the
  current pipeline writes.
- **Observed.** `crates/quantrule-service-api/src/manifest.rs:217-234` includes
  exactly `results.json`, `metrics.json`, `*.csv`, and `*.ndjson`. A live run
  has `model/result.json` and no `results.json`; `docs/manual/06-backtest.md:109-113`
  says the other JSON reports are not canonical because they record identity or
  context. The model result is therefore intentionally excluded, but the
  contract still names `results.json`.
- **Impact.** The name is stale. A reader may assume the model result is covered
  when it is not; an implementer may add a `results.json` and change the digest
  unexpectedly.
- **Affected contracts/docs.** `manifest.rs`; `docs/manual/06-backtest.md`;
  AGENTS.md section 12.
- **Dependencies.** None.

#### Options

A. State that `results.json` is a legacy name and that the current model result
   is intentionally excluded; align the manual and AGENTS wording.
   (Recommended)
B. Include `model/result.json` in the canonical set; this changes the digest and
   is a behavior change.
C. Leave the name as a historical compatibility alias.

#### Recommendation

A. This is an information-level contract clarity issue, not a wrong digest for
the current artifact set.

#### Verification

The canonical-artifact list in code, the manual, and AGENTS.md agree on the
current names and the exclusion of the model result.

#### Links

None yet.

### AUD-2026-12-10-13 — Secrets and CA keys enter the Docker build context

- **Expected invariant.** Local secret and PKI trees never enter a Docker build
  context, especially not one sent to a remote or shared builder.
- **Observed.** `.dockerignore:1-18` excludes `docs`, `data`, `tools`, `config`,
  and build output, but not `secrets/` or `pki/`. `Makefile:36-38` makes `up`
  depend on `secrets pki` and then runs `docker compose build`;
  `compose.yaml:22-24` uses `context: .`. `tools/secrets.sh` writes database
  URLs and credentials; `tools/pki.sh` writes the root and intermediate CA
  private keys. The Dockerfile does not `COPY` them, but the context boundary
  is already crossed.
- **Impact.** A remote or shared Docker/Podman builder receives database
  credentials and CA keys, and builder cache or context storage can retain
  them. This is a credential-exposure risk even though the final image is clean.
- **Affected contracts/docs.** `.dockerignore`; `Makefile`; `compose.yaml`;
  `docs/architecture/security.md` (secret handling).
- **Dependencies.** The local stack needs secrets and PKI at runtime, but not
  in the build context.

#### Options

A. Add `secrets/`, `pki/`, `deploy/**/secrets/`, and `deploy/**/pki/` to
   `.dockerignore`, and add a governance check that fails if any is missing.
   (Recommended)
B. Build from a clean staging directory that contains only the copied build
   inputs.
C. Use a documented BuildKit build-secret flow for any build-time secret
   (none is currently needed).

#### Recommendation

A. It closes the context boundary without changing the runtime secret mounts.

#### Verification

Build with a sentinel file under `secrets/` and assert the context listing does
not contain it; the `.dockerignore` check runs in the gate.

#### Links

None yet.

### AUD-2026-12-10-14 — Sign-in rate limits are non-atomic

- **Expected invariant.** A rate limit is enforced atomically, so N concurrent
  requests cannot all pass the same check.
- **Observed.** `crates/quantrule-gateway/src/auth/routes.rs:64-107` counts the
  global window, counts the per-email window, and only then records the request.
  `crates/quantrule-gateway/src/adapters/postgres/auth.rs:315-367` implements
  each count and the insert as separate queries with no transaction or lock.
  Concurrent requests can all read a count below the cap and then all insert,
  create login rows, and send mail.
- **Impact.** An unauthenticated caller can bypass the global cap and the
  per-email cooldown, flood arbitrary addresses, grow the gateway tables, and
  consume mail-provider quota. Open registration is the default.
- **Affected contracts/docs.** `docs/config/2026-12-04/accounts.md` (rate-limit
  claims); auth routes and store.
- **Dependencies.** A single PostgreSQL transaction or advisory lock is already
  used elsewhere in the workspace; no new dependency is required.

#### Options

A. Do the count, decision, and insert in one transaction guarded by an
   advisory lock (or an atomic counter table); return the rate-limit error from
   the same transaction. (Recommended)
B. Add an in-process limiter per gateway replica, accepting that HA mode still
   allows N replicas’ worth of requests.
C. Use a dedicated rate-limit table with an atomic upsert and a unique bucket
   key.

#### Recommendation

A. It preserves the documented global and per-email limits across replicas.

#### Verification

A concurrency test at `QR_LOGIN_GLOBAL_PER_MINUTE=1` starts many requests and
asserts exactly one accepted; a per-email test does the same.

#### Links

None yet.

### AUD-2026-12-10-15 — Gateway auth tables have no retention

- **Expected invariant.** Expired and consumed authentication records are
  removed or bounded, and PII retention is deliberate.
- **Observed.** The gateway migrations create `gateway.users`,
  `gateway.sessions`, `gateway.login_tokens`, and `gateway.login_requests`
  (`crates/quantrule-gateway/migrations/0008_accounts.sql:9-53`). There is no
  runtime `DELETE FROM gateway.*` for these tables; the only deletes found are
  in tests. `session_for_token` filters expired and revoked sessions but does
  not remove them, and `request_login` records every request.
- **Impact.** Login requests, users, login tokens, and sessions grow without
  bound; email addresses are retained indefinitely. At the default cap, a
  single address can generate tens of millions of `login_requests` rows per
  year even before the rate-limit race.
- **Affected contracts/docs.** Security and data-retention sections of
  `docs/architecture/security.md`; gateway migrations.
- **Dependencies.** A retention window and an operator-visible cleanup report
  are policy decisions; the mechanism can live in the gateway background work.

#### Options

A. Add a scheduled retention sweep for requests beyond the login TTL, consumed
   login tokens, and expired/revoked sessions, with a documented PII window and
   a row-count test. (Recommended)
B. Keep the records but add a hard cap/partition and document the retention
   policy and residual PII risk.
C. Delete only consumed/expired rows, leaving users and requests untouched.

#### Recommendation

A. The tables serve authentication, not history; retaining them forever has no
product value and creates a growing PII store.

#### Verification

A cleanup test inserts expired/consumed rows, runs the sweep, and asserts the
retained counts; `/operations` or the log reports the last cleanup.

#### Links

None yet.

### AUD-2026-12-10-16 — Dataset upload holds multiple full copies

- **Expected invariant.** A bounded upload is processed with bounded memory, or
  the service refuses work it cannot safely hold.
- **Observed.** The default cap is 512 MiB
  (`crates/quantrule-runtime/src/config.rs:43-44`). The data route spools the
  body (`crates/quantrule-data-service/src/routes/datasets.rs:96-117`), then
  `ingest_file` reads the whole spool with `std::fs::read`
  (`crates/quantrule-data-service/src/ingest.rs:144-146`); `ingest` builds a
  `Vec<Candle>`, a canonical `String`, and the `content` bytes
  (`ingest.rs:155-252`). The tolerant path reads the whole file again. There is
  no upload semaphore or aggregate/profile quota; the dataset gate starts after
  ingestion.
- **Impact.** One upload can hold the source, candle vector, canonical text,
  and content simultaneously; concurrent uploads can exhaust memory and OOM the
  data service or host. An authenticated account, or a local process against
  the open loopback profile, can trigger it.
- **Affected contracts/docs.** Upload cap in `docs/architecture/deployment.md`;
  data-service ingestion.
- **Dependencies.** Streaming canonicalization or a bounded ingest worker is an
  implementation change; lowering the cap is a configuration decision.

#### Options

A. Stream the CSV into the candle/canonical writer so the source is not held
   whole, and write the object from the stream. (Recommended)
B. Keep the current parser but add a global upload semaphore and a per-profile
   aggregate quota, and lower the cap to the measured safe value.
C. Move ingestion to a bounded worker process with an explicit queue.

#### Recommendation

A for the long-term path; B is the smallest mitigation if streaming is deferred.

#### Verification

A memory-bound test or benchmark with the maximum upload; a concurrency test
that exceeds the semaphore/quota is refused with a typed error.

#### Links

None yet.

### AUD-2026-12-10-17 — Config scanner follows symlinks

- **Expected invariant.** The repository config scanner reads only regular files
  under the configured root.
- **Observed.** `crates/quantrule-data-service/src/configs/scan.rs:85-90` uses
  `path.is_dir()` and accepts any file named `run.json`; `:102` reads it with
  `std::fs::read_to_string(path)` without `symlink_metadata`, canonicalization,
  or a root check. A symlink under the read-only `config/` mount is followed,
  and a directory symlink can move the walk outside the root; a cycle has no
  visited set.
- **Impact.** A config mount containing a symlink can have the target content
  catalogued as a config body, and a cycle can hang startup. The precondition is
  write access to the config mount or a committed symlink, and no public route
  was found that returns the raw body, so the exposure is bounded.
- **Affected contracts/docs.** Data-service config scan; security input
  boundary.
- **Dependencies.** The mount is repository-controlled and read-only at
  runtime; this is defense in depth.

#### Options

A. Use `symlink_metadata`, reject symlinks, canonicalize, and enforce the root;
   add a visited set for directories. (Recommended)
B. Generate an explicit config manifest at build/startup and read only the
   listed regular files.
C. Document the trusted-mount assumption and keep the current behavior.

#### Recommendation

A. It is local and testable.

#### Verification

A symlink to a file outside the root and a directory symlink cycle are both
refused; a regular `run.json` still scans.

#### Links

None yet.

### AUD-2026-12-10-18 — Simulation review is browser-only

- **Expected invariant.** Both clients reach the same use cases; a client holds
  presentation, not research logic.
- **Observed.** `apps/web/src/lib/simulationReview.ts:193-328` pairs human and
  oracle marks, computes agreement, and derives the review matrix.
  `SimulationReviewPanel.svelte:32-34` calls it directly. The module header
  claims the client does not “pair marks, judge agreement, or derive a rule,”
  which contradicts the implementation. The command contract has no review
  command, so the shell cannot perform the comparison.
- **Impact.** A research comparison is reachable only from the browser, the
  comparison has no server definition, and the shell cannot reproduce what the
  human sees. This is a direct client-parity and thin-client violation.
- **Affected contracts/docs.** `contracts/client-surface.json`;
  `docs/architecture/command-surface.md`; `simulationReview.ts`.
- **Dependencies.** A server use case and a command are required; this is a new
  capability under Requirements & Design, not a browser-only fix.

#### Options

A. Add a server `simulation.review` use case and command, and render its result
   in both clients. (Recommended)
B. Remove the browser review and expose the comparison through the existing
   server `check`/`meta` surface.
C. Document the browser review as a presentation-only exception and add a
   parity waiver.

#### Recommendation

A. The review is a research measurement and belongs on the server.

#### Verification

`simulation review <sim_id>` returns the matrix; the browser renders the same
numbers; a parity test covers both clients.

#### Links

None yet.

### AUD-2026-12-10-19 — False agreement with zero matched pairs

- **Expected invariant.** An “every mark agrees” claim requires at least one
  matched human/oracle pair.
- **Observed.** `SimulationReviewPanel.svelte:204-207` renders the agreement
  sentence whenever `matrix.disagreed.length === 0`.
  `simulationReview.ts:321-327` builds `disagreed` only from `matched`; unmatched
  marks are in `humanOnly`/`oracleOnly`. With one human-only and one oracle-only
  mark, `matched=0`, `disagreed=0`, and the screen claims agreement. The origin
  filter can remove one side entirely.
- **Impact.** A false research-agreement claim can be shown on a screen used to
  judge a hypothesis.
- **Affected contracts/docs.** Simulation review panel and helper.
- **Dependencies.** Fixing the message is independent of AUD-18; a server review
  would also fix it.

#### Options

A. Require `matched.length > 0` and show unmatched counts before any agreement
   sentence. (Recommended)
B. Compute the review server-side over the unfiltered sets and render only the
   server’s counts.
C. Remove the agreement sentence entirely.

#### Recommendation

A immediately; B with AUD-18.

#### Verification

A unit test with one human-only and one oracle-only mark asserts no agreement
message; a matched agreeing pair still shows it.

#### Links

None yet.

### AUD-2026-12-10-20 — Config diff ignores references

- **Expected invariant.** Two configs that differ in any provenance-relevant
  field are not reported equal.
- **Observed.** `apps/web/src/lib/ConfigDiff.svelte:28-35` compares only `run`,
  `data`, `model`, `execution`, `portfolio`, and `strategy`. `ConfigDetail`
  carries `references` (`apps/web/src/lib/types.ts:130-140`), but the diff never
  reads it. There is no `config diff` command.
- **Impact.** Two configs that differ only in referenced packs or artifacts are
  shown as equal; the shell cannot compare them at all.
- **Affected contracts/docs.** Config diff component; command contract.
- **Dependencies.** A server-backed comparison would be a new command; a local
  fix only needs the references field.

#### Options

A. Add a server-backed `config diff` command and compare every field,
   including references. (Recommended)
B. Include `references` in the browser comparison and add a reference-only
   test.
C. Remove the browser diff.

#### Recommendation

A for parity; B is the minimal correctness fix.

#### Verification

Two configs differing only in `references` produce a visible diff row; a
server command returns the same comparison.

#### Links

None yet.

### AUD-2026-12-10-21 — Parity test does not exercise every command

- **Expected invariant.** A test named “exercises every command” invokes every
  command’s declared route.
- **Observed.** `apps/web/src/lib/clientParity.test.ts:836-890` calls about 15
  use cases and asserts only `GENERATED_COMMANDS.length === 98`; it never
  iterates `COMMANDS` or asserts each route. `client_parity.rs:362-518` likewise
  checks a subset plus the 98 count. `contractBinding.test.ts:39-49` only checks
  that component source contains a test id.
- **Impact.** A dead control or an uncalled route can pass the named parity
  test; the claim that the 98-command surface is exercised is not supported.
- **Affected contracts/docs.** Client parity tests; AGENTS section 4.
- **Dependencies.** A table-driven test can reuse the contract and the existing
  fakes.

#### Options

A. Drive the test from `COMMANDS` and assert each command’s declared route is
   called at least once. (Recommended)
B. Add per-command browser tests or a generated parity matrix.
C. Rename the test to “sample commands” and add a separate coverage gate.

#### Recommendation

A. It directly ties the test to the contract.

#### Verification

A command with no invocation fails the test; all 98 pass when wired.

#### Links

None yet.

### AUD-2026-12-10-22 — Strategy event boundary and availability gaps

- **Expected invariant.** The strategy snapshot contains only exact registered
  signal/context identities, and a condition whose event the feed cannot
  publish is refused rather than silently held.
- **Observed.** The staged reader filters with
  `registry::lookup(event_type, subtype, source)`
  (`crates/quantrule-app/src/stages/strategy/bundle.rs:489-495`), which returns
  the first identity for the triple, not the exact event code. The in-memory
  path uses `lookup_key(..., event_code)` and is correct
  (`crates/quantrule-backtest/src/strategy/event_input.rs:209-217`). A
  diagnostic code can therefore enter the public snapshot on a registered
  signal triple. Separately, condition validation accepts any registered
  non-diagnostic code (`crates/quantrule-backtest/src/strategy/event.rs:392-412`),
  while the strategy stage validates only timeframes
  (`crates/quantrule-app/src/stages/strategy/context.rs:57-91`). A v2 bundle
  filters `events.csv` to `active_events`
  (`crates/quantrule-app/src/artifact/model_bundle/bundle.rs:158-164`), and
  session/panel events are produced only by `SpecRun`; a condition on such a
  code parses but never fires.
- **Impact.** The diagnostic exclusion is not enforced at the staged boundary,
  and a valid-looking strategy can silently produce zero trades because its
  event is absent from the feed. The built-in engine rejects a diagnostic code
  by exact identity, so the first subcase is not directly selectable through the
  built-in engine, but the public snapshot and evidence consumers can read it.
- **Affected contracts/docs.** Strategy event registry; model bundle events;
  strategy validation.
- **Dependencies.** A model-feed availability check needs the selected model
  artifact’s active event set; the exact-key filter is local.

#### Options

A. Filter with `lookup_key` and validate every strategy condition against the
   active events of the selected model artifact; refuse a missing event with a
   typed error. (Recommended)
B. Fix the exact-key filter and document that a condition on an absent event is
   a silent hold.
C. Restrict strategies to a fixed event set present in every model feed.

#### Recommendation

A. It restores both the diagnostic boundary and the “no silent no-op” rule.

#### Verification

A diagnostic code on a signal triple is filtered; a condition on an absent
session/panel event is refused; a present event still fires.

#### Links

None yet.

### AUD-2026-12-10-23 — Same-bar bracket can invent a pre-entry stop

- **Expected invariant.** A stop-entry bracket is live only after the intrabar
  trigger, and the engine never records a fill that could not have happened.
- **Observed.** After a two-sided stop entry fills, the engine evaluates the
  protective bracket on the same bar (`crates/quantrule-backtest/src/execution/engine/mod.rs:292-297`).
  The entry-bar branch treats the whole bar’s high/low as bracket-live
  (`crates/quantrule-backtest/src/execution/engine/exit.rs:21-75`). The test
  `the_position_bracket_is_live_when_ohlc_cannot_order_the_entry_bar`
  (`crates/quantrule-backtest/src/execution/bracket_entry_tests.rs:339-357`)
  asserts an entry and a stop on the same bar. The contract says the convention
  “can reject a candidate, but it never invents a fill”
  (`docs/config/2026-11-06/engine-artifacts.md:215-221`).
- **Impact.** A bar whose low occurred before the 105 trigger can record a stop
  at 104, which is not a fill that was live. This systematically biases
  bracket-entry backtests toward losses and makes the contract sentence false.
  It can be Critical for any evidence run that uses stop entries.
- **Affected contracts/docs.** Execution contract; bracket-entry tests;
  signal-mode reference path.
- **Dependencies.** A fix changes execution behavior and requires the Quant
  roles and a deliberate test update.

#### Options

A. Treat a stop entry’s same-bar bracket as ambiguous: refuse the entry or skip
   the bracket for that bar, whichever the contract owner chooses.
   (Recommended)
B. Keep the conservative stop-out and correct the contract to say it can invent
   a protective fill, with a quantified bias and a test.
C. Require intrabar data for stop entries (out of scope under candles-only).

#### Recommendation

A. The current behavior is not the claimed conservative rejection; it records a
fill that may not have occurred.

#### Verification

A stop-entry bar whose low precedes the trigger is either refused or resolved
without a stop; the test is updated to assert the chosen rule.

#### Links

None yet.

### AUD-2026-12-10-24 — Local staged backtest does not check data identity

- **Expected invariant.** A model bundle and the run config name the same data
  identity before a staged backtest writes evidence.
- **Observed.** `crates/quantrule-app/src/stages/backtest_from_model.rs:83-96`
  loads the model bundle and validates only timeframes.
  `crates/quantrule-app/src/stages/backtest.rs:545-555,740-745` writes
  `config.data.data_version` into the strategy metadata and the manifest; there
  is no comparison with `bundle.data_version`. The distributed worker verifies
  its manifest/record at
  `crates/quantrule-backtest-service/src/backtest/worker.rs:120-140`.
- **Impact.** A bundle from dataset A can be backtested under a config naming
  dataset B; the stage provenance and the run manifest then disagree, and local
  evidence can be mislabelled.
- **Affected contracts/docs.** Local staged backtest; run provenance.
- **Dependencies.** The data-identity fields already exist in the bundle and
  config; this is a validation addition.

#### Options

A. Compare the bundle data version/digest with the config before the first
   stage and refuse a mismatch. (Recommended)
B. Require the caller to pass the expected data identity and verify it at the
   worker/stage boundary.
C. Mark the local path as non-evidence and remove its provenance claim.

#### Recommendation

A.

#### Verification

A bundle/config mismatch returns a typed error before any artifact is written;
a matching pair still runs.

#### Links

None yet.

### AUD-2026-12-10-25 — Residual client parity divergences

- **Expected invariant.** The two clients return the same result shape and
  enforce the same contract for one use case.
- **Observed.** The browser maps `run.lineage_not_found` and
  `simulation.check_absent` to empty states (`apps/web/src/lib/lineage.ts:13-20`;
  `simulationRun.svelte.ts:212-229`) while the shell propagates the refusal.
  `history archive/erase --dry-run --json` returns only `{"dry_run":true}`
  (`crates/quantrule-shell/src/command/dispatch/history.rs:110-116,167-173`)
  rather than the declared `HistoryActionResult`. The browser requires a
  decision note (`SimulationDecisionPanel.svelte:58-73`) while the contract
  makes it optional. The browser omits run comparison identities/statuses,
  email id/send time, and session creation time (`RunCompare.svelte:136-169`;
  `ReportEmailAction.svelte:46-51`; `AccountPanel.svelte:368-423`). The chart
  download hardcodes `origin=all` (`SimulationChart.svelte:211-219`).
- **Impact.** The same use case produces different shapes, required inputs, or
  visible fields across clients; scripts and humans can disagree about absent
  records and previews.
- **Affected contracts/docs.** Client contract; shell/browser renderers.
- **Dependencies.** Each divergence is local and independently testable.

#### Options

A. Align each behavior with the contract and add a cross-client test.
   (Recommended)
B. Document each as an intentional client difference with a waiver.
C. Remove the divergent browser feature or the shell flag.

#### Recommendation

A; the cases are small and the contract already states the intended shape.

#### Verification

A contract test for each case: same absent-record result, same dry-run shape,
same optional note, same fields, same origin values.

#### Links

None yet.

### AUD-2026-12-10-26 — Residual evaluation and provenance gaps

- **Expected invariant.** The benchmark uses its documented sizing, the CSV
  derives states from one authority, and provenance identity is SHA-256.
- **Observed.** `crates/quantrule-backtest/src/benchmark/mod.rs:367` uses
  `equity.min(config.initial_cash).max(0.0)`; the analytics contract says
  fixed-notional sizing (`docs/config/2026-11-09/analytics-benchmarks.md:39`).
  `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs:65-68` writes
  `ema_stack`, `rsi_zone`, `macd_state`, and `macd_histogram_state` from local
  helpers (`:624-650`) instead of `TimeframeModel::states_at`
  (`crates/quantrule-model/src/timeframe.rs:437-449`). Panel provenance uses
  FNV-1a (`crates/quantrule-app/src/artifact/model_bundle/provenance.rs:200-212`),
  while the data identity rule is SHA-256.
- **Impact.** The random null is not the documented fixed-notional null, the
  strategy CSV can silently drift from the model’s state mapping, and panel
  provenance has a weaker collision bound than the contract. These are
  evaluation/provenance issues, not signal-path arithmetic.
- **Affected contracts/docs.** Benchmark contract; model bundle artifacts;
  provenance.
- **Dependencies.** The model state accessor already exists; the benchmark and
  provenance changes are local.

#### Options

A. Use fixed notional in the benchmark, derive the four CSV columns from
   `states_at`, and SHA-256 the panel source identity. (Recommended)
B. Keep the current values and correct the contract/comment where the
   difference is intentional.
C. Remove the affected fields from the artifact.

#### Recommendation

A. One authority per value is the project rule.

#### Verification

A benchmark test with a losing path keeps notional at the initial cash; a CSV
golden compares the four columns to `states_at`; a panel provenance test
matches SHA-256.

#### Links

None yet.

## Verification evidence

| ID | Command | Scope | Observed | Status |
|---|---|---|---|---|
| V-01 | `./tools/gate.sh` | Full workspace gate | `cargo fmt`, `clippy --all-targets -D warnings`, `cargo test --workspace --no-fail-fast`, rustdoc, and `qr-governance check --all` passed; 4,050 tests passed, 0 failed, 53 ignored | Pass |
| V-02 | `cd apps/web && bun run check && bun test && bun run build` | Browser unit/type/build | 0 type errors, 303 tests passed, 0 failed; production build completed | Pass |
| V-03 | `cd apps/web && bun run e2e` | Browser end-to-end | 171 passed, 1 skipped | Pass |
| V-04 | `./tools/test_tiers.sh parity` | Port parity | `governance check ok` | Pass |
| V-05 | `./tools/test_tiers.sh composed` | Real Compose stack | Gateway healthy, product 1.9.7, queue isolation, quorum/DLQ, v4 and v5 run parity; canonical digests `7b52e4c9…` and `f018e7df…` | Pass |
| V-06 | `make compose-check` | Compose descriptors | `compose config ok` | Pass |
| V-07 | `cargo audit` | Rust dependencies | 0 vulnerabilities | Pass |
| V-08 | `cd apps/web && bun audit --json` | Browser dependencies | 0 advisories | Pass |
| V-09 | `cargo run -q -p quantrule-shell -- run fetch <run> /tmp/…` and `verify <run>` | Artifact streaming and digest | 29 artifacts downloaded and hash-verified; digest matched `sha256:f018e7df…` | Pass |
| V-10 | `cargo run -q -p quantrule-shell -- inspect events sha256:4dae… --timeframe 1h` | Live model evidence | 411 code-110 events over 730 bars; 730 code-83 events over 730 bars, 346 with zero gap | Finding evidence |
| V-11 | `multi-host` and `ha` tiers | Opt-in lab | Not run; no host/lab was provisioned for this pass | Unverified |
| V-12 | `cargo run -q -p quantrule-shell -- version` against the running v1.9.7 stack | Contract handshake | `client.contract_mismatch`: the stack is the v1.9.7 release image, HEAD carries unreleased contract changes; the check correctly refused | Expected limitation |
| V-13 | `grep -nE '^(secrets|pki)' .dockerignore` and `make -n up` | Docker build context | No exclusion; `secrets` and `pki` are created before `docker compose build` with `context: .` | Finding evidence |
| V-14 | `grep -R 'DELETE FROM gateway' crates/quantrule-gateway/src` | Auth retention | No runtime delete for login requests, login tokens, sessions, or users | Finding evidence |
| V-15 | `cargo test -p quantrule-backtest --lib the_position_bracket_is_live_when_ohlc_cannot_order_the_entry_bar` | Same-bar bracket | The locked test passes and asserts both an entry and a stop fill on one bar | Finding evidence |
| V-16 | Temporary read-only probe at `/tmp/opencode/audit-probe` | Staged event boundary | `snapshot event codes: [8, 97]`; condition code 135 parses and returns `Hold` on a feed without the event | Finding evidence |
| V-17 | `bun run check && bun test && bun run build` in `apps/web` (main worktree) | Browser parity suite | 303 tests pass, including the named parity test; the named test is weaker than its title, as recorded | Finding evidence |

## Observations

- The live stack is the v1.9.7 release image (`local/quantrule-platform:1.9.7`,
  image id `sha256:4a1a9598…`), built from the release tag, not from HEAD
  `79a51121`. The full gate and web/parity checks cover HEAD; the composed tier
  and live counts cover the release image. This is a limitation of the
  reproduction, not a finding.
- `level.test` (signal role) fired on 724 of 730 hourly bars in the same 30-day
  series (99.2%). This is not a code or contract violation by itself, but it is
  a model-selectivity observation for the Quant workflow before the event is
  used as a standalone vote.
- The 53 ignored Rust tests are opt-in database/queue/golden-regeneration tests
  with explicit reasons; one browser e2e test is skipped. No test was weakened
  to obtain the gate result.
- `cargo audit` and `bun audit` report no known vulnerabilities in the current
  lockfiles. This is a dependency result, not a full supply-chain attestation.
- The shell’s `version` handshake correctly detects a gateway built from a
  different client contract; no stale contract was silently accepted.
- The unauthenticated `/ready` endpoint reports service names and the image
  digest, and on failure copies an upstream detail string. The security
  contract says it is network-gated; this is recorded here as a residual
  information-disclosure observation, not a separate scored finding.
- AUD-2026-12-10-23 is the highest-risk execution finding: it can silently bias
  bracket-entry backtests even though no Critical finding was confirmed.
- The 17 Major findings are not all on the same path: the model/strategy and
  execution findings affect research results; the security findings affect the
  gateway and build boundary; the documentation and client findings affect
  evidence and usability.

## Limitations and unexamined areas

- This audit did not run the multi-host or HA lab tiers; they require a
  provisioned lab and are opt-in. No production, Real HA, or second-machine
  claim is made.
- No full-year coupled run or performance benchmark was executed; the composed
  tier uses the fixture run set and the existing stack.
- The audit is read-only with respect to code, tests, and issues. It records
  findings only; the Remediation Plan and the fix issues are the Planner’s stage.
- The model, strategy, and execution findings change behavior. Any fix requires
  the Quant Researcher, Quant Developer, and Quant Validator; this audit does
  not select the final formula or waive a model or execution contract.
- No prior audit findings were used. The audit deliberately excludes the
  existing audit and refactor documents.

## Next stage

The remediation plan is approved and `In Progress`. The findings are `Planned`;
the work packages execute under their own PR gates. The Improvement Verifier
moves each finding to `Verified` only after the merged fix and its regression
guard are checked.
