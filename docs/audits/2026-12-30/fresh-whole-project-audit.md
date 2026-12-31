# Fresh Whole-Project Audit — 2026-12-30

- Date: 2026-12-30 (UTC)
- Status: Published
- Baseline: `9dd82ce413effdd15f3f209cd4ac6184ab0c8359`
- Workflow: `docs/workflows/audit-workflow.md`
- Scope: docs, README, AGENTS, contracts, tests, Rust crates, browser client, tools, deploy, CI, containers
- Independence: this audit did not read or rely on prior documents under `docs/audits/`

## Summary

No Critical finding was confirmed. The audit found 11 Major and 22 Minor findings.
The highest-impact defects are contract drift in a model event direction and measured-move
identity, a shell/browser download-limit parity gap, broken record URL handling in the
browser, a release-workflow run-selection defect, a docs-only gate scope that skips Rust
tests reading docs, and governance/validation checks that can report success while
required evidence or registry input is absent or invalid.

## Method

Read-only inspection of the repository at the baseline commit, cross-checked with
reproducible static commands and lightweight tooling checks:

- `cargo fmt --all -- --check` — passed.
- `CARGO_TARGET_DIR=$PWD/target/gate cargo run --quiet -p quantrule-governance -- check --all` — `governance check ok`.
- `bash -n tools/*.sh deploy/multi-host/*.sh deploy/v3/*.sh .github/scripts/*.sh` — no syntax errors.
- `target/gate/debug/qr-governance gate plan --files <path> --field mode` — confirmed `docs` classification for docs files read by Rust tests.
- Temporary `/tmp/opencode` fixture copies with `docs/registry/claim-relationships.json` missing or corrupt — `check --checker model-contracts` still returned `governance check ok` with exit 0.
- `jq`, `rg`, `node`, and `ls`/`test -e` queries over contracts, registry manifests, docs links, and source paths.

No live services, Docker stack, network calls, full workspace gate, browser e2e suite,
Composed tier, or HA tier was run. Rust review was static except for the governance
binary above; the full `cargo test` and clippy/o doc gates remain unverified by this
audit. Areas examined include all crates, `apps/web/src`, `apps/web/e2e`, `tools/`,
`deploy/`, `.github/`, root contracts/config/data docs, and the living docs tree excluding
`docs/audits/**`.

## Remediation status

