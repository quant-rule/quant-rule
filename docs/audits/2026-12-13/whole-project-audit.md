# Whole-Project Audit — 2026-12-13

- Date: 2026-12-13 (UTC)
- Baseline: commit `75e7bfee` on `main`; `git status --short --branch` reported a clean tree
- Status: Published
- Remediation plan: [`whole-project-audit-remediation.md`](../../execution-plans/2026-12-13/whole-project-audit-remediation.md) (Approved)
- Model plan: [`whole-project-audit-model-remediation.md`](../../execution-plans/2026-12-13/whole-project-audit-model-remediation.md) (Approved)
- Scope: program defects, contract drift, test gaps, documentation defects, and workflow defects across the current tree
- Method: read-only inspection and reproducible commands; no code, test, issue, or pull-request change was made
- Prior audits: no prior audit finding was adopted without independent reproduction; every finding below was derived from the current tree
- Claim type: Behaviour Claim

## 1. Summary

The fast gate is green on the baseline: formatting, clippy, the full workspace test
suite, rustdoc, the governance checkers, and the browser type check and unit suite
all pass. The confirmed defects are therefore contract, evidence, and status-surface
drift, not a red build.

There are **5 Major** findings, **13 Minor** findings, and **1 Info** observation:

- a model-artifact schema bump that was not propagated to the qualification
  reader, the strategy source record, and the current artifact contract;
- seeded pre-reset baselines that the current improvement registry and status
  index deny;
- registry construct-test claims for events the cited test cannot emit;
- a `help` command that cannot display nine three-word commands and whose
  `--json` shape contradicts the contract;
- a `history` JSON shape that differs between the contract, the shell, and the
  browser;
- stale model counts, simulation status docs, status/version surfaces, and
  workflow/record maps;
- several model edge cases and one public-doc mismatch;
- contract request bodies that omit required fields;
- browser option/default, label, and usage drift;
- incomplete client-parity enforcement;
- a model-service staging directory that is not private;
- a doc-length cap boundary mismatch.

The highest-risk findings are the baseline contradiction and the `help`/`history`
contract divergences because they affect current commands and the agent interface.