On 2026-12-30 the human authorized program remediation (`APPROVE PROCEED`) and a separate model-change remediation pass. Findings `AUD-2026-12-30-88`..`-118` are implemented and recorded as `Fixed` under the program plan [`fresh-whole-project-audit.md`](../../execution-plans/2026-12-30/fresh-whole-project-audit.md); findings `AUD-2026-12-30-86` and `-87` are implemented and recorded as `Fixed` under the separate model plan [`fresh-whole-project-model.md`](../../execution-plans/2026-12-30/fresh-whole-project-model.md). No finding is marked `Verified`; independent verification and human acceptance remain pending.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-30-86 | Major | model/events | `signal.cmf_cross` uses candle-body sign instead of CMF cross direction | `crates/quantrule-model/src/events/extended/flow.rs:20,66-91`; `docs/registry/indicators.json:4646-4654`; `docs/registry/validation.json:15121` | Cross-up on a red bar emits `-1`; cross-down on a green bar emits `+1`; doji emits `0`; strategies can take the opposite side | A: emit +1/-1 from the cross; B: change contract and direction definition | A | Regression tests for red-bar cross-up, green-bar cross-down, doji; `cargo test -p quantrule-model` | Fixed | — |
| AUD-2026-12-30-87 | Major | model/readings | Measured-move state is pivot-pair-keyed while the contract requires numeric-target identity | `crates/quantrule-model/src/readings/extended/domain_extra.rs:341-351,593-603`; `docs/model/2027-01-03/price-core.md:271-272,320`; `crates/quantrule-model/src/events/extended/domain_events.rs:239-277` | A new pivot pair with the same numeric target resets sticky state and can emit duplicate `signal.measured_move_target_hit` events | A: key state and hit suppression by numeric target; B: change contract to pair identity and freeze a new edition | A | Tests with two pivot pairs sharing one target and target disappearance/reappearance | Fixed | — |
| AUD-2026-12-30-88 | Major | shell/parity | `signal fetch` rejects valid 256–512 MiB signal artifacts | `crates/quantrule-runtime/src/client/http.rs:47-53`; `crates/quantrule-data-service/src/artifacts/routes.rs:236,425`; `crates/quantrule-shell/src/command/artifact_commands.rs:233-244`; `crates/quantrule-shell/src/client.rs:77,551-556`; `apps/web/src/lib/signals.ts:71-77` | Valid artifacts between 256 and 512 MiB fail on CLI transport while browser downloads them; buffers entire artifact in memory | A: stream to `.part` file with hash and atomic rename; B: route-specific 512 MiB buffered GET | A | Shell test against server cap boundary; parity test for 256+ MiB signal | Fixed | — |
| AUD-2026-12-30-89 | Major | web/navigation | Record URL state is not synchronized across several screens | `apps/web/src/lib/recordRoute.svelte.ts:37-61`; `WorkbenchPanel.svelte:46`; `StagePanel.svelte:242,252`; `SimulationRunsPanel.svelte:174,181-184`; `ConfigsPanel.svelte:229-235,408,428`; `DatasetsPanel.svelte:188-193,456`; `PacksPanel.svelte:71` | Opening records does not update URL; Back/Close does not clear URL; reload can reopen closed details; record links are not shareable | A: call `routeState.visited`/`cleared` in every panel action and pass close callbacks; B: centralize open/close in `useRecordRoute` | A | Playwright route assertions for workbench, configs, datasets, packs, simulation | Fixed | — |
| AUD-2026-12-30-90 | Major | ci/release | Release workflow can select a successful CI run that has no `release-binaries` artifact | `.github/workflows/release.yml:137-143,179-183`; `.github/workflows/ci.yml:310-312` | A non-main/non-push successful run for the same commit can be selected, then `gh run download` fails the release | A: filter `event == "push"` and `headBranch == "main"`; B: store/verify producing run id with artifact | A | Workflow test or dry-run query proving only push-main run is selected | Fixed | — |
| AUD-2026-12-30-91 | Major | governance/gate | Docs-mode classification skips Rust tests that read or include `docs/` files | `crates/quantrule-governance/src/gate.rs:230-240`; `tools/gate.sh:107-110`; `crates/quantrule-model/tests/session_scope_events.rs:38`; `crates/quantrule-api/src/model_contract.rs:625-640`; `crates/quantrule-deploy/tests/chaos_harness.rs:174-178`; `crates/quantrule-deploy/tests/reference.rs:19,278-295`; `crates/quantrule-evidence-service/tests/programme.rs:33-37` | Editing test-consumed docs passes a docs-scoped gate while the Rust tests that observe them are skipped | A: add all test/build-consumed docs paths to full-gate list and tests; B: move test inputs under crate fixtures or derive classifier inputs | A | `gate plan --files` reports full for each path; CI/gate scope tests | Fixed | — |
| AUD-2026-12-30-92 | Major | governance/checkers | Governance checkers silently skip required or malformed inputs and report success | `crates/quantrule-governance/src/checks/model_contracts.rs:110-122,308-316`; `client_docs.rs:127-129`; `workflows.rs:242-251`; `status_records.rs:152-161`; `current_release.rs:65-88`; `model_dates.rs:316-323,356-359` | `check --checker model-contracts` returns exit 0 with missing or corrupt required registry files; other checks silently skip on missing/renamed inputs | A: append every load diagnostic and fail on malformed/missing required inputs; B: one shared fail-closed loader with negative-path tests | A | Temp-fixture repro for each checker; unit tests with missing/corrupt JSON | Fixed | — |
| AUD-2026-12-30-93 | Major | tests/validation | 17 active events and 34 claims cite a test that never asserts event emission | `crates/quantrule-model/src/events/extended/domain_events.rs:393-449`; `docs/registry/validation.json:10683` (and 33 more); `crates/quantrule-governance/src/checks/rust_tests.rs:63-95`; `validation.rs:274-290` | Test passes if the 17 events stop being emitted; governance treats constant-listing helper as construct coverage, so 34 claims report false coverage | A: assert every code is emitted and cite dedicated row tests; B: tighten event-code scanner to require event observation | A | Regression test that removes event output and fails; checker negative test for constant-list-only helper | Fixed | — |
| AUD-2026-12-30-94 | Major | tests/golden | Golden evidence for 17 events is inline source literals, not checked-in fixtures | `docs/registry/verification.json:13762-13787`; `crates/quantrule-model/src/events/extended/row_signal_tests.rs:54-77`; `crates/quantrule-model/src/events/extended/row_tests.rs:93-150`; `crates/quantrule-model/tests/per_row_event_compression.rs:127-156`; AGENTS §4 | `verification.json` labels row tests as `golden` evidence even though expected values are code literals; violates fixture-data contract for active events | A: add checked-in golden fixtures and cite them; B: get explicit human contract change if inline row contracts are acceptable | A | `verification` manifest cites fixture-reading tests; fixture regression test | Fixed | — |
| AUD-2026-12-30-95 | Major | docs/AGENTS | Normative rule-purity ban contradicts the approved choppiness `log10` exception | `AGENTS.md:43,1156,1163`; `docs/adr/2026-12-17/choppiness-log.md:18-30`; `docs/model/2026-12-17/model-constructs.md:135-138`; `crates/quantrule-model/src/readings/extended/oscillators.rs:184-185` | Audit criteria claim no transcendental operation in signal path while accepted ADR and code use one `log10` reading | A: name the narrow ADR exception in AGENTS and require new ADR for any other use; B: remove implementation via Model Change | A | Docs/governance consistency test for the exception | Fixed | — |
| AUD-2026-12-30-96 | Major | docs/tutorials | Canonical digest tutorials and evidence doc comment omit every `metrics.json` | `docs/tutorials/2026-11-12/02-verify-determinism.md:52-58`; `docs/tutorials/2026-11-17/stage-to-backtest.md:120-122`; `crates/quantrule-evidence-service/src/evidence/artifacts.rs:101`; correct set `crates/quantrule-service-api/src/manifest.rs:229-236` and `AGENTS.md:1155` | A reviewer following tutorials computes a different digest than the system; determinism verification workflow is misleading | A: update both tutorials and doc comment to include `metrics.json`; B: generate digest wording from one shared contract constant | A | Link/doc check plus a tutorial command reproducing a digest over a `portfolio/metrics.json` run | Fixed | — |
| AUD-2026-12-30-97 | Minor | docs/config | Event-subtype `1..=7` limit contradicts registry and strategy parser | `docs/config/2026-11-06/engine-artifacts.md:246-247`; `docs/config/2026-11-06/strategy-config.md:113,126-133`; `docs/registry/indicators.md:472`; `crates/quantrule-backtest/src/strategy/registry.rs:208-260` | A current config contract says only base subtypes 1..=7 are accepted while registered subtypes run through 25 and parser accepts them | A: correct `engine-artifacts.md` to registered identities; B: enforce 1..=7 via Model Change if intended | A | Docs consistency check; valid subtype 23 config parse test | Fixed | — |
| AUD-2026-12-30-98 | Minor | backtest/strategy | Entry-direction conflict validation ignores `contrarian` | `crates/quantrule-backtest/src/strategy/event.rs:316-335,249-254`; `crates/quantrule-backtest/src/strategy/claim.rs:357-368,198-203` | Valid contrarian configurations are rejected as conflicts; opposite-contrarian conditions pass construction then silently Hold at runtime | A: compare effective direction after contrarian inversion; B: remove early check and define runtime conflict | A | Constructor tests for agreeing and conflicting contrarian pairs | Fixed | — |
| AUD-2026-12-30-99 | Minor | api/manifest | `RunManifest` and canonical digest mishandle duplicate names/digests | `crates/quantrule-service-api/src/manifest.rs:54-100,199-209`; `crates/quantrule-api/src/digest.rs:150-167` | `from_bytes` accepts arbitrary digest; duplicate artifact names make `from_artifacts` output non-decodable and make canonical digest order-dependent | A: reject duplicates and verify digest in `from_bytes`; B: sort by `(path, digest)` and split unchecked decode | A | Tests for tampered digest, duplicate names, reversed duplicate inputs | Fixed | — |
| AUD-2026-12-30-100 | Minor | deploy/render | v3 renderer follows symlinked output subdirectories and can write secrets outside output tree | `crates/quantrule-deploy/src/render/mod.rs:276-299,349-383,410-448`; `crates/quantrule-deploy/src/render/secrets.rs:27-33` | A symlinked `out/secrets` or `out/pki` redirects secrets/PKI writes and manifest cleanup outside the render directory | A: reject symlinks on every path component and use no-follow/temp+rename writes; B: refuse manifest paths traversing symlink ancestors; add regression test | A | Symlink regression test for `out/secrets` and nested output path | Fixed | — |
| AUD-2026-12-30-101 | Minor | evidence/governance | RFC 3339 parser accepts malformed `:` separators | `crates/quantrule-evidence-service/src/governance/validate.rs:228-251`; `crates/quantrule-evidence-service/src/routes/governance.rs:179-193`; `crates/quantrule-evidence-service/src/governance/postgres.rs:292-309` | `2026-01-01T12x34y56Z` passes validation in memory and can fail later in Postgres cast | A: check bytes 13/16 are `:` and component widths; B: share one strict parser with improvement manifest | A | Reject malformed separator and non-padded component tests | Fixed | — |
| AUD-2026-12-30-102 | Minor | web/auth | Accounts-mode signed-out and expired sessions are reported as bearer-token failures | `apps/web/src/lib/connection.svelte.ts:140-147,198-214`; `crates/quantrule-gateway/src/auth/middleware.rs:22-32,69-115`; `apps/web/src/lib/connection.ts:41-42`; `apps/web/e2e/fixtures.ts:93-100,255-257` | Connection state, mutation block, and remedy say `bearer token required` in accounts mode; e2e fixture leaves `/profiles` open so the path is untested | A: make authorization proof mode-aware via `/auth/session`; B: separate signed-out and token-unauthorized connection states | A | Regression e2e with accounts fixture enforcing session on `/profiles` | Fixed | — |
| AUD-2026-12-30-103 | Minor | web/simulation | Simulation meta displays hit rate as fraction while check and exit-lab use percent | `apps/web/src/lib/SimulationMetaPanel.svelte:68-80,126,207`; `apps/web/src/lib/SimulationCheckPanel.svelte:102-118`; `apps/web/src/lib/SimulationExitLab.svelte:207-208`; `crates/quantrule-simulation/src/meta.rs:144`; `crates/quantrule-shell/src/output/simulation.rs:422-428` | Same metric appears as `0.6` in meta and `60.00%` in sibling simulation views | A: format fraction fields with `formatPercent` in meta and shell; B: explicitly label fraction convention and align other panels | A | Shared metric-format test and snapshot updates | Fixed | — |
| AUD-2026-12-30-104 | Minor | tools/security | Operational scripts pass bearer tokens on curl command lines and `remote.sh` writes the token unsafely | `tools/verify.sh:246-255`; `tools/remote.sh:125-126,183-198,214-216`; `tools/accounts/seed.sh:95-99,156-158`; `tools/accounts/smoke.sh:74-78`; safe writer `tools/env_file.sh:73-94` | Tokens visible in process arguments; symlinked `secrets/bearer_token` target can be overwritten by `remote.sh` | A: pass headers via mode-600 curl config/stdin and use `qr_write_file_mode600` with symlink tests; B: wrapper/fd token passing | A | Fake-curl argv test asserts token absent; symlink test for `remote.sh` | Fixed | — |
| AUD-2026-12-30-105 | Minor | web/runs | Run trades input caps at 250 despite contract max 1000, and CSV export silently truncates above 1000 | `apps/web/src/lib/RunTrades.svelte:12-15,211-218,268-274,454-459`; `contracts/client-surface.json` `run.trades.limit.max = 1000`; shell option handling | Users cannot enter contract-valid 251–1000 rows; exported CSV can contain only first 1000 trades with no warning | A: bind DOM max to `MAX_PAGE_SIZE` and disclose/disable partial export; B: add complete paginated export endpoint | A | DOM max assertion equals contract; export test for total > 1000 | Fixed | — |
| AUD-2026-12-30-106 | Minor | web/research | Research preflight can write old-profile validation/coverage after profile switch | `apps/web/src/lib/ResearchPanel.svelte:217-236,279-292` | In-flight validate/coverage response can repopulate new profile scope with old dataset results | A: capture scope revision before awaits and discard stale result; B: abort requests on scope change | A | Delayed-response profile-switch test | Fixed | — |
| AUD-2026-12-30-107 | Minor | web/history | History “Limit” placeholder says “all” while blank sends server default 50 for most kinds | `apps/web/src/lib/HistoryPanel.svelte:139-142,343-354`; `apps/web/src/lib/history.ts:99-103,161-164`; `contracts/client-surface.json` `history.list.limit.default = 50` | Users believe all records are listed while only 50 are shown; dataset branch behaves differently | A: label default 50 or request maximum consistently; B: normalize explicit limit for every kind | A | UI/unit test for blank limit behavior across kinds | Fixed | — |
| AUD-2026-12-30-108 | Minor | governance/tests | Rust test scanner misclassifies helpers as tests, ignores async tests, and matches citations by short name only | `crates/quantrule-governance/src/checks/rust_tests.rs:7-26,172-180`; `crates/quantrule-app/src/config/strategy/tests.rs:491-493`; `crates/quantrule-backtest/src/strategy/event_input.rs:448-450`; `crates/quantrule-governance/src/checks/validation.rs:262-282`; `verification.rs:193-202` | Nested helpers count as test evidence; 943 `#[tokio::test]` functions are invisible; wrong module path can satisfy a citation if a short name exists elsewhere | A: parse attributes/paths or use cargo test listing/rustdoc JSON; B: anchor attribute scan, support async/visibility, index module paths | A | Checker tests for helper-after-test, async test, and wrong-module citation | Fixed | — |
| AUD-2026-12-30-109 | Minor | docs/governance | Current data-source README has two broken data-change links and the link checker skips root `data/` | `data/sources/README.md:44,58`; `crates/quantrule-governance/src/checks/links.rs:125-140`; `docs/README.md:64` | `DATA-2026-11-09-SR8A-01` and `DATA-2026-11-08-MR7-01` links resolve to missing files; checker cannot catch broken links in committed root data docs | A: repair links to existing/Git-history records and include committed root data Markdown in link check; B: restore the records | A | `test -e` both targets; links checker fixture with root `data/sources/README.md` | Fixed | — |
| AUD-2026-12-30-110 | Minor | docs/manual | Troubleshooting chapter omits 17 command-level stable error codes | `docs/manual/12-troubleshooting.md:12-43`; `docs/manual/README.md:32`; `docs/manual/09-command-reference.md:38-130`; `contracts/client-surface.json` error catalog | Users cannot find causes/actions in the promised chapter for auth, pack, history, artifact, mail, chart, lineage, session, token, and report errors | A: add missing rows; B: generate chapter table from contract error catalog and enforce coverage; C: link command reference per family | B | Script comparing command-contract errors to chapter 12 returns zero missing | Fixed | — |
| AUD-2026-12-30-111 | Minor | gateway/config | IPv6 loopback URLs are rejected by accounts origin and SMTP loopback guards | `crates/quantrule-gateway/src/config.rs:379-384` and `:686-687`; `crates/quantrule-gateway/src/auth/mailer.rs:288-300` | `http://[::1]:8081` is classified non-loopback and requires HTTPS; `smtp://[::1]:25` requires plaintext override although loopback | A: trim brackets or use one authority parser before loopback matching; B: compare normalized IP via `IpAddr` | A | Unit tests for `[::1]` accounts origin and SMTP loopback | Fixed | — |
| AUD-2026-12-30-112 | Minor | docs/config | Source-code maximum documented as 93 while registry reaches 94 | `docs/config/2026-11-06/strategy-config.md:114,130`; `docs/registry/indicators.md:473`; `docs/registry/indicators.json` `codes.sources` | Valid source code 94 is not documented in the config contract | A: update both literals to 94; B: reference `codes.sources` without a literal maximum | B | Docs check against registry source codes | Fixed | — |
| AUD-2026-12-30-113 | Minor | docs/workflow | Engine Execution workflow names non-existent stage output fields | `docs/workflows/engine-execution.md:48-50,70-71,87-88,156-159`; `crates/quantrule-api/src/stage.rs:540-578`; `crates/quantrule-shell/src/output/stage.rs:77,88`; `docs/manual/03-model.md:42` | Agents look for `model_artifact_id`, `decisions_artifact_id`, `portfolio_artifact_id` outputs where API/shell return `artifact_id` | A: replace phantom output names with `artifact_id` and distinguish input IDs; B: add fields if intended | A | Doc/contract test or grep confirming no current API field matches phantom names | Fixed | — |
| AUD-2026-12-30-114 | Minor | docs/model | Frozen `2026-12-30` model contract contains the `2026-12-29` change block and contradicts its own section 13 | `docs/model/2026-12-30/price-core.md:40,299-313,315-326`; `docs/model/2026-12-29/price-core.md:300-313` | Historical model contract misstates its own change set and registry/claim lineage | A: correct with a dated addendum or contract fix using registry `2026-12-29.2`/`CLM-0451`..`CLM-0462`; B: generate change blocks from registry metadata | A | Model-contract check comparing edition change blocks and registry version/claims | Fixed | — |
| AUD-2026-12-30-115 | Minor | docs/architecture | Model-portfolio misattributes volume-profile/Fibonacci additions to `2027-01-02` | `docs/architecture/model-portfolio.md:20`; `docs/model/2027-01-02/price-core.md:321-327`; `docs/model/2026-12-30/price-core.md:299-326`; `docs/architecture/README.md:47` | Edition lineage used by baseline/model-selection audits is wrong | A: correct attribution to `2026-12-30`; B: derive edition summaries from contract/registry metadata | A | Docs consistency check for current model lineage | Fixed | — |
| AUD-2026-12-30-116 | Minor | docs/workflow | Current Research Swarm workflow retains retired tooling, M2.x programme content, and stale 46-indicator count | `docs/workflows/research-swarm.md:48,66-70,83,95,152-153,167`; `docs/registry/indicators.json` (`88` indicators); `docs/architecture/README.md:47` | Current workflow teaches retired coverage checker/M2.x cells and an obsolete count; conflicts with historical-only rule | A: mark M2.x sections historical, remove active-checker wording and 46 count, link current rules; B: add stale-count/retired-identifier check | A | Docs check against current registry counts and retired identifiers | Fixed | — |
| AUD-2026-12-30-117 | Minor | docs/architecture | Module-map names `quantrule-model-service/src/routes.rs`, which does not exist | `docs/architecture/module-map.md:65,117-120`; `crates/quantrule-model-service/src/routes/` | Contributors cannot find the named module and the living map is stale by its own maintenance rule | A: update to `src/routes/` or `src/routes/mod.rs`; B: add code-path existence check to living-doc checker | A | Governance check for paths in living docs; `test -e` check | Fixed | — |
| AUD-2026-12-30-118 | Minor | docs/AGENTS | AGENTS plane count and Stage 0 workflow list are internally inconsistent | `AGENTS.md:30,34,1175-1181`; `docs/architecture/README.md:25-31,125`; `docs/workflows/README.md:50-72` | Normative instructions say two planes then a third without reconciling; Stage 0 omits Expert Assessment and Change-Scope Gate from workflow selection | A: define two deployment planes plus separate research plane and align Stage 0 with workflow index; B: explicitly defer Stage 0 list to workflow index | A | Docs consistency test against workflow index | Fixed | — |

## Detail Blocks

### AUD-2026-12-30-86 — CMF cross direction uses candle body
- Expected invariant: `signal.cmf_cross` emits direction +1 on `cross_up(CMF, 0)` and -1 on `cross_down`; validation claim `CLM-0353` says it predicts `barrier_net` in the cross direction.
- Observed: `flow.rs:20` computes `direction = sign(close - open)`; cross-up uses that value and cross-down uses `-direction`.
- Root cause: Event direction was derived from candle anatomy instead of the crossing direction.
- Impact: Red-bar cross-up, green-bar cross-down, and doji crosses publish opposite or neutral direction codes; strategies and directional evaluation consume wrong side.
- Affected contracts/docs: `docs/registry/indicators.json` event 64; `docs/registry/validation.json` `CLM-0353`; model event contract; model edition freeze required.
- Dependencies: Model Change workflow and Quant Validator if output changes; new model/registry edition.
- Effort: Small code change plus tests, registry revision, golden lock/oracle updates, and model validation record.
#### Options
A. Emit +1/-1 from the cross in both branches and add red/green/doji regression tests, then freeze the corrected edition.
B. If candle-body direction is intentional, change the registry formula, validation note, and model contract to state it and separate flow-cross direction.
#### Recommendation
A; the validation definition explicitly defines cross-direction prediction and current code silently contradicts it.
#### Verification
`cargo test -p quantrule-model` with new regression cases for red-bar cross-up, green-bar cross-down, and doji; update `docs/registry/validation.json` and golden fixtures deliberately.
#### Links
None yet.