## 2. Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-13-01 | Major | model / app / docs | The model provenance/result schema bump to v2/v5 was not propagated to the qualification reader, the strategy source record, or the artifact contract | `crates/quantrule-app/src/artifact/render_report/provenance.rs:49` writes `quantrule.provenance/v2`; `crates/quantrule-app/src/artifact/render_report/json.rs:64` writes `quantrule.model-result/v5`; `crates/quantrule-app/src/stages/qualification/evidence.rs:27` expects `model-result/v4` and `:261-270` rejects anything else; `crates/quantrule-app/src/stages/strategy/artifacts.rs:177` records the model source schema as `provenance/v1`; `docs/config/2026-11-06/engine-artifacts.md:81,127,136,504` still says v1/v4 and `docs/config/README.md:41` calls that document Current | `AppService::qualify` refuses a current backtest bundle's model criterion because `model/result.json` is v5; a promoted v5 run that writes only `model/provenance.json` also has no `model/result.json` to read; strategy provenance misstates its source schema; the current artifact contract is wrong | A: update every consumer/producer to v2/v5 and add a qualification fixture; B: accept both v4/v5 and v1/v2 for legacy while writing current; C: revert the writer to v4/v1 | A, with B for legacy bundles | A qualification test over a current v5 bundle succeeds; a strategy-provenance test asserts the nested model schema is v2; `cargo test`; `qr-governance check --all` | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1665](https://github.com/quant-rule/quant-rule/issues/1665), [PR #1666](https://github.com/quant-rule/quant-rule/pull/1666) |
| AUD-2026-12-13-02 | Major | evidence / docs / workflow | Seeded pre-reset model baselines contradict the current improvement registry and status index | `docs/improvement/README.md:36` and `docs/improvement/baselines.md:4,13-15` say no current model baseline; `docs/architecture/README.md:47` says no accepted model baseline; `docs/workflows/run-contract.md:260-263` says the evidence service seeds three accepted historical model baselines; `crates/quantrule-evidence-service/migrations/0016_research_ledger.sql:135-154` inserts them; `crates/quantrule-evidence-service/tests/research_baselines.rs:68` asserts `baseline show model` returns `MODEL-2026-11-04-10..11`; `crates/quantrule-evidence-service/src/routes/research/mod.rs:232-244` returns an unsuperseded row | A current command reports an accepted model baseline that the current registry says was purged; the strategy tier gate can be falsely satisfied by pre-reset evidence; `invalidation list` similarly returns seeded historical tombstones that `docs/improvement/INVALIDATIONS.md` says are only in Git history | A: add a forward migration and human decision that supersede/retire the seeded rows; B: mark the rows historical and filter `baseline show`/`list` to the current model edition; C: update the docs to declare the seeded rows current | B, with A for the append-only correction | A fresh stack's `baseline show model` returns not-found or only a current accepted row; a test proves the seeded rows are not current; docs agree; `cargo test` | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1667](https://github.com/quant-rule/quant-rule/issues/1667), [PR #1668](https://github.com/quant-rule/quant-rule/pull/1668) |
| AUD-2026-12-13-03 | Major | model / registry / test | The validation manifest claims construct tests for extended events that the cited test cannot emit | `docs/registry/validation.json:1024` (`level.gap_test`), `:1034` (`level.keltner_test`), `:1624` (`signal.macd_line_signal_cross`), and `:1760` (`signal.pattern_engulfing`) cite `level_events_golden::the_level_events_match_the_golden_fixture`, `signal_events_golden::the_signal_events_match_the_golden_fixture`, or `event_validation::extended_and_session_events_match_their_fixtures`; the level test runs `LevelEventSeries` only (`crates/quantrule-model/tests/level_events_golden.rs:12-15,125`) and cannot emit source 39/event 83; the signal test runs `SignalEventSeries` with `MacdSeries::empty` (`crates/quantrule-model/tests/signal_events_golden.rs:119-124`) and cannot emit MACD events; the extended fixture has no event-code 110 row; correct row tests exist at `crates/quantrule-model/tests/per_row_extended_session_events.rs:485,578` and `crates/quantrule-model/tests/per_row_base_events.rs:670` | The registry reports `construct_status: covered` for active events whose cited test cannot emit them; a regression in those events would pass the claimed evidence; `qr-governance check --checker validation` only resolves function names | A: cite the correct row tests for every extended event and add a reachability check; B: add a construct test that emits each event; C: downgrade the construct status to partial | A + B | A validation test proves each cited construct test emits the event it claims; a negative checker catches an unreachable citation; `qr-governance check --all` | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1669](https://github.com/quant-rule/quant-rule/issues/1669), [PR #1670](https://github.com/quant-rule/quant-rule/pull/1670) |
| AUD-2026-12-13-04 | Major | shell / contract | `help` cannot display nine three-word commands and its `--json` shape contradicts the contract | `crates/quantrule-shell/src/command/parse/mod.rs:587` rejects more than two arguments after `help`; the three-word commands are `stage run model`, `stage run strategy`, `stage run portfolio`, `simulation check show`, `auth session list`, `auth session revoke`, `auth token create`, `auth token list`, and `auth token revoke`; `crates/quantrule-shell/src/output/layout.rs:141` prints `help {name}` in the footer; `cargo run -q -p quantrule-shell -- help stage run model` exits 1 while `help "stage run model"` succeeds; contract `help` declares `response_kind: array`, `view: CommandHelp` (`contracts/client-surface.json:5767-5769`), but `--json help all` is an object and its elements omit `notes` (`crates/quantrule-shell/src/command/help.rs:62-104`) | The documented help interface fails for nine commands; the footer prints a command that fails; an agent parsing the contract gets the wrong top-level type and incomplete `CommandHelp` elements; shell/browser help parity is broken | A: let `help` join up to the maximum command word count, add an exhaustive test over every contract name, and make the JSON envelope match the contract; B: require a quoted command name and update the footer/docs; C: generate help parsing from the contract | A + C | `help` succeeds for all 101 contract names without quoting; `--json help all` and `--json help <command>` match a declared view; a test walks every contract name | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1671](https://github.com/quant-rule/quant-rule/issues/1671), [PR #1672](https://github.com/quant-rule/quant-rule/pull/1672) |
| AUD-2026-12-13-05 | Major | shell / browser / contract | `history` JSON output does not match `HistoryRow`, and shell and browser return different shapes | Contract `history list` is an array of `HistoryRow` (`contracts/client-surface.json:5105`, view fields at `:14190-14225`); the shell emits raw `RunSummary`, `StageRunSummary`, `ImprovementRunSummary`, `SimulationSummary`, and `DatasetSummary` (`crates/quantrule-shell/src/command/dispatch/history.rs:35-90`); archive/erase emit raw summaries or receipts (`:120-225`); the browser normalizes to `HistoryEntry` with an extra `allowed_actions` (`apps/web/src/lib/history.ts:21-31`) | An agent parsing `--json` gets a type the contract never declares; the same command returns different row shapes in the two clients; `HistoryRow` is never emitted by the shell | A: normalize raw rows/receipts to `HistoryRow` and `HistoryActionResult` in the shell and add a view parity test; B: change the contract to the raw union and update the browser; C: add a union view and require a discriminant | A | Shell `--json` matches the declared view for every kind and both actions; a cross-client test compares the normalized rows | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1671](https://github.com/quant-rule/quant-rule/issues/1671), [PR #1672](https://github.com/quant-rule/quant-rule/pull/1672) |
| AUD-2026-12-13-06 | Minor | docs / registry | Current docs overstate active events, validation claims, parameters, and the signal-subtype range | `docs/architecture/README.md:47` (158 active events, 210 claims); `docs/model/README.md:16-17` (158 rows, 158 active events, 210 claims, 109 parameters); `docs/model/2026-12-12/price-core.md:149` (210 claims); `docs/registry/README.md:4` (109 parameters) and `:112` (signal subtypes 1–24); `docs/model/2026-11-06/indicator-verification.md:79` (158 events). Registry: 52 indicators, 154 active events (158 total, 4 retired), 114 parameters, 206 validation claims, 154 event rows, 25 signal subtypes | A reader trusts an overstated model surface; the docs disagree with the registry that is the stated source of truth | A: generate the counts from the registry or add a governance checker; B: correct the literals; C: remove counts from prose and link the registry | A + B | `jq` counts match each document; `qr-governance check --all`; no stale count remains | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1673](https://github.com/quant-rule/quant-rule/issues/1673), [PR #1674](https://github.com/quant-rule/quant-rule/pull/1674) |
| AUD-2026-12-13-07 | Minor | simulation / docs | Simulation create and status documentation contradicts the API | `docs/manual/18-simulation.md:30` says create returns `status: marking`; the route returns only `Ack { sim_id }` (`crates/quantrule-simulation-service/src/routes/runs.rs:268`); `docs/manual/18-simulation.md:52` says status is `marking` or `decided`; the API enum has `draft`, `marking`, `reviewed`, `checked`, `decided` (`crates/quantrule-api/src/simulation.rs:34-45`); `docs/workflows/recordkeeping.md:29` names `created, windows, marked, checked, decided` | A user or agent expects a create status the server never returns and a status field that omits three real states; the normative record map names nonexistent states | A: correct the manual and record map; B: generate the status table from the enum; C: change create to return the status | A + B | `simulation create` output matches the manual; the documented status set equals the enum; `qr-governance check --all` | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1673](https://github.com/quant-rule/quant-rule/issues/1673), [PR #1674](https://github.com/quant-rule/quant-rule/pull/1674) |
| AUD-2026-12-13-08 | Minor | security / model-service | The model-service config staging directory is documented private but is not private or symlink-safe | `crates/quantrule-model-service/src/model/config.rs:47` says "private directory"; `:75-83` uses `create_dir_all` and `fs::write` on `temp_dir/quantrule-model-<pid>-<counter>` with default modes; the shared helper `crates/quantrule-runtime/src/temp.rs:18-53` uses `create_dir` with mode 0700 and `private_file` with 0600 and refuses an existing path; `crates/quantrule-model-service/src/bundle.rs:345` already uses that helper | On a shared host, a local user can pre-create a symlink at the predictable path and redirect writes, or read config bodies; this contradicts the documented "private" claim and the hardening used by the other staging paths. The host is trusted today, so the impact is defense in depth | A: use `private_directory` plus `private_file` and write each file with `create_new`; B: add a local private staging helper; C: document host trust and accept | A | A test pre-creates a symlink at the staging path and `load_run_config` refuses; the directory is 0700 and files are 0600 | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1663](https://github.com/quant-rule/quant-rule/issues/1663), [PR #1664](https://github.com/quant-rule/quant-rule/pull/1664) |
| AUD-2026-12-13-09 | Minor | docs / status | Current status surfaces name stale releases, product versions, chapter counts, command counts, and a withdrawn version | `docs/releases/README.md:200` says the current release section is `1.9.7`, while `:104` and `CHANGELOG.md:92` name `2.0.7`; `docs/config/README.md:35` says Product 2.0.4 while `Cargo.toml:26` and `apps/web/package.json:4` are 2.0.7; `docs/architecture/README.md:46` says 19 chapters while `:60` and `docs/manual/README.md:4` say 22; `docs/config/2026-11-22/research-artifact-packs.md:325` says 98 commands while `contracts/client-surface.json` has 101; `docs/config/2026-11-22/deploy-v3.md:134`, `docs/config/2026-11-23/ingress.md:45,61,72,85`, `docs/config/2026-11-23/minio-cluster.md:203`, and `docs/config/2026-11-23/internal-tls.md:234` cite `v1.5.10`, which `docs/adr/2026-11-24/1120-image-distribution.md:61` says was never released and `git tag --list v1.5.10` confirms is absent | Operators and readers trust old status/version claims; a current config contract understates the client surface and cites a nonexistent release | A: correct the literals; B: generate the status and version bullets from one source; C: add a checker for these status surfaces | A + B | `grep` and `jq` show one value per claim; `git tag --list v1.5.10` is empty or the reference is removed | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1673](https://github.com/quant-rule/quant-rule/issues/1673), [PR #1674](https://github.com/quant-rule/quant-rule/pull/1674) |
| AUD-2026-12-13-10 | Minor | workflow / recordkeeping | Workflow and record status vocabularies disagree, the status-owner statement conflicts, and AGENTS omits two current workflows | `docs/workflows/README.md:189` lists release statuses `Planned, Ready, Released, Rolled back, Superseded`; `docs/workflows/recordkeeping.md:34` lists `Prepared, Tagged, Released, Withdrawn, Rolled back, Superseded`, and the published notes use `Prepared`, `Tagged`, `Released`, `Withdrawn`, `Superseded`; `docs/workflows/README.md:20-21,138-139` says `docs/README.md` is the status index, while `docs/README.md:36-41` and `docs/architecture/README.md:38` say the architecture index is the single status index; `AGENTS.md:202` omits `simulation-research.md` and `execution-plan.md`, both Current in `docs/workflows/README.md:60,66` | The workflow index and the recordkeeping contract give different status vocabularies; status ownership is ambiguous; an agent reading AGENTS will not discover two current workflows | A: correct the workflow index, the record map, and the AGENTS list; B: generate both from one source; C: add a checker for the workflow index and AGENTS list | A + B | The workflow index, record map, and published notes use one status set; `AGENTS.md` lists every Current workflow; `qr-governance check --all` | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1673](https://github.com/quant-rule/quant-rule/issues/1673), [PR #1674](https://github.com/quant-rule/quant-rule/pull/1674) |
| AUD-2026-12-13-11 | Minor | model / contract | `signal.momentum_slope_flip` publishes the previous slope as its reference value, while the model contract says `0.0` | `docs/model/2026-12-12/price-core.md:57` says primary/reference is `slope[t]` / `0.0`; `crates/quantrule-model/src/events/extended/families/momentum.rs:76-77` publishes `Some(previous)`; `crates/quantrule-model/src/events/extended/families.rs:380-388` asserts reference `0.1`; `crates/quantrule-model/tests/fixtures/family_events_golden.csv:6` locks `0.1` | A published signal-event field disagrees with the model contract; a consumer following the contract misreads the reference value; the test and fixture lock the drift | A: make the code emit `0.0` and regenerate the test/fixture; B: change the contract to the previous slope and record the model change; C: mark the reference unavailable if neither value is intended | A after the human confirms the contract, with the required Quant Validator record | A test asserts the contract reference; the fixture matches; a causality/determinism test still passes; `cargo test` | Fixed | [Model plan](../../execution-plans/2026-12-13/whole-project-audit-model-remediation.md), [Issue #1676](https://github.com/quant-rule/quant-rule/issues/1676), [PR #1677](https://github.com/quant-rule/quant-rule/pull/1677) |
| AUD-2026-12-13-12 | Minor | model / edge cases | Four extended-model edge cases disagree with the registry or the measured-zero rules | (a) `crates/quantrule-model/src/readings/extended/participation.rs:42-47` skips `RV50` and `VO` when the fast mean is zero, although a zero current volume against a positive slow/long baseline is a valid zero (`docs/registry/indicators.json:114`; `crates/quantrule-model/src/readings/rvol.rs:48-73`); (b) `crates/quantrule-model/src/events/extended.rs:222` and `crates/quantrule-model/src/events/extended/levels.rs:19` filter ATR `> 0.0`, while the base level detector treats zero ATR as measured (`crates/quantrule-model/src/events/level.rs:676-685`); (c) `crates/quantrule-model/src/events/extended/levels.rs:191-193` requires `gap.abs() > 0.0`, while `level.gap_test`'s registry formula is `abs(gap_atr)<=0.2` and the test `a_flat_open_is_not_a_gap_test` asserts a zero gap is not a gap test; (d) `crates/quantrule-model/src/timeframe.rs:115,121-123,129-135` maps every null RSI/ADX/DI to `InsufficientBars`, although a flat window after sufficient history is a zero denominator (`rsi.rs:78-80`, `adx.rs:91-93`, `kernel.rs:36-40`) | Valid context readings and events disappear on legal flat/zero-volume/zero-ATR inputs; a client cannot distinguish a history shortage from a zero denominator | A: fix each path and add a boundary test; B: narrow the registry/docs where the implementation is intentional; C: split the four fixes into separate issues | A + C | One exact test per sub-item: mixed zero volume publishes `RV50=0` and `VO=-1`; a flat series emits the extended level test at zero ATR; the zero gap either emits or the registry says `>0`; the flat RSI/ADX/DI reason is `InvalidDenominator` | Fixed | [Model plan](../../execution-plans/2026-12-13/whole-project-audit-model-remediation.md), [Issue #1678](https://github.com/quant-rule/quant-rule/issues/1678), [PR #1679](https://github.com/quant-rule/quant-rule/pull/1679) |
| AUD-2026-12-13-13 | Minor | model / spec | A v2 model spec accepts empty or duplicate condition IDs | `crates/quantrule-model/src/spec.rs:50-53` says a condition ID is unique; v1 enforces non-empty and duplicate IDs at `:351-358`; `crates/quantrule-model/src/spec/v2.rs:389-397` only checks the condition count and expressions; `SpecV2Error` has no ID-related variant | A v2 spec with duplicate or empty IDs is accepted and produces ambiguous `SpecEvaluation.conditions` | A: validate non-empty and unique IDs in v2, mirroring v1; B: generate a shared condition-ID validator; C: document IDs as labels only | A or B | A v2 spec with an empty or duplicate ID is refused with a stable error; v1 behavior is unchanged | Fixed | [Model plan](../../execution-plans/2026-12-13/whole-project-audit-model-remediation.md), [Issue #1680](https://github.com/quant-rule/quant-rule/issues/1680), [PR #1681](https://github.com/quant-rule/quant-rule/pull/1681) |
| AUD-2026-12-13-14 | Minor | model / rustdoc | Public model API docs misdescribe the event batch and the structure scale | `crates/quantrule-model/src/timeframe.rs:590-594` calls `events()` "The full event batch", but it returns only core events; extended events are separate (`:596-603`) and the merged view is `all_events()` (`:605-614`); `crates/quantrule-model/src/timeframe.rs:188-190` and `crates/quantrule-model/src/report/flat.rs:134-136` call `structure_state` "confirmed major structure", but `MarketStateConfig::new(PivotScale::Minor)` changes it (`crates/quantrule-model/tests/structure_scale.rs:76-111`) | A consumer reading `events()` omits extended events; a consumer treats the structure state as major-only when it follows the configured scale | A: correct the rustdoc to say "core event batch" and "configured structure scale"; B: rename the methods/fields; C: add a doc test | A | Rustdoc matches behavior; `cargo test`; `cargo doc` | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1673](https://github.com/quant-rule/quant-rule/issues/1673), [PR #1674](https://github.com/quant-rule/quant-rule/pull/1674) |
| AUD-2026-12-13-15 | Minor | contract / clients | Two command request bodies omit fields the server requires | `auth verify` declares only `code` in `contracts/client-surface.json:7600-7604`, while the shell and browser send `token`, `code`, `email`, and `client` (`crates/quantrule-shell/src/command/auth_commands.rs:98-103`; `apps/web/src/lib/auth.svelte.ts:84-89`), and the gateway rejects a code without `email` (`crates/quantrule-gateway/src/auth/routes.rs:238-243`); `config upload` declares only `name` (`contracts/client-surface.json:608-613`), while `UploadConfigRequest` requires `files` (`crates/quantrule-api/src/catalog.rs:401-405`) and both clients send it | A client implemented from the contract cannot complete CLI sign-in or upload a config bundle; the contract notes and body contradict each other | A: add the required/optional fields to the contract `ops.body` and `local`; B: make the server fields optional where the contract omits them; C: generate the request schema from the API type | A or C | A contract-generated request is accepted by the server; both clients still pass; `qr-governance check --all` | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1671](https://github.com/quant-rule/quant-rule/issues/1671), [PR #1672](https://github.com/quant-rule/quant-rule/pull/1672) |
| AUD-2026-12-13-16 | Minor | browser / parity | The browser applies different option defaults and offers fewer enum values than the contract and shell | `run trades` contract default is `100` and max `1000` (`contracts/client-surface.json:1299`), while the browser defaults to 25 and caps at 250 (`apps/web/src/lib/RunTrades.svelte:10-11,65`); `run analysis --section` declares `robustness` (`contracts/client-surface.json:993`), but the browser section list omits it (`apps/web/src/lib/RunAnalysisPanel.svelte:16-26`); `research create --analytics` has no contract default (`contracts/client-surface.json:2871`), but the browser initializes it to `true` while the shell sends `None` (`crates/quantrule-shell/src/command/parse/parse_research.rs:37-53`; `apps/web/src/lib/ResearchPanel.svelte:89-93`) | The browser silently applies different defaults and cannot select a contract value; the same command produces different requests in the two clients | A: read the defaults and enum values from the generated contract; B: correct each component and add a value-level parity test; C: declare browser-only bounds in the contract | A + B | A parity test compares every option default, min, max, and enum value in both clients; `run trades`, `run analysis`, and `research create` agree | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1671](https://github.com/quant-rule/quant-rule/issues/1671), [PR #1672](https://github.com/quant-rule/quant-rule/pull/1672) |
| AUD-2026-12-13-17 | Minor | governance / client parity | Client-parity enforcement checks subsets and misses real route and command coverage | `crates/quantrule-governance/src/checks/browser_routes.rs:176-181` accepts only backtick template literals, so double-quoted `call("...")` routes are skipped; `crates/quantrule-governance/src/checks/client_parity.rs:17,47-49` validates only the legacy `tests/fixtures/client-parity/surface.json`; `crates/quantrule-shell/src/command/parse/tests.rs:390-418` covers only the 36 commands with options; `auth whoami` reads `GET /auth/status` and `simulation chart` reads the series endpoint, neither declared in the contract (`crates/quantrule-shell/src/command/auth_commands.rs:188-194`; `crates/quantrule-shell/src/command/dispatch/simulation.rs:159-164`) | An uncontracted browser route, a wrong HTTP method, an undeclared shell read, or a contract command with no parser arm can pass the gate; the current `help` bug is a concrete untested shell path | A: scan all `call`/`fetch` forms, compare method and path, walk every contract command through `parse`, and declare every shell read; B: add a generated request/response conformance harness; C: keep the subset checks and record the gap | A + B | Negative tests prove a double-quoted route, a wrong method, and an empty-option command fail; every contract command parses; every shell read is declared | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1671](https://github.com/quant-rule/quant-rule/issues/1671), [PR #1672](https://github.com/quant-rule/quant-rule/pull/1672) |
| AUD-2026-12-13-18 | Minor | browser / docs / design | Browser metric labels and family usage strings are hand-maintained and disagree with the generated contract | Contract metric labels say `total_return` → `Net return` and `max_drawdown_duration_bars` → `Max drawdown duration (bars)` (`contracts/client-surface.json:18565,18763`), while the browser uses `Total return` (`apps/web/src/lib/RunReport.svelte:32`, `RunsPanel.svelte:143`, `PortfolioStagePanel.svelte:237`) and `Max drawdown bars` (`PortfolioStagePanel.svelte:247`); family usage strings omit implemented leaves (`crates/quantrule-shell/src/command/parse/run.rs:10`, `parse_research.rs:13`, `simulation.rs:10`, `parse/mod.rs:414`); `docs/architecture/command-surface.md:64-66` says an implemented command has a `CommandHelp` entry in `crates/quantrule-shell/src/command/help.rs`, but the registry is generated in `generated.rs` and a test forbids a table in `help.rs` | The same metric has different names in one client; users see incomplete usage; the documented definition of Implemented points at a file that no longer owns the registry | A: use the generated `metricDoc` labels in every screen and generate family usage; B: correct the usage strings and the command-surface definition; C: add a design-conformance checker for labels and usage | A + B | A browser test asserts one label per metric; a shell test prints every implemented leaf in family usage; the command-surface definition names the generated table | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1671](https://github.com/quant-rule/quant-rule/issues/1671), [PR #1672](https://github.com/quant-rule/quant-rule/pull/1672) |
| AUD-2026-12-13-19 | Info | governance / docs | The written doc-length caps say "under" but the checker accepts the boundary | `AGENTS.md:189` says a living architecture document stays under 170 lines, an ADR under 110, and a tutorial under 200; `crates/quantrule-governance/src/checks/doc_length.rs:16-18,86` rejects only `lines > cap`; eleven architecture documents are exactly 170 lines, `docs/tutorials/2026-11-14/shell-http.md` is 200, and four ADRs are 110 | The stated rule and the enforced rule differ at the boundary; the checker can pass a document that does not satisfy the written "under" cap | A: change the checker to reject `lines >= cap`; B: change the wording to "at most"; C: accept the boundary as intended | B | `wc -l` and `qr-governance check --checker doc-length` agree with the stated rule | Fixed | [Plan](../../execution-plans/2026-12-13/whole-project-audit-remediation.md), [Issue #1673](https://github.com/quant-rule/quant-rule/issues/1673), [PR #1674](https://github.com/quant-rule/quant-rule/pull/1674) |

## 3. Finding detail

### AUD-2026-12-13-01 — Model-artifact schema bump is only half propagated

- Expected invariant: the model bundle writes one provenance schema and one model-result schema; every consumer and the current artifact contract name the same versions.
- Observed: the writer emits `quantrule.provenance/v2` and `quantrule.model-result/v5`; the qualification reader still expects `model-result/v4`; the strategy source record still says `provenance/v1`; `docs/config/2026-11-06/engine-artifacts.md` still says v1/v4 and is marked Current.
- Root cause: the 2026-12-12 identity/schema change updated the writers but not the qualification reader, the nested strategy source record, or the artifact contract.
- Impact: `AppService::qualify` cannot evaluate a current bundle's model criterion; the documented qualification path is broken. No shell command reaches `qualify` today, so the defect is latent at the client boundary but real at the application-service and contract boundary. A promoted v5 run that writes only `model/provenance.json` also fails the qualification reader's required `model/result.json`.
- Affected contracts/docs: `docs/config/2026-11-06/engine-artifacts.md`, `docs/config/2026-11-06/qualification-criteria.md`, `docs/architecture/identity-and-naming.md`.
- Dependencies: a qualification regression fixture; no model or strategy behavior change.
- Effort: small.

#### Options
A. Update every consumer/producer to v2/v5 and add a qualification fixture over a current bundle.
B. Accept both v4/v5 and v1/v2 for legacy bundles while writing current versions, and add a legacy fixture.
C. Revert the writer to v4/v1; not recommended because it discards the identity contract.

#### Recommendation
A, with B for legacy bundles.

#### Verification
A qualification test over a current v5 bundle succeeds; a strategy-provenance test asserts the nested model schema is v2; the artifact contract names v2/v5; `cargo test` and `qr-governance check --all` pass.

### AUD-2026-12-13-02 — Seeded baselines contradict the current improvement registry

- Expected invariant: the committed improvement registry, the status index, and the evidence-service rows describe the same current baselines; pre-reset evidence is not current.
- Observed: the registry and status index say no current model baseline; the run contract says three historical model baselines are seeded; the migration inserts them; the route returns the latest unsuperseded row; the test asserts the command returns `MODEL-2026-11-04-10..11`.
- Root cause: the 2026-12-12 reset updated the committed registry and status prose but not the seed migration, the run-contract note, or the current-baseline query.
- Impact: `baseline show model` reports an accepted pre-reset baseline; the strategy tier gate can be satisfied by evidence the registry says was purged. `invalidation list` has the same class of mismatch.
- Affected contracts/docs: `docs/improvement/README.md`, `baselines.md`, `INVALIDATIONS.md`, `docs/workflows/run-contract.md`, `docs/architecture/README.md`.
- Dependencies: a forward migration; a human decision if a baseline row is superseded.
- Effort: medium.

#### Options
A. Add a forward migration and human decision that supersede or retire the seeded rows, and update the docs.
B. Mark the rows historical and filter `baseline show`/`list` to the current model edition, keeping the rows as history.
C. Declare the seeded rows current and adjust the strategy gate; contradicts the reset and is not recommended.

#### Recommendation
B, with A for the append-only correction.

#### Verification
A fresh stack's `baseline show model` returns not-found or only a current accepted row; a test proves the seeded rows are not current; the registry, status index, and command output agree.

### AUD-2026-12-13-03 — Registry construct tests cannot emit the events they claim

- Expected invariant: a validation claim's construct test can produce the event it claims to cover.
- Observed: several extended-event claims cite base golden tests that run a detector unable to emit the event. `level.gap_test` cites `LevelEventSeries`, which emits only EMA/pivot references; `signal.macd_line_signal_cross` cites a signal test constructed with `MacdSeries::empty`; `signal.pattern_engulfing` cites the extended fixture, which has no event-code 110 row. Correct row tests exist but are not cited. The event verification matrix repeats the same citations at `docs/model/2026-11-06/event-verification.md:90,117`.
- Root cause: the validation manifest cites the first golden test by family rather than the per-row test that exercises the event; the `validation` checker only checks that the named function exists.
- Impact: the registry reports construct coverage for active events whose cited test cannot emit them; a regression in those events would pass the claimed evidence.
- Affected contracts/docs: `docs/registry/validation.json`, `docs/model/2026-11-06/event-verification.md`, `crates/quantrule-governance/src/checks/validation.rs`.
- Dependencies: a test-to-event reachability check; no engine change.
- Effort: medium.

#### Options
A. Cite the correct row tests for every extended event and add a reachability check.
B. Add a construct test that emits each event.
C. Downgrade the construct status to partial.

#### Recommendation
A + B.

#### Verification
A validation test proves each cited construct test emits the event it claims; a negative checker catches an unreachable citation; `qr-governance check --all` passes.

### AUD-2026-12-13-04 — `help` violates its contract

- Expected invariant: `help <command>` works for every documented command, and `--json` returns the declared `CommandHelp` shape.
- Observed: the parser rejects more than two arguments, so nine three-word commands fail; the footer prints the failing form; `--json help all` is an object, while the contract declares an array, and its elements omit `notes`.
- Root cause: the parser joins at most two arguments and the JSON writer predates the contract's `response_kind`/`view` declaration.
- Impact: the documented help interface fails for nine commands and the agent-facing JSON is not the declared shape; shell/browser help parity is broken.
- Affected contracts/docs: `contracts/client-surface.json`, `docs/architecture/command-surface.md`, `docs/manual/09-command-reference.md`.
- Dependencies: an exhaustive help test; no engine change.
- Effort: small.

#### Options
A. Let `help` join up to the maximum command word count, add an exhaustive test over every contract name, and make the JSON envelope match the contract.
B. Require a quoted command name and update the footer/docs.
C. Generate help parsing from the contract.

#### Recommendation
A + C.

#### Verification
`help` succeeds for all 101 contract names without quoting; `--json help all` and `--json help <command>` match a declared view; a test walks every contract name.

### AUD-2026-12-13-05 — `history` JSON shape diverges

- Expected invariant: `history list` emits the declared `HistoryRow` array, and archive/erase emit `HistoryActionResult`.
- Observed: the shell emits raw runtime summaries and receipts; the browser normalizes to `HistoryEntry` with an extra `allowed_actions`; no shell path emits `HistoryRow`.
- Root cause: the shell command predates the normalized history view; the browser added its own normalizer.
- Impact: an agent parsing `--json` gets a type the contract never declares; the two clients return different shapes for the same command.
- Affected contracts/docs: `contracts/client-surface.json`, `crates/quantrule-shell/src/command/dispatch/history.rs`, `apps/web/src/lib/history.ts`.
- Dependencies: a shared normalization view; no server change.
- Effort: small.

#### Options
A. Normalize raw rows/receipts to the declared views in the shell and add a view parity test.
B. Change the contract to the raw union and update the browser.
C. Add a union view and require a discriminant.

#### Recommendation
A.

#### Verification
Shell `--json` matches the declared view for every kind and both actions; a cross-client test compares the normalized rows.

### AUD-2026-12-13-06 — Model and registry counts are stale

- Expected invariant: the registry is the source of truth; current documents repeat its counts exactly.
- Observed: 158 active events is written where 154 are active (158 total, 4 retired); 210 claims where 206 exist; 109 parameters where 114 exist; signal subtypes 1–24 where subtype 25 exists; a 158-row event matrix where 154 rows exist.
- Root cause: the four event retirements and the price-core parameter additions were not propagated to the hand-maintained count sentences.
- Impact: readers overstate the validated model surface.
- Affected contracts/docs: the six files named in the table.
- Dependencies: none.
- Effort: small.

#### Options
A. Generate the counts from the registry or add a governance checker.
B. Correct the literals.
C. Remove counts from prose and link the registry.

#### Recommendation
A + B.

#### Verification
`jq` counts match every document; `qr-governance check --all` passes; a grep finds no stale count.

### AUD-2026-12-13-07 — Simulation create and status documentation contradicts the API

- Expected invariant: the manual, the record map, and the API enum describe one status lifecycle.
- Observed: create returns only `sim_id`; the manual says it returns `status: marking`; the status field is documented as two values but the enum has five; the record map names four values that are not enum states.
- Root cause: the simulation lifecycle changed and the manual/record map were not regenerated.
- Impact: users and agents wait for a field that is never returned and cannot interpret `draft`, `reviewed`, or `checked`.
- Affected contracts/docs: `docs/manual/18-simulation.md`, `docs/workflows/recordkeeping.md`.
- Dependencies: none.
- Effort: small.

#### Options
A. Correct the manual and record map.
B. Generate the status table from the enum.
C. Change create to return the status.

#### Recommendation
A + B.

#### Verification
The create output, manual, record map, and enum agree; `qr-governance check --all` passes.

### AUD-2026-12-13-08 — The model-service staging directory is not private

- Expected invariant: a staging directory documented as private is mode 0700, its files are 0600, and a pre-created path is refused rather than followed.
- Observed: `load_run_config` uses `create_dir_all` and `fs::write` under a predictable `temp_dir` name; the shared helper that does the right thing already exists and is used by the model-service bundle writer.
- Root cause: the config loader predates the shared private-staging helper and was not migrated.
- Impact: on a shared host, a local user can pre-create a symlink and redirect the service's writes or read config bodies. The host is trusted today, so this is defense in depth.
- Affected contracts/docs: `crates/quantrule-runtime/src/temp.rs` is the intended helper; no doc change is needed if the code adopts it.
- Dependencies: none.
- Effort: small.

#### Options
A. Use `private_directory` and `private_file`, and write each file with `create_new`.
B. Add a model-service private staging helper.
C. Document host trust and accept.

#### Recommendation
A.

#### Verification
A test pre-creates a symlink at the staging path and `load_run_config` refuses; the directory is 0700 and files are 0600.

### AUD-2026-12-13-09 — Current status surfaces carry stale versions and counts

- Expected invariant: each current status surface names the current release, product version, chapter count, command count, and only released versions.
- Observed: the release index says the current section is 1.9.7 while the same file and the changelog say 2.0.7; the config index says Product 2.0.4 while Cargo and the web package are 2.0.7; the architecture index says 19 chapters in one row and 22 in another; a current config contract says 98 commands while the contract has 101; four current config documents cite a version that was never released.
- Root cause: hand-maintained status bullets were not updated on release.
- Impact: operators and readers trust superseded or nonexistent versions.
- Affected contracts/docs: the six files named in the table.
- Dependencies: none.
- Effort: small.

#### Options
A. Correct the literals.
B. Generate the status and version bullets from one source.
C. Add a checker for these status surfaces.

#### Recommendation
A + B.

#### Verification
`grep` and `jq` show one value per claim; `git tag --list v1.5.10` is empty or the references are removed.

### AUD-2026-12-13-10 — Workflow and record maps disagree

- Expected invariant: the workflow index, the record map, and `AGENTS.md` name the same current workflows and status vocabularies.
- Observed: the workflow index's short release row uses `Planned`/`Ready`; the record map and the notes use `Prepared`/`Tagged`/`Withdrawn`; two documents claim different status indexes; `AGENTS.md` omits two Current workflows.
- Root cause: the workflow index's short record map and the AGENTS workflow list are hand-maintained and were not updated with the record contract.
- Impact: agents and operators cannot rely on one workflow/status contract.
- Affected contracts/docs: `docs/workflows/README.md`, `docs/workflows/recordkeeping.md`, `docs/README.md`, `docs/architecture/README.md`, `AGENTS.md`.
- Dependencies: none.
- Effort: small.

#### Options
A. Correct the workflow index, record map, and AGENTS list.
B. Generate both from one source.
C. Add a checker for the workflow index and AGENTS list.

#### Recommendation
A + B.

#### Verification
The index, record map, and published notes use one status set; `AGENTS.md` lists every Current workflow; `qr-governance check --all`.

### AUD-2026-12-13-11 — Momentum slope-flip reference value

- Expected invariant: the event record matches the model contract's primary/reference pair.
- Observed: the contract says reference `0.0`; the detector publishes the previous slope; the unit test and golden fixture lock `0.1`.
- Root cause: the detector's reference was chosen as the previous slope and the contract/test were not reconciled.
- Impact: a published field disagrees with the contract; a consumer following the contract misreads the reference.
- Affected contracts/docs: `docs/model/2026-12-12/price-core.md`, `crates/quantrule-model/src/events/extended/families/momentum.rs`, `crates/quantrule-model/tests/fixtures/family_events_golden.csv`.
- Dependencies: a model behavior decision and a Quant Validator record if the value changes.
- Effort: small.

#### Options
A. Make the code emit `0.0` and regenerate the test/fixture.
B. Change the contract to the previous slope and record the model change.
C. Mark the reference unavailable if neither value is intended.

#### Recommendation
A after the human confirms the contract, with the required Quant Validator record.

#### Verification
A test asserts the contract reference; the fixture matches; a causality/determinism test still passes.

### AUD-2026-12-13-12 — Four extended-model edge cases

- Expected invariant: a measured zero is a value; a missing measurement is null; the registry formula and the detector agree.
- Observed:
  - (a) the participation series skips `RV50` and `VO` when the fast mean is zero, although a zero current volume against a positive slow/long baseline is a valid zero;
  - (b) the extended level/context events filter ATR `> 0.0`, while the base level detector treats zero ATR as measured;
  - (c) `level.gap_test` excludes an exact zero gap while the registry formula includes it;
  - (d) RSI/ADX/DI nulls after sufficient history carry `InsufficientBars` rather than `InvalidDenominator`.
- Root cause: the extended families copied a guard that treats zero as "no data" and the unavailable-reason mapping is family-wide.
- Impact: valid context readings and events disappear on legal flat/zero-volume/zero-ATR inputs; a client cannot distinguish a history shortage from a zero denominator.
- Affected contracts/docs: `docs/registry/indicators.json`, `docs/model/2026-12-12/price-core.md`.
- Dependencies: one boundary test per sub-item; no strategy behavior change.
- Effort: medium.

#### Options
A. Fix each path and add a boundary test.
B. Narrow the registry/docs where the implementation is intentional.
C. Split the four fixes into separate issues.

#### Recommendation
A + C.

#### Verification
One exact test per sub-item: mixed zero volume publishes `RV50=0` and `VO=-1`; a flat series emits the extended level test at zero ATR; the zero gap either emits or the registry says `>0`; the flat RSI/ADX/DI reason is `InvalidDenominator`.

### AUD-2026-12-13-13 — Spec v2 accepts empty or duplicate condition IDs

- Expected invariant: a condition ID is non-empty and unique within the spec.
- Observed: v1 enforces both; v2 checks only the count and expressions.
- Root cause: the v2 validator was written after the v1 ID checks and omitted them.
- Impact: a v2 spec with duplicate or empty IDs is accepted and produces ambiguous `SpecEvaluation.conditions`.
- Affected contracts/docs: `crates/quantrule-model/src/spec.rs`, `crates/quantrule-model/src/spec/v2.rs`.
- Dependencies: none.
- Effort: small.

#### Options
A. Validate non-empty and unique IDs in v2, mirroring v1.
B. Generate a shared condition-ID validator.
C. Document IDs as labels only.

#### Recommendation
A or B.

#### Verification
A v2 spec with an empty or duplicate ID is refused with a stable error; v1 behavior is unchanged.

### AUD-2026-12-13-14 — Public model API docs misdescribe behavior

- Expected invariant: rustdoc states what the method/field returns.
- Observed: `events()` is called the full event batch but returns only core events; `structure_state` is called major-only but follows the configured scale.
- Root cause: the docs predate the extended event batch and the configurable structure scale.
- Impact: a consumer omits extended events or treats the structure state as major-only.
- Affected contracts/docs: `crates/quantrule-model/src/timeframe.rs`, `crates/quantrule-model/src/report/flat.rs`.
- Dependencies: none.
- Effort: small.

#### Options
A. Correct the rustdoc to say "core event batch" and "configured structure scale".
B. Rename the methods/fields.
C. Add a doc test.

#### Recommendation
A.

#### Verification
Rustdoc matches behavior; `cargo test`; `cargo doc`.

### AUD-2026-12-13-15 — Contract request bodies omit required fields

- Expected invariant: a request body declared by the contract is accepted by the server.
- Observed: `auth verify` declares only `code`, but the gateway requires `email` when a code is supplied; `config upload` declares only `name`, but `UploadConfigRequest` requires `files`.
- Root cause: the contract body was written from the human-facing arguments, not the API request type.
- Impact: a contract-compliant client cannot complete CLI sign-in or upload a config bundle.
- Affected contracts/docs: `contracts/client-surface.json`, `crates/quantrule-api/src/catalog.rs`, `crates/quantrule-gateway/src/auth/routes.rs`.
- Dependencies: none.
- Effort: small.

#### Options
A. Add the required/optional fields to the contract `ops.body` and `local`.
B. Make the server fields optional where the contract omits them.
C. Generate the request schema from the API type.

#### Recommendation
A or C.

#### Verification
A contract-generated request is accepted by the server; both clients still pass; `qr-governance check --all`.

### AUD-2026-12-13-16 — Browser option defaults and enum values diverge

- Expected invariant: both clients read one default, min, max, and enum set per option.
- Observed: `run trades` defaults to 25 and caps at 250 in the browser while the contract says 100/1000; `run analysis --section` omits `robustness`; `research create --analytics` initializes true while the shell sends none.
- Root cause: the components hard-code option state instead of reading the generated contract.
- Impact: the browser silently applies different defaults and cannot select a contract value.
- Affected contracts/docs: `contracts/client-surface.json`, `apps/web/src/lib/RunTrades.svelte`, `RunAnalysisPanel.svelte`, `ResearchPanel.svelte`.
- Dependencies: a value-level parity test.
- Effort: small.

#### Options
A. Read the defaults and enum values from the generated contract.
B. Correct each component and add a value-level parity test.
C. Declare browser-only bounds in the contract.

#### Recommendation
A + B.

#### Verification
A parity test compares every option default, min, max, and enum value in both clients; the three commands agree.

### AUD-2026-12-13-17 — Client-parity enforcement checks subsets

- Expected invariant: the gate proves every contract command reaches the shell and every browser route is contracted.
- Observed: `browser-routes` skips double-quoted `call("...")` routes; `client-parity` validates only the legacy fixture; the parser test covers 36 of 101 commands; `auth whoami` and `simulation chart` make undeclared reads.
- Root cause: the checkers predate the generated contract and the multi-operation commands.
- Impact: an uncontracted route, a wrong method, an undeclared read, or a command with no parser arm can pass the gate; the `help` bug is a concrete untested shell path.
- Affected contracts/docs: `crates/quantrule-governance/src/checks/browser_routes.rs`, `client_parity.rs`, `crates/quantrule-shell/src/command/parse/tests.rs`, `docs/architecture/command-surface.md`.
- Dependencies: a generated request/response conformance harness.
- Effort: medium.

#### Options
A. Scan all `call`/`fetch` forms, compare method and path, walk every contract command through `parse`, and declare every shell read.
B. Add a generated request/response conformance harness.
C. Keep the subset checks and record the gap.

#### Recommendation
A + B.

#### Verification
Negative tests prove a double-quoted route, a wrong method, and an empty-option command fail; every contract command parses; every shell read is declared.

### AUD-2026-12-13-18 — Presentation vocabulary and command-surface docs drift

- Expected invariant: the browser uses the generated metric labels; family usage lists every implemented leaf; the command-surface definition names the generated registry.
- Observed: the contract labels `total_return` as "Net return" and `max_drawdown_duration_bars` as "Max drawdown duration (bars)", while the browser uses "Total return" and "Max drawdown bars"; the family usage strings omit `run watch`, `run analysis`, `run charts`, `run email`, `run annotate`, `run annotations`, `research validate`, `simulation check show`, and `auth session`; `docs/architecture/command-surface.md:64-66` points at a `CommandHelp` entry in `help.rs`, but the registry is generated in `generated.rs` and a test forbids a table in `help.rs`.
- Root cause: hand-maintained labels and usage strings were not updated with the generated contract.
- Impact: the same metric has different names in one client; users see incomplete usage; the documented definition of Implemented is stale.
- Affected contracts/docs: `contracts/client-surface.json`, `docs/architecture/command-surface.md`, the shell parser and browser components.
- Dependencies: none.
- Effort: small.

#### Options
A. Use the generated `metricDoc` labels in every screen and generate family usage.
B. Correct the usage strings and the command-surface definition.
C. Add a design-conformance checker for labels and usage.

#### Recommendation
A + B.

#### Verification
A browser test asserts one label per metric; a shell test prints every implemented leaf in family usage; the command-surface definition names the generated table.

### AUD-2026-12-13-19 — Doc-length caps differ at the boundary

- Expected invariant: the written cap and the checker agree.
- Observed: the written caps say "under"; the checker accepts equality; eleven architecture documents are exactly 170 lines, one tutorial is 200, and four ADRs are 110.
- Root cause: the checker uses a strict `>` comparison against a cap worded as exclusive.
- Impact: the enforced rule is weaker than the stated rule.
- Affected contracts/docs: `AGENTS.md` section 5 and `crates/quantrule-governance/src/checks/doc_length.rs`.
- Dependencies: none.
- Effort: small.

#### Options
A. Change the checker to reject `lines >= cap`.
B. Change the wording to "at most".
C. Accept the boundary as intended.

#### Recommendation
B, or A if the stricter rule is intended.

#### Verification
`wc -l` and `qr-governance check --checker doc-length` agree with the stated rule.

## 4. Baseline verification

| Check | Command | Observed |
|---|---|---|
| Working tree | `git status --short --branch` | `## main...origin/main`, clean before the audit |
| Formatting | `cargo fmt --all -- --check` | pass |
| Lints | `CARGO_TARGET_DIR=$PWD/target/gate cargo clippy --workspace --all-targets -- -D warnings` | pass |
| Workspace tests | `CARGO_TARGET_DIR=$PWD/target/gate cargo test --workspace --no-fail-fast` | pass; no failed test or doctest |
| Rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | pass |
| Governance | `qr-governance check --all` | `governance check ok` |
| Browser type check | `cd apps/web && bun run check` | 0 errors, 0 warnings |
| Browser unit suite | `cd apps/web && bun test` | 330 pass, 0 fail |
| Help parser | `cargo run -q -p quantrule-shell -- help stage run model` | exit 1; `help "stage run model"` exits 0 |
| Help JSON | `cargo run -q -p quantrule-shell -- --json help all \| jq -r type` | `object`; contract says `array` |
| Registry counts | `jq` over `docs/registry/indicators.json` and `validation.json` | 52 indicators, 154 active events (158 total), 114 parameters, 206 claims |
| Event matrix rows | `awk` over `docs/model/2026-11-06/event-verification.md` | 154 event rows |
| Command contract | `jq '.commands \| length' contracts/client-surface.json` | 101 commands |
| Release tags | `git tag --list v1.5.10` | empty |

## 5. Limitations and unexamined areas

- No live Postgres, RabbitMQ, MinIO, gateway, or worker stack was started. The
  baseline finding is supported by the migration, the route, the test, and the
  committed registry; it was not observed against a live database.
- No composed, multi-host, or HA tier was run. No browser end-to-end suite was
  run; the browser check and unit suite were run. The `help` parser and `--json`
  shape were reproduced with the local shell binary; the `history` and request
  body findings are source-and-contract traces, not live gateway observations.
- No full-market run, no strategy or portfolio result, and no Quant Validator
  record was produced. This audit is a program-correctness audit, not a trading
  result.
- No performance benchmark was run.
- The audit did not exhaustively review every line of the approximately 268,000
  source lines. It concentrated on the model/backtest/data contracts, the
  client surface, the service boundaries, the improvement/evidence records,
  documentation status surfaces, and the staging security seam.
- Unexamined in depth: simulation statistics, research metrics, deploy v3
  descriptors and HA evidence, migration safety beyond the baseline seed,
  email delivery, and the full browser screen set.
- The audit is read-only. It made no code, test, issue, or pull-request change.

## 6. Finding status

All findings are `Triaged` or `In progress`. The document is `Published`; the
Planner has written two Approved remediation plans. The findings move to
`Planned` when the fix issues are created. Only the human decides
`Won't fix`. Findings 11–13 change model values, model edge behavior, or
model-spec validation; a fix requires the Quant Researcher, Quant Developer, and
Quant Validator, and the Audit Workflow cannot close those findings alone.