### AUD-2026-12-30-87 — Measured-move identity is pivot-pair-keyed
- Expected invariant: `docs/model/2027-01-03/price-core.md:271-272,320` says measured-move target identity is the numeric target price; state is sticky per target and hit emits once per target.
- Observed: `domain_extra.rs:341-351` retains state only while `active.prior == prior && active.last == last`; `ActiveMeasuredMove:595-596` states the pivot pair is the identity; `domain_events.rs:239-277` resets `previous_measured_state` when target pair changes and can re-emit hit when state returns to 1 for same numeric target.
- Root cause: Code implemented pivot-pair identity while a later contract line changed identity to numeric target price.
- Impact: Sticky state and one-hit-per-target contract is violated; duplicate `signal.measured_move_target_hit` events can change strategy/context behavior.
- Affected contracts/docs: model contract edition `2027-01-03`; registry event/revision; golden fixtures; model validator record.
- Dependencies: Model Change workflow; new edition; frozen historical editions unchanged.
- Effort: Medium.
#### Options
A. Key `ActiveMeasuredMove` by numeric target price, suppress repeat hits per target, and add two-pair-same-target regression tests.
B. If pair identity is intended, correct the contract line and event logic accordingly and freeze a new model/registry edition.
#### Recommendation
A, matching the current frozen contract; confirm with Quant Validator before changing published model output.
#### Verification
Unit test constructing two different confirmed opposite-pivot pairs with the same numeric target; assert one hit and sticky state through pair changes and target disappearance/reappearance.
#### Links
None yet.

### AUD-2026-12-30-88 — `signal fetch` cap mismatch
- Expected invariant: data-service and runtime cap signal artifacts at 512 MiB (`MAX_SIGNAL_ARTIFACT_BYTES`); browser accepts up to that cap.
- Observed: `signal_fetch` uses `client.get()` and `write_verified` over `response.body`; shell `exchange` limits every body to `MAX_TEXT_BODY = 256 MiB` (`client.rs:77,551-556`).
- Root cause: Route limit was raised to 512 MiB but shell buffered GET limit was not updated and no streaming path was used.
- Impact: Valid 256–512 MiB signals cannot be fetched by CLI; memory blow-up; CLI/browser parity gap.
- Affected contracts/docs: `quantrule.api/v1` signal fetch behavior; `docs/architecture/client-conformance.md`; shell download contract.
- Dependencies: Shell and data-service regression tests; runtime constant already public.
- Effort: Medium for streaming, small for interim `get_limited`.
#### Options
A. Stream response into a private `.part` file, hash/verify against `Digest`, enforce 512 MiB, and atomically rename.
B. Add a route-specific buffered GET with a 512 MiB limit as interim (accepts memory cost).
#### Recommendation
A; use existing streaming download pattern in shell client.
#### Verification
Shell integration test with a signal artifact above 256 MiB and a boundary test at 512 MiB + 1; verify file digest and failure behavior.
#### Links
None yet.

### AUD-2026-12-30-89 — Record URL state not synchronized
- Expected invariant: `useRecordRoute` documentation (`recordRoute.svelte.ts:2-6`) says opening a record writes the hash, deep links open it, Back/Forward move between records; `RunsPanel` demonstrates correct use.
- Observed: `WorkbenchPanel` discards the returned `RecordRoute` at line 46 and `openStage` never navigates; `StagePanel` opens/backs directly; `SimulationRunsPanel` sets/clears `selected` directly; `ConfigsPanel` and `DatasetsPanel` close without clearing URL; `PacksPanel` omits close callback so Back clears hash but leaves detail open.
- Root cause: Panels partially adopted `useRecordRoute` without wiring every open/close action to `visited`/`cleared` and close callbacks.
- Impact: Addressability and browser navigation are broken for stage, simulation, config, dataset, and pack records; reload reopens closed details.
- Affected contracts/docs: `docs/design.md` navigation/addressability; `docs/architecture/client.md`; GUI reference; e2e coverage.
- Dependencies: Browser tests.
- Effort: Small-medium.
#### Options
A. Wire every open/close action to `routeState.visited`/`cleared` and pass close callbacks for all panels.
B. Centralize open/close navigation inside `useRecordRoute` and update panels to use the returned controls.
#### Recommendation
A; then add Playwright route assertions for each screen.
#### Verification
Playwright tests for workbench stage, simulation run, config detail, dataset dialog, pack detail: URL updates on open, clears on Back/Close, and cold reload reopens record.
#### Links
None yet.

### AUD-2026-12-30-90 — Release workflow run selection
- Expected invariant: release image job must download `release-binaries-<commit>` produced by a push-to-main CI run.
- Observed: `release.yml:137-143` selects first successful CI run for commit without filtering event/head branch; `ci.yml:310-312` uploads release-binaries only on push to main.
- Root cause: Query assumes one successful CI run per commit and does not verify event/branch/producer artifact.
- Impact: Tag/release recovery can select a PR/non-producing run, then fail downloading release binaries after gates pass.
- Affected contracts/docs: `docs/releases/README.md` release pipeline; release operations workflow.
- Dependencies: GitHub Actions API queries.
- Effort: Small.
#### Options
A. Filter `event == "push"` and `headBranch == "main"` and fail with explicit message if none.
B. Persist the producing CI run id with the artifact and verify it before download.
#### Recommendation
A.
#### Verification
Workflow dry-run/query against a commit with both PR and main-push runs, or fixture test of selected run id/event; assert only push-main run is selected.
#### Links
None yet.

### AUD-2026-12-30-91 — Docs-mode gate skips Rust tests reading docs
- Expected invariant: change-scope contract must not skip work that can observe a change; docs mode runs checker gate only.
- Observed: `gate.rs:230-240` maps all non-BUILD_INPUTS `docs/` files to Docs; tests read `docs/model/2027-01-03/price-core.md` via `include_str!`, `docs/registry/contracts.json`, `docs/config/2026-11-24/chaos-matrix.json`, `docs/config/2026-11-24/reference-topologies.md`, `docs/improvement/programmes.md`, and `docs/governance/2026-12-28/...`; `gate plan --files` reports `docs` for all six.
- Root cause: Full-gate allowlist was derived only from compile-time registry inputs, not from test/filesystem readers of docs.
- Impact: A docs PR can pass a docs-scoped gate while Rust tests that consume those docs would fail on main.
- Affected contracts/docs: `docs/workflows/change-scope.md` path table; `AGENTS.md` §4 change scope.
- Dependencies: None beyond gate/test updates.
- Effort: Small.
#### Options
A. Add every test/build-consumed docs path or directory family to full-gate classifier and tests; update change-scope table.
B. Move test-read docs into crate fixtures or derive consumed paths automatically from a manifest/build step so classifier can remain docs-only.
#### Recommendation
A for immediate coverage; B if more docs become test inputs.
#### Verification
`qr-governance gate plan --files ... --field mode` returns `full` for each listed path; CI/gate classifier unit tests cover them; editing one doc triggers Rust test in a scratch range.
#### Links
None yet.

### AUD-2026-12-30-92 — Governance checkers silently skip inputs
- Expected invariant: `check --all` and named checkers report missing/malformed required inputs as diagnostics; never false-green.
- Observed: `model_contracts.rs:116-122` discards `load` errors for `indicators.json`, `validation.json`, `claim-relationships.json`; reproduced by copying `docs/registry` to `/tmp/opencode/qr-model-contracts-repro*`, corrupting each file, and running `target/gate/debug/qr-governance check --checker model-contracts --root <tmp>`: all returned `governance check ok`, exit 0. `client_docs.rs:127-129` returns no diagnostic on invalid registry JSON; `workflows.rs:242-251` silently returns if `tools/gate.sh`/`web_checks()` shape changes; `status_records.rs:152-161` silently returns if forbidden-content file missing; `current_release.rs:65-88` returns `None` on unreadable/unparseable release index; `model_dates.rs:316-323,356-359` continues on unreadable/invalid registry JSON.
- Root cause: Multiple checkers use `let Ok(...) else { return; }` or tuple `let ... else` patterns that discard diagnostics.
- Impact: Required registry or checker inputs can be absent/corrupt while governance gate reports success; standalone checker runs are especially unsafe.
- Affected contracts/docs: `crates/quantrule-governance/src/checks/mod.rs` checker contract; AGENTS §4 gate; `docs/workflows/change-scope.md` checker claim.
- Dependencies: Governance tests.
- Effort: Small-medium across checkers.
#### Options
A. Append every load error as a diagnostic and fail closed; add negative-path unit tests for each checker.
B. Introduce one shared fail-closed loader/error helper used by all checkers and add malformed/missing fixtures.
#### Recommendation
B with A's immediate fixes, prioritizing `model-contracts` and `claim-relationships.json`.
#### Verification
Temp-repo tests with missing and invalid JSON for each required registry file; each named checker and `--all` returns non-zero with a specific diagnostic.
#### Links
None yet.

### AUD-2026-12-30-93 — Weak event construct test cited by 34 claims
- Expected invariant: AGENTS §4 coverage claims must reflect what a test actually exercises; every event's construct test must emit/assert the event.
- Observed: `domain_events.rs:415-449` calls `all_new_domain_event_codes()` (17 constants), asserts only the vector length and one membership, calls `compute`, and asserts only `available_bar_index >= occurred_bar_index` over whatever events happen to exist; an empty `events` passes; `let _ = EventType::Signal` is a placeholder. `validation.json` has 34 claims across 17 subjects whose `definition.construct_tests` is only `events::extended::domain_events::tests::domain_events_emit_new_events` (first at line 10683). `rust_tests.rs:63-95` marks all 17 codes reached because `expanded_body` sees the helper's constant list; `validation.rs:277-282` accepts this as coverage.
- Root cause: A convenience test was added to satisfy citation presence, and scanner treats constant mentions as event construction.
- Impact: 17 active events and 34 claims report construct coverage that cannot fail if emission disappears.
- Affected contracts/docs: validation claims `CLM-0272`..`CLM-0288` and related wave claims; AGENTS §4; verification/validation checker.
- Dependencies: Model tests and governance checker; if changing model behavior, Quant roles apply only to behavior changes, not test/checker fixes.
- Effort: Medium.
#### Options
A. Strengthen `domain_events_emit_new_events` to assert each of the 17 codes actually appears in `events`, or cite dedicated per-row emission tests for all 34 claims; add checker negative test.
B. Tighten `event_code_references` to require observation of emitted event records/assertions, not mere constant listing, and update manifest citations.
#### Recommendation
A plus B: fix claims/citations now and close the checker false positive so recurrence is prevented.
#### Verification
Mutation-style test where `compute` is stubbed to emit none of the 17 codes must fail; checker test with constant-list-only helper must report no construct coverage.
#### Links
None yet.

### AUD-2026-12-30-94 — Inline golden expectations for 17 events
- Expected invariant: AGENTS §4 requires every event to have a golden test compared against a checked-in fixture of expected values; fixtures are data, not code.
- Observed: `verification.json:13762-13787` labels `signal.atr_compression` golden evidence as `events::extended::row_signal_tests::signal_atr_compression_row_contract`; that test passes an inline `Expected { ... }` literal (`row_signal_tests.rs:54-77`) and contains no fixture read/CSV. `per_row_event_compression::signal_compression_breakout_row_contract` similarly uses inline `Expected` (`per_row_event_compression.rs:127-156`). Query over `verification.json` shows 17 event entries whose golden tests reference `row_signal_tests` or `per_row_event_compression` with no fixture file.
- Root cause: Row-level contract tests use source literals and verification manifest labels them `golden`; governance `verification.rs:193-202` only verifies cited function existence, not fixture usage.
- Impact: Verification manifest overstates fixture-backed golden coverage for 17 active events; expected data can be edited in code alongside implementation without a data-fixture review.
- Affected contracts/docs: `docs/registry/verification.json`; AGENTS §4; model contract verification section.
- Dependencies: Model test fixtures and governance verification checker.
- Effort: Medium.
#### Options
A. Add checked-in golden fixtures for these event rows and convert cited tests to read them; update verification manifest.
B. Obtain explicit human-approved contract change if inline row-contract expectations are accepted as golden, and document/check that rule.
#### Recommendation
A for the 17 events; keep existing fixture-backed indicator/event goldens as templates.
#### Verification
Query verifies no active event golden test lacks fixture read; deterministic golden test rejects a changed fixture value; `verification.json` cites fixture-reading tests.
#### Links
None yet.

### AUD-2026-12-30-95 — Rule purity contradicts approved `log10`
- Expected invariant: AGENTS rule purity and §12 numeric contract are the normative audit criteria; accepted ADR may narrow them explicitly.
- Observed: `AGENTS.md:43,1156,1163` absolutely forbids transcendental operations in signal path; `docs/adr/2026-12-17/choppiness-log.md:18-30` authorizes `choppiness_index` `log10` via fixed rational approximation; `oscillators.rs:184-185` implements `log10_fixed`; `model-constructs.md:135-138` documents the exception.
- Root cause: AGENTS was not amended when the narrow ADR was accepted.
- Impact: Contradictory normative criteria; an auditor or developer cannot tell whether `log10_fixed` is a defect or approved exception, and a future reviewer may remove required measurement.
- Affected contracts/docs: `AGENTS.md` §3/§12; `docs/adr/2026-11-12/07-canonical-digest-and-claim-boundary.md` related wording; model contract.
- Dependencies: Human approval for methodology/contract wording if required.
- Effort: Small.
#### Options
A. Amend AGENTS and related ADR wording to name the narrow `choppiness-log` exception and require a new ADR for any other transcendental use; add governance check requiring declared exception list.
B. Remove `log10_fixed`/`choppiness_index` through Model Change and update registry/ADRs/model contracts.
#### Recommendation
A; approved ADR is current and implementation/fixture already follows it.
#### Verification
Docs/ADR consistency test; checker rejects undeclared transcendental helpers except authorized symbol.
#### Links
None yet.

### AUD-2026-12-30-96 — Canonical digest tutorials omit metrics.json
- Expected invariant: AGENTS §12 canonical digest covers legacy `results.json`, `*.csv`, every `metrics.json`, and `*.ndjson`; `quantrule-service-api/src/manifest.rs:229-236` implements that predicate.
- Observed: `docs/tutorials/2026-11-12/02-verify-determinism.md:52-58` table lists `results.json`, `*.csv`, `*.ndjson`; `docs/tutorials/2026-11-17/stage-to-backtest.md:120-122` lists same without `metrics.json`; `crates/quantrule-evidence-service/src/evidence/artifacts.rs:101` doc comment repeats omission.
- Root cause: Wording drifted after `metrics.json` inclusion was added to implementation and AGENTS.
- Impact: Reviewers comparing runs by hand omit `portfolio/metrics.json`; mismatch is misdiagnosed; determinism tutorial does not describe real comparison.
- Affected contracts/docs: both tutorials; evidence artifacts doc comment; `docs/manual/06-backtest.md:106-110` and `docs/workflows/backtest.md:117` are correct references.
- Dependencies: None.
- Effort: Small.
#### Options
A. Update both tutorials and doc comment to include every `metrics.json`.
B. Generate the digest-set wording from one shared contract constant/checker.
#### Recommendation
A immediately; B to prevent recurrence.
#### Verification
Doc checker or grep test asserts canonical-set wording in tutorials matches `manifest.rs` predicate; run a tutorial digest on a run with `portfolio/metrics.json`.
#### Links
None yet.

### AUD-2026-12-30-97 — Event subtype docs contradiction
- Expected invariant: Current config contract must agree with registry and parser: any registered subtype is accepted.
- Observed: `docs/config/2026-11-06/engine-artifacts.md:246-247` says event-composite language names only base subtypes `1..=7`; `strategy-config.md:113,126-133` says any registered subtype and that `1..=7` limit was removed; `docs/registry/indicators.md:472` lists subtypes through `25`; parser resolves registry identity.
- Root cause: Stale sentence survived earlier subtype expansion.
- Impact: Config authors may reject or avoid valid extended event conditions; documents contradict each other.
- Affected contracts/docs: `engine-artifacts.md`, `strategy-config.md`, registry; possible governance check.
- Dependencies: None.
- Effort: Small.
#### Options
A. Correct `engine-artifacts.md` to registered identities/subtypes and link strategy config; B. If restriction intended, implement via Model Change and tests.
#### Recommendation
A; parser and second doc establish intended contract.
#### Verification
Docs consistency test; parser test with registered subtype 23 config passes.
#### Links
None yet.

### AUD-2026-12-30-98 — Contrarian direction conflict validation
- Expected invariant: entry direction agreement is defined over effective side after `contrarian` inversion.
- Observed: `event.rs:328-333` compares raw condition `direction` without applying `contrarian`; runtime `matched_event_directions` applies inversion at 249-254. `claim.rs:361-366` same mismatch; runtime inversion at 198-203.
- Root cause: Validation compares stored condition field instead of effective side.
- Impact: Valid contrarian combinations are rejected; opposing effective sides can pass construction and yield silent Hold rather than config error.
- Affected contracts/docs: strategy config validation; event/claim engine contract; tests.
- Dependencies: Backtest crate tests.
- Effort: Small.
#### Options
A. Normalize effective direction before conflict comparison in both constructors; add agreeing/conflicting contrarian tests.
B. Remove construction check and document runtime Hold behavior (less strict).
#### Recommendation
A.
#### Verification
Unit tests for `direction=-1, contrarian=true` with `direction=+1` (accepted, long) and both raw +1 with one contrarian (rejected as conflict).
#### Links
None yet.

### AUD-2026-12-30-99 — Manifest/digest duplicate validation
- Expected invariant: `from_bytes` validates decoded manifest; `from_artifacts` output round-trips; canonical digest order cannot change result.
- Observed: `manifest.rs:79-100` validates schema/run id/sorted names but never checks `digest == computed_digest()`; `from_artifacts` sorts but does not reject duplicate names, while `from_bytes:91-99` rejects equal names. `Digest::canonical` (`digest.rs:156-167`) stable-sorts only by path, so duplicate paths with different hashes depend on input order.
- Root cause: Validation and canonical sorting assume unique artifact names/paths without enforcing invariant.
- Impact: Tampered manifest digest can be accepted by shared decoder; duplicate-name manifests do not round-trip and can break deterministic digest claim.
- Affected contracts/docs: `quantrule.api/v1` manifest/digest contract; evidence service currently does own digest check, but shared API remains unsafe.
- Dependencies: API/service-api tests.
- Effort: Small.
#### Options
A. Reject duplicate names in `from_artifacts` and duplicate paths in digest input; recompute/verify digest in `from_bytes`; add tampered/duplicate tests.
B. Split unchecked decoder and require explicit verification at every caller; sort duplicate paths by (path, digest).
#### Recommendation
A as default fail-closed API behavior; B only if streaming/open decoding requires checked/unchecked split.
#### Verification
Unit tests: tampered digest rejected, duplicate names rejected by builder/decoder, reversed duplicate-path input yields same or error.
#### Links
None yet.

### AUD-2026-12-30-100 — Renderer symlink output paths
- Expected invariant: renderer confines rendered secrets/PKI and manifest cleanup to explicit output directory.
- Observed: `prepare_output` checks only `out` and `render.json` symlinks (`render/mod.rs:276-299,301-324`); `remove_manifest_path`/`remove_existing` traverse joined relative paths without checking ancestor symlinks (`349-383`); `create_dir_exists` uses `metadata` which follows symlinks and `write_file` opens/truncates target (`386-448`); `secrets.rs:27-33` writes secret files through `out/secrets`.
- Root cause: Top-level output path is protected, but intermediate/target components are not.
- Impact: Local attacker/operator mistake replacing `out/secrets` with symlink can redirect secret writes and chmod outside output tree.
- Affected contracts/docs: deploy render security contract; `docs/config/2026-11-22/deploy-v3.md`.
- Dependencies: Deploy renderer tests.
- Effort: Medium.
#### Options
A. Reject symlinks on every output path component with `symlink_metadata`; write temp files in verified directories and rename; refuse manifest paths with symlink ancestors.
B. Open directories/files with no-follow semantics where available and validate canonical parent stays under `out` before each write.
#### Recommendation
A plus regression test with symlinked `out/secrets`.
#### Verification
Test creates symlinked output subdirectory, runs render, asserts refusal and no target changes; manifest cleanup refuses symlinked ancestor.
#### Links
None yet.

### AUD-2026-12-30-101 — RFC 3339 separator validation
- Expected invariant: strict `YYYY-MM-DDTHH:MM:SSZ` RFC 3339 UTC timestamps only.
- Observed: `parse_rfc3339_utc` (`governance/validate.rs:228-251`) checks length, `T` at 10, `Z` at 19, validates date, parses slices 11..13, 14..16, 17..19, but never checks `:` at bytes 13/16; `2026-01-01T12x34y56Z` parses to hour 12/minute 34/second 56. `routes/governance.rs:179-193` accepts ledger input; Postgres casts raw text to timestamptz (`governance/postgres.rs:292-309`), while memory store accepts parsed value.
- Root cause: Missing separator assertions and one shared parser.
- Impact: Malformed timestamps pass validation, can be stored in memory ledger, and fail late as internal DB error in Postgres.
- Affected contracts/docs: governance ledger schema; `improvement.rs:767-805` has related lax width/format parsing.
- Dependencies: Evidence governance tests.
- Effort: Small.
#### Options
A. Require bytes 13 and 16 to be `:` and validate fixed component widths before parse; reuse one strict parser across governance and improvement manifests.
B. Route all timestamps through `chrono`/time parser with fixed format and UTC only.
#### Recommendation
A (repo avoids extra deps; existing fixed-width parser is close).
#### Verification
Tests reject `12x34y56`, accept valid strict form, reject non-padded/offset variants; route returns `research.invalid` before storage.
#### Links
None yet.

### AUD-2026-12-30-102 — Accounts signed-out state
- Expected invariant: accounts-mode unauthenticated state is signed-out/login, not bearer-token-required; connection state and mutation block should match mode.
- Observed: `connection.svelte.ts:140-147` calls `/profiles` to prove authorization; in accounts mode missing session gets `auth.required` 401 (`middleware.rs:22-32,69-115`); `connection.svelte.ts:198-214` maps any 401 to `unauthorized` with `This gateway requires a bearer token.` and `connection.ts:41-42` sets mutation-block reason; e2e fixture leaves `/profiles` open (`e2e/fixtures.ts:93-100,255-257`).
- Root cause: Authorization probe and states are token-mode-shaped; accounts login flow masks state but does not correct it.
- Impact: Wrong connection state/mutation block/remedy in accounts deployment; tests cannot catch real signed-out/expired path.
- Affected contracts/docs: `docs/architecture/client.md`; accounts config/client contract; e2e tests.
- Dependencies: Web auth and gateway integration tests.
- Effort: Small-medium.
#### Options
A. Make `provesAuthorization` mode-aware, calling `/auth/session` in accounts mode and treating 401 as signed-out; add `auth_required`/signed-out state distinct from bearer `unauthorized`.
B. Keep state enum but update error/remedy/mutation-block text by auth mode and fixture/http tests.
#### Recommendation
A; align fixture to enforce sessions on `/profiles` in accounts mode.
#### Verification
E2e accounts test with fixture refusing `/profiles` without session; assert login screen/state and no bearer-token error.
#### Links
None yet.

### AUD-2026-12-30-103 — Simulation meta hit-rate formatting
- Expected invariant: one display convention per metric across browser and shell; check/exit-lab use percent for `hit_rate` fractions.
- Observed: `SimulationMetaPanel.svelte:68-80,126,207` uses `number()`/`formatDecimal` for `hit_rate`; `SimulationCheckPanel.svelte:102-118` and `SimulationExitLab.svelte:207-208` use `formatPercent`; server `meta.rs:144` documents hit_rate as share 0..1; shell `output/simulation.rs:422-428` prints raw fraction.
- Root cause: Meta panel added separate formatting helper without metric-aware formatter.
- Impact: Same metric shown as 0.6 vs 60.00% across views; misleading comparisons.
- Affected contracts/docs: design formatter conventions; manual simulation metric dictionary.
- Dependencies: Web unit/snapshot tests; shell snapshot tests.
- Effort: Small.
#### Options
A. Use `formatPercent` for hit_rate/fraction fields in meta panel and shell; B. Explicitly label fraction and align check/exit-lab.
#### Recommendation
A.
#### Verification
Shared metric format tests and updated snapshots for meta, check, exit-lab, shell.
#### Links
None yet.

### AUD-2026-12-30-104 — Token handling in operational scripts
- Expected invariant: secrets are never exposed in process arguments and file writes refuse symlinks/non-regular targets atomically.
- Observed: `verify.sh:246-255` appends `-H "Authorization: Bearer $token"` to curl args; `remote.sh:183-198` curls token in `-H`; `accounts/seed.sh:95-99,156-158` and `smoke.sh:74-78` pass tokens in `-H`; `remote.sh:125-126` writes `bearer_token` directly with `printf >` then chmod instead of `qr_write_file_mode600` (`env_file.sh:73-94`).
- Root cause: Scripts predate safe token passing/writing helpers; only some paths use safe writer.
- Impact: Token visible via `/proc/<pid>/cmdline` on shared hosts; symlinked token path can overwrite target.
- Affected contracts/docs: `docs/architecture/security.md` secret handling; `tools/README.md`.
- Dependencies: Shell script self-tests (`test_secrets.sh`, fake curl).
- Effort: Small.
#### Options
A. Pass auth headers via mode-600 curl config/stdin; replace direct writes with `qr_write_file_mode600` and add symlink tests; B. Wrap curl in helper reading token from fd/environment.
#### Recommendation
A; reuse `env_file.sh` writer and existing test harness.
#### Verification
Fake curl test asserts token absent from argv; symlink test for `remote.sh` target unchanged and failure reported.
#### Links
None yet.

### AUD-2026-12-30-105 — Run trades max and export truncation
- Expected invariant: UI controls match generated contract option bounds and exports disclose/complete full published set.
- Observed: `RunTrades.svelte:12-15` reads contract max 1000; line 272 hardcodes `max="250"`; `exportCsv` at 211-218 fetches at most `MAX_ROWS` and never warns when `report.total > MAX_ROWS`; count/footer note only explains paging.
- Root cause: Hardcoded input bound and prefix-limited export treated as full export.
- Impact: Contract-valid 251–1000 inputs blocked; CSV can silently omit trades beyond 1000.
- Affected contracts/docs: `contracts/client-surface.json` `run.trades.limit`; `docs/manual/09-command-reference.md`; GUI manual.
- Dependencies: Web tests and possibly run-trades API pagination.
- Effort: Small for bound/warning; medium for full paginated export.
#### Options
A. Bind `max={MAX_PAGE_SIZE}` and warn/disable export when total exceeds loaded rows; B. add paginated/streamed full export endpoint and client loop.
#### Recommendation
A now; B if full export is required by product contract.
#### Verification
Unit/DOM test asserts max equals contract; export test with total > 1000 verifies warning/refusal or complete rows.
#### Links
None yet.

### AUD-2026-12-30-106 — Research preflight race on profile switch
- Expected invariant: profile/scope switch clears local validation/coverage state and no old-profile response repopulates it.
- Observed: `ResearchPanel.svelte:217-236` captures `key`, awaits `validateRun` and `inspectCoverage`, then assigns `validation`/`coverage` unconditionally; profile effect at 279-292 clears state on switch; no generation/scope check after await.
- Root cause: Async validation lacks scope-generation guard or abort.
- Impact: New profile screen can show old profile's validation/coverage panel; submission gate reduces but stale data display violates isolation.
- Affected contracts/docs: client profile-scope contract.
- Dependencies: Web unit/e2e delayed-response test.
- Effort: Small.
#### Options
A. Capture scope revision before awaits and discard result if revision/profile changed; B. abort in-flight requests with AbortController on scope change.
#### Recommendation
A; optionally B for network cancellation.
#### Verification
Test delays `validateRun`/`inspectCoverage`, switches profile, resolves old promises, asserts panel remains clear.
#### Links
None yet.

### AUD-2026-12-30-107 — History limit placeholder
- Expected invariant: UI label states actual behavior; blank limit must not imply all rows when server default is 50.
- Observed: `HistoryPanel.svelte:343-354` placeholder `all`; lines 139-142 omit limit when blank; `history.ts:99-103` omits query; contract `history.list.limit.default = 50`/max 200; dataset branch 161-164 returns all datasets when blank.
- Root cause: Placeholder copied from old all-rows UI while server paginates with default.
- Impact: Users believe all history is shown when only 50 rows return; inconsistent dataset behavior.
- Affected contracts/docs: command contract default; history screen guide.
- Dependencies: Web unit/e2e test.
- Effort: Small.
#### Options
A. Change placeholder/label to “default 50” or always send max/supported limit consistently; B. implement all-rows mode consistently in API/client.
#### Recommendation
A unless human wants all-rows semantics.
#### Verification
Test blank limit for every history kind sends explicit/consistent limit or displays accurate label.
#### Links
None yet.

### AUD-2026-12-30-108 — Rust test scanner weaknesses
- Expected invariant: verification/validation checker only accepts actual test functions at cited module paths and recognizes all supported test attributes.
- Observed: `rust_tests.rs:7-26` treats any `fn` with `#[test]` in previous three lines as test; nested `fn lookup_pair` after test in `strategy/tests.rs:493` and `fn event_decision` after test in `event_input.rs:450` are collected. `function_name:172-180` ignores `async fn`, `pub`, and `#[tokio::test]`; 943 `tokio::test` lines are invisible. `validation.rs:262-282` and `verification.rs:193-202` resolve citation by last `::` segment only against a workspace-wide bare name set/map.
- Root cause: Line-based regex scanner without AST or module qualification.
- Impact: Non-test helpers or wrong module paths can satisfy evidence citations; valid async tests cannot be cited.
- Affected contracts/docs: AGENTS §4 verification/validation evidence; governance checker contract.
- Dependencies: Governance tests.
- Effort: Medium.
#### Options
A. Replace heuristic with Rust-aware extractor or cargo test listing/rustdoc JSON with fully qualified paths; B. harden line scanner (attribute anchoring, async/visibility support) and index module paths, add regression tests.
#### Recommendation
A if practical; B as interim.
#### Verification
Checker unit tests for helper-after-test, async test citation, wrong-module short-name collision, and valid qualified citation.
#### Links
None yet.

### AUD-2026-12-30-109 — Data source links and link checker
- Expected invariant: every relative Markdown link in committed docs resolves; link checker checks every Markdown file.
- Observed: `data/sources/README.md:44` links `../../docs/config/2026-11-09/data-change-SR8A-01.md` and `:58` links `../../docs/config/2026-11-08/data-change-MR7-01.md`; both files are absent (`test -e` fails; `ls docs/config/2026-11-08` missing). `docs/README.md:64` says data README files are committed. `links.rs:136-140` explicitly skips root `data/` directory.
- Root cause: Records were removed/retained in Git history while current README kept live links; checker exempts entire root data tree including committed Markdown.
- Impact: Dead links in current data admission doc; future broken links under committed data/"docs" cannot be detected by gate.
- Affected contracts/docs: `data/sources/README.md`; `data/README.md`; link checker.
- Dependencies: None.
- Effort: Small.
#### Options
A. Fix links to point to Git-history wording/existing records and make link checker include committed root `data/**/*.md` while skipping only generated binary/local content; B. restore missing records.
#### Recommendation
A plus B if records must remain current; add link checker fixture for root data.
#### Verification
`node` link-resolution script or checker reports zero broken links; `test -e` both targets; governance fixture tests root data Markdown.
#### Links
None yet.

### AUD-2026-12-30-110 — Troubleshooting chapter missing error codes
- Expected invariant: `docs/manual/README.md:32` says chapter 12 covers stable error codes, causes, next action; chapter 9 lists command errors.
- Observed: node comparison of `contracts/client-surface.json` command errors and `docs/manual/12-troubleshooting.md` shows 17 command-level codes missing: `auth.required`, `auth.invalid`, `auth.email_invalid`, `auth.rate_limited`, `auth.mode_disabled`, `mail.unavailable`, `report.rate_limited`, `artifact.not_found`, `chart.not_found`, `history.protected`, `history.state`, `pack.invalid`, `pack.not_found`, `pack.conflict`, `run.lineage_not_found`, `session.not_found`, `token.not_found`. Top-level error catalog has 21 missing including `route.not_found`, `auth.conflict`, `artifact.invalid`, `artifact.conflict`.
- Root cause: Table maintained manually and not checked against error catalog.
- Impact: Users cannot look up cause/next action in promised troubleshooting chapter for common errors; manual drift undetected.
- Affected contracts/docs: `docs/manual/12-troubleshooting.md`; manual checker.
- Dependencies: None.
- Effort: Small.
#### Options
A. Add all missing rows; B. generate chapter 12 table from `contracts/client-surface.json` error catalog and add coverage check; C. link command reference for code lists.
#### Recommendation
B with A content.
#### Verification
Script comparing all top-level/command error codes to chapter 12 returns empty missing list; manual checker fails if new code lacks row.
#### Links
None yet.

### AUD-2026-12-30-111 — IPv6 loopback misclassification
- Expected invariant: loopback guard treats `localhost`, `127.0.0.1`, and IPv6 `::1` (bracketed URLs) as loopback in accounts and SMTP guards.
- Observed: `validate_accounts_origin` (`config.rs:379-384`) uses `Authority::host` whose value for bracketed IPv6 is `[::1]` (confirmed by `normalize_public_url` test at `config.rs:686-687` returning `http://[::1]:8080`); match list only `::1`, so `http://[::1]:8081` rejected as non-loopback. `mailer.rs:288-300` uses `rsplit_once(':')` on `[::1]:25` yielding host `[::1]`, which misses loopback match and requires `QR_SMTP_ALLOW_PLAINTEXT=1`.
- Root cause: Several host parsers fail to strip IPv6 brackets before loopback comparison.
- Impact: Valid IPv6 loopback accounts/SMTP deployment rejected or forced to HTTPS/plaintext override; parity with bind guards (which trim brackets) broken.
- Affected contracts/docs: accounts config; security loopback contract; tested examples.
- Dependencies: Gateway config/mailer tests.
- Effort: Small.
#### Options
A. Strip brackets or parse authority/IP in one shared loopback helper and use in all guards; B. compare normalized `IpAddr` for literal hosts.
#### Recommendation
A plus unit tests for IPv6 bracket cases.
#### Verification
Tests accept `http://[::1]:8081` and `smtp://[::1]:25` as loopback, reject remote IPv6 hosts, and preserve HTTPS/off-loopback unsafe cases.
#### Links
None yet.

### AUD-2026-12-30-112 — Source code maximum 93 vs 94
- Expected invariant: current config contract documents current registry maximum.
- Observed: `strategy-config.md:114,130` says source codes currently up to `93`; `docs/registry/indicators.md:473` lists `94 = "Calendar seasonality baseline"`.
- Root cause: Literal count not updated with registry addition.
- Impact: Authors may treat source 94 as invalid; docs drift.
- Affected contracts/docs: `docs/config/2026-11-06/strategy-config.md`.
- Dependencies: None.
- Effort: Small.
#### Options
A. Change both to 94; B. reference `codes.sources` without literal maximum and add registry/docs check.
#### Recommendation
B with A immediate text fix.
#### Verification
Docs registry consistency check comparing max source code.
#### Links
None yet.

### AUD-2026-12-30-113 — Engine Execution output field names
- Expected invariant: workflow names fields that exist in stage API/shell output.
- Observed: `engine-execution.md:48-50,70-71,87-88,156-159` uses `model_artifact_id`, `decisions_artifact_id`, `portfolio_artifact_id`; `StageRunSummary` has `artifact_id` (`stage.rs:553`); `StageRunDetail` has `artifact` (`stage.rs:578`); shell prints `artifact_id` (`output/stage.rs:77,88`); manual uses `artifact_id`.
- Root cause: Stale naming from earlier stage schema.
- Impact: Agents/implementers search for non-existent output fields; workflow examples do not match command output.
- Affected contracts/docs: `docs/workflows/engine-execution.md`; `crates/quantrule-service-api/src/stage.rs:576` stale comment.
- Dependencies: None.
- Effort: Small.
#### Options
A. Rename documented outputs to `artifact_id` and fix stale comment; B. add alias fields if backward-compatible API desired.
#### Recommendation
A; output is already documented as `artifact_id` in manual and contract.
#### Verification
Doc grep for phantom output fields returns none in current workflow; API/shell fixtures match.
#### Links
None yet.

### AUD-2026-12-30-114 — 2026-12-30 model contract change block
- Expected invariant: frozen model contract edition correctly states its own change set and registry/claim lineage.
- Observed: `docs/model/2026-12-30/price-core.md:299-313` says `2026-12-30` freezes range-aware volume-profile and multi-leg Fibonacci change but bullets list `balance_price` readings, registry `2026-12-29.1`, and `CLM-0450`—the `2026-12-29` block from `docs/model/2026-12-29/price-core.md:300-313`. Line 40 says families unchanged except `balance_price` while section 13 (`315-326`) lists volume-profile/Fibonacci changes.
- Root cause: Copy/paste of prior edition change block; historical contract not corrected with addendum.
- Impact: Frozen historical contract misstates its edition lineage and registry/claims.
- Affected contracts/docs: `docs/model/2026-12-30/price-core.md`; model contract check.
- Dependencies: Historical record correction policy (dated addendum, no rewriting published evidence).
- Effort: Small.
#### Options
A. Add dated addendum/correction identifying correct `2026-12-29.2`/`CLM-0451`..`CLM-0462` change block and aligning line 40; B. add model-contract checker comparing edition change blocks to registry data.
#### Recommendation
A with B.
#### Verification
Model contract checker validates edition change block/registry claims; review confirms historical content retained with dated correction.
#### Links
None yet.

### AUD-2026-12-30-115 — Model-portfolio attribution
- Expected invariant: current architecture summary attributes edition changes to correct model edition.
- Observed: `docs/architecture/model-portfolio.md:20` says `model:price-core@2027-01-02` added range-aware volume-profile scopes and multi-leg Fibonacci measurements; `docs/model/2027-01-02/price-core.md:321-327` shows that edition only adjusted session VA acceptance/Fibonacci reaction wording; `2026-12-30/price-core.md:299-326` and `docs/architecture/README.md:47` attribute additions to `2026-12-30`.
- Root cause: Summary conflated editions during later corrections.
- Impact: Baseline/model-selection audits read wrong edition provenance.
- Affected contracts/docs: `docs/architecture/model-portfolio.md`.
- Dependencies: None.
- Effort: Small.
#### Options
A. Correct attribution to `2026-12-30`; B. derive edition summaries from registry/model metadata and check.
#### Recommendation
A.
#### Verification
Docs consistency check against current model history.
#### Links
None yet.

### AUD-2026-12-30-116 — Research Swarm current workflow stale
- Expected invariant: current workflow describes current tooling/registry; historical content is marked historical.
- Observed: `docs/workflows/research-swarm.md:66-70` describes a coverage checker in present tense and says “checks all 46 indicator IDs”; registry has 88 indicators (`docs/registry/indicators.json`, `docs/architecture/README.md:47`); `:152-153` says the Python coverage checker was retired; `:48,83,95,167` retain M2.x programme/cell descriptions while `docs/registry/history.md` records M2.x titles purged. Status is Current in workflow index.
- Root cause: Workflow text not reconciled with post-reset registry/programme history.
- Impact: Agents follow retired tooling/identities and obsolete counts.
- Affected contracts/docs: `docs/workflows/research-swarm.md`; docs consistency checker.
- Dependencies: None.
- Effort: Small.
#### Options
A. Mark M2.x/legacy sections historical and replace retired checker/count text with current workflow or link; B. add stale-count/retired-identifier checker.
#### Recommendation
A with B.
#### Verification
Docs check against current registry counts and retired programme identifiers; workflow status/index review.
#### Links
None yet.

### AUD-2026-12-30-117 — Module-map missing routes path
- Expected invariant: living module map names paths that exist and is updated with module moves (`module-map.md:117-120`).
- Observed: `module-map.md:65` says `quantrule-model-service` read first `src/routes.rs`, `src/bundle.rs`, `src/state.rs`; `crates/quantrule-model-service/src/routes.rs` does not exist; actual files are `src/routes/{mod,bundle,compute,elpm,events,inputs}.rs`.
- Root cause: Route module split was not reflected in map.
- Impact: Contributors cannot locate named module; map self-invalidates.
- Affected contracts/docs: `docs/architecture/module-map.md`.
- Dependencies: None.
- Effort: Small.
#### Options
A. Update row to `src/routes/` or `src/routes/mod.rs`; B. add living-doc code-path existence checker.
#### Recommendation
A with B.
#### Verification
Governance check that every code path in living docs exists.
#### Links
None yet.

### AUD-2026-12-30-118 — AGENTS plane and Stage 0 inconsistencies
- Expected invariant: AGENTS normative architecture and intake instructions match each other and workflow index.
- Observed: `AGENTS.md:30` says deployment splits system into two planes; `:34` calls research plane a “third plane”; `docs/architecture/README.md:25-31` lists only data/control under Pipeline and planes while glossary defines research plane at :125. `AGENTS.md:1175-1181` Stage 0 workflow list omits Expert Assessment and Change-Scope Gate (and historical Policy Change) though workflow index `docs/workflows/README.md:50-72` and AGENTS selection table `:918-940` include them.
- Root cause: Research plane and later workflows added without updating both summaries.
- Impact: Normative agent instructions contain internal contradiction and incomplete Stage 0 routing.
- Affected contracts/docs: `AGENTS.md`; `docs/architecture/README.md`; workflow index.
- Dependencies: Human approval if methodology wording change required.
- Effort: Small.
#### Options
A. Clarify “two deployment planes plus separate research plane” everywhere and align Stage 0 list with workflow index (or explicitly defer list to index); B. add docs consistency test for workflow list/reference.
#### Recommendation
A with B.
#### Verification
Docs consistency test comparing Stage 0 list to workflow index and a terminology check for plane count.
#### Links
None yet.

## Limitations and Unconfirmed Observations

- This audit was read-only and static for code paths; only the governance binary, fmt check, syntax checks, and temporary fixture queries were executed. No runtime Docker/GitHub Actions/Postgres/RabbitMQ/S3/browser e2e evidence was collected.
- The full workspace gate (`cargo clippy --all-targets`, `cargo test`, `cargo doc`, Bun checks/e2e, Composed/HA tiers) was not run by the Audit Agent; findings are based on code/contract inspection and reproducible file/command evidence.
- `docs/audits/**` was not read; no prior audit finding was reused or evaluated.
- Unconfirmed defense-in-depth observation, not raised as a finding: `crates/quantrule-backtest-service/src/backtest/workspace.rs:40-98` joins `run.json` `data`/`strategy` keys without local `safe_key` validation; current catalog/upload loaders reject unsafe paths (`crates/quantrule-app/src/config/path.rs:19-38`, `crates/quantrule-data-service/src/configs/upload.rs:76-90`), and no API-level bypass was identified.
- `docs/model/2027-01-03/price-core.md:320` measured-move wording and code pair-keying need Quant Validator confirmation as a model-edition change; see `AUD-2026-12-30-87`.
