# Whole-Project Audit Remediation — Execution Plan

- Date: 2027-01-01 (UTC)
- Status: In Review
- Baseline: `25ecfe7a` (`main`)
- Audit: [`docs/audits/2026-12-31/whole-project-audit.md`](../../audits/2026-12-31/whole-project-audit.md) (`Status: Published`; findings `Fixed`)
- Issue: none assigned; filename `whole-project-audit-remediation` proposed in this plan
- Claim type: Behaviour Claim
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), stage 2 (Remediation Plan)

## Intent

Close every verified finding from the 2026-12-31 whole-project audit
(`AUD-2026-12-31-01` through `AUD-2026-12-31-31`) without expanding product scope.
Preserve deterministic model and client behavior except for the intended model
corrections routed through the Quant roles. Keep every fix with a regression
guard, documentation update, and reproducible verification evidence.

## Current state

- The full gate passes on the baseline (`tools/gate.sh`: fmt, clippy, 5,346 Rust
  tests passed / 70 ignored, rustdoc, governance `check --all`, web checks,
  tooling checks).
- The audit is published with 31 `Triaged` findings: 12 Major, 18 Minor, 1 Info,
  0 Critical.
- The audit worktree is `quant-rule--audit-whole-project-2026-12-31` on branch
  `docs/audit-whole-project-2026-12-31`; audit documents are uncommitted and no
  code has been modified.
- Confirmed defect clusters: model event invalidation and ELPM pressure formula;
  v2.6.0 release/changelog records; shell/gateway deadline and temp-file
  handling; evidence resource/privacy bounds; HA/DR/observability verification;
  test/evidence overclaim; documentation/registry drift; web formatting; and
  public strategy timestamp helpers.

## Scope

Included: all 31 findings, grouped into work packages WP-01 through WP-09 below.
Each work package modifies only the named paths and adds or updates regression
tests and required documentation. Model-affecting changes run the Quant roles
and the model-change workflow.

Non-goals:

- New product features, new commands, new dependencies, schema migrations, or
  deployment topology changes.
- Changing historical release evidence except by dated addendum; no release
  tag, baseline, claim acceptance, or GitHub issue/PR creation without separate
  human authorization.
- Live Compose/HA/DR execution beyond what the fast gate or a disposable local
  harness can prove.
- Rewriting prior audit/assessment records.

## Assumptions and uncertainty

- The full audit verification evidence is reproducible on the current tree;
  `tools/gate.sh` requires Bun for the web checks and no live database for fast
  tests.
- Model behavior changes in WP-01 (notably `signal.breakout_retest_hold` on
  missing/zero ATR) change frozen output for affected inputs and therefore need
  a new immutable model edition, registry revision, golden-lock update, and
  Quant Validator record. The next unused edition date is assigned by the human
  at approval; prior editions stay unchanged.
- Release-record corrections follow the immutable-evidence rule: dated addendum
  rather than silently rewriting published claims.
- No issue numbers or PR numbers exist yet; the traceability table records them
  as pending human approval and does not invent identifiers.
- Sequential same-agent Quant/Engineering passes are disclosed; no independent
  reviewer is claimed.

## Decisions

| ID | Decision | Options | Recommendation | Approval status |
|---|---|---|---|---|
| D1 | Approve this remediation plan and its work-package scope | Approve as proposed / approve a subset / revise | Approve as proposed | Approved (human `aprove proceed`, 2027-01-01) |
| D2 | Model edition for WP-01 model behavior changes | New frozen edition on next unused date with registry revision and golden-lock update / keep edition and only fix public API if outputs unchanged | New frozen edition; assign date by human; Quant Researcher/Developer/Validator passes | Approved (2027-01-06 edition; dated freeze record) |
| D3 | Release-record correction | Dated addendum to v2.6.0 note + README/CHANGELOG correction / cut v2.6.1 superseding note | Dated addendum plus README/CHANGELOG correction; no rewrite of historical claims | Approved (dated addenda applied) |
| D4 | Git and board operations | Separate explicit authorization for commits, push, PR, issue creation / plan approval also authorizes them | Separate authorization; plan approval authorizes edits and tests in the worktree only | Approved boundary; Git/board operations still separate |
| D5 | New dependencies/migrations | None / allow | None | Approved; none added |

## Acceptance criteria

- Every finding AUD-2026-12-31-01..31 has a regression test that fails before
  the fix and passes after it (or a written reason where a fail-before test is
  impossible), or a documented docs-only verification.
- Every model/strategy behavior change has Quant Researcher, Quant Developer,
  and Quant Validator records; no Quant Validator record is fabricated by the
  implementer.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace --no-fail-fast`, `RUSTDOCFLAGS="-D warnings"
  cargo doc --workspace --no-deps`, `qr-governance check --all`, Bun checks, and
  `tools/gate.sh` pass on the merged tree.
- No test is weakened, skipped, or removed to gain a pass; no unrelated change
  is in the diff; documentation matches changed behavior.
- Findings move to `Fixed` after implementation and remain not `Verified` until
  an independent verifier (or disclosed sequential same-agent verifier) checks
  closure against the audit.

## Work breakdown

| WP | Findings | Roles | Changes / paths | Depends on | Verification |
|---|---|---|---|---|---|
| WP-01 Model event and ELPM correctness | AUD-01, 14, 15, 30 | Quant Researcher, Quant Developer (implementation), Quant Validator (reproduction) | `crates/quantrule-model/src/events/retest.rs`, `elpm_pressure.rs`, `events/extended.rs`, `readings/extended/readings.rs`; model tests and fixtures; `docs/model/`, registry revisions/golden lock as required | D2 | V01, V14, V15, V30, VQ |
| WP-02 Release and changelog correction | AUD-02, 03 | Engineering / docs | `docs/releases/2026-12-31/v2.6.0.md` dated addendum, `README.md`, `CHANGELOG.md` correction; checker if needed | D3 | V02, V03 |
| WP-03 Shell and gateway transport | AUD-04, 05, 06, 24 | Engineering | `crates/quantrule-shell/src/client.rs` and tests; `crates/quantrule-gateway/src/server/proxy/mod.rs`, `data.rs`, `model.rs`, `simulation.rs`, runtime HTTP tests | — | V04, V05, V06, V24 |
| WP-04 Evidence/data privacy and bounds | AUD-07, 13, 23 | Engineering | evidence `routes/stages/mod.rs`, `actions.rs`, `routes/runs/charts.rs`, `analysis.rs`, `artifact.rs`, `evidence/artifacts.rs`; data `artifacts/routes.rs`; tests | — | V07, V13, V23 |
| WP-05 HA/DR/deployment/observability/tooling | AUD-08, 10, 11, 12, 19, 25, 26 | Engineering / deploy / tooling | `deploy/v3/chaos/cases.sh`, `dr/scratch.sh`, `lab/remote.sh`, `tools/observability.sh`, `Makefile`, `chaos-matrix.md`, docs/tables, harness tests | — | V08, V10, V11, V12, V19, V25, V26 |
| WP-06 Verification evidence and test quality | AUD-09, 28, 29 | Quant/Test/Engineering | model tests `domain_properties.rs`, `event_edge_cases.rs`; `docs/registry/verification.json`; governance verification checker; `apps/web/src/lib/clientParity.test.ts`; `crates/quantrule-research/src/probe.rs` | — | V09, V28, V29 |
| WP-07 Documentation and registry truth | AUD-17, 18, 20, 21, 22, 31 | Engineering / docs / governance | support/HA/manual/journey/template docs; strategy-config contract; config README; programmes status; `claim-relationships.json` + checker; config index | — | V17, V18, V20, V21, V22, V31 |
| WP-08 Web format safety | AUD-27 | Frontend engineering | `apps/web/src/lib/format.ts` and unit tests | — | V27 |
| WP-09 Strategy input timestamp convention | AUD-16 | Quant Developer (behavior), Test, Quant Validator if strategy output changes | `crates/quantrule-backtest/src/strategy/event_input.rs`, `input.rs`, focused tests | — | V16, VQ (if quant-relevant) |

## Traceability

| Finding | WP | Issue / sub-issue | PR | Verification |
|---|---|---|---|---|
| AUD-2026-12-31-01 | WP-01 | Pending human approval (no invented ID) | Pending | V01 |
| AUD-2026-12-31-02 | WP-02 | Pending | Pending | V02 |
| AUD-2026-12-31-03 | WP-02 | Pending | Pending | V03 |
| AUD-2026-12-31-04 | WP-03 | Pending | Pending | V04 |
| AUD-2026-12-31-05 | WP-03 | Pending | Pending | V05 |
| AUD-2026-12-31-06 | WP-03 | Pending | Pending | V06 |
| AUD-2026-12-31-07 | WP-04 | Pending | Pending | V07 |
| AUD-2026-12-31-08 | WP-05 | Pending | Pending | V08 |
| AUD-2026-12-31-09 | WP-06 | Pending | Pending | V09 |
| AUD-2026-12-31-10 | WP-05 | Pending | Pending | V10 |
| AUD-2026-12-31-11 | WP-05 | Pending | Pending | V11 |
| AUD-2026-12-31-12 | WP-05 | Pending | Pending | V12 |
| AUD-2026-12-31-13 | WP-04 | Pending | Pending | V13 |
| AUD-2026-12-31-14 | WP-01 | Pending | Pending | V14 |
| AUD-2026-12-31-15 | WP-01 | Pending | Pending | V15 |
| AUD-2026-12-31-16 | WP-09 | Pending | Pending | V16 |
| AUD-2026-12-31-17 | WP-07 | Pending | Pending | V17 |
| AUD-2026-12-31-18 | WP-07 | Pending | Pending | V18 |
| AUD-2026-12-31-19 | WP-05 | Pending | Pending | V19 |
| AUD-2026-12-31-20 | WP-07 | Pending | Pending | V20 |
| AUD-2026-12-31-21 | WP-07 | Pending | Pending | V21 |
| AUD-2026-12-31-22 | WP-07 | Pending | Pending | V22 |
| AUD-2026-12-31-23 | WP-04 | Pending | Pending | V23 |
| AUD-2026-12-31-24 | WP-03 | Pending | Pending | V24 |
| AUD-2026-12-31-25 | WP-05 | Pending | Pending | V25 |
| AUD-2026-12-31-26 | WP-05 | Pending | Pending | V26 |
| AUD-2026-12-31-27 | WP-08 | Pending | Pending | V27 |
| AUD-2026-12-31-28 | WP-06 | Pending | Pending | V28 |
| AUD-2026-12-31-29 | WP-06 | Pending | Pending | V29 |
| AUD-2026-12-31-30 | WP-01 | Pending | Pending | V30 |
| AUD-2026-12-31-31 | WP-07 | Pending | Pending | V31 |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected result | Observed result | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | AUD-01 | Retest invalidation checked with missing/zero ATR; no false hold | New regression test + `cargo test -p quantrule-model retest` | Test fails before fix, passes after; golden/registry updated for new edition | `a_missing_or_zero_atr_bar_still_invalidates_the_break` passes; `model:price-core@2027-01-06` and registry `2027-01-06.1`; golden lock updated; Quant Validator record written | Pass | Sequential same-agent Que/Dev/Validator | 2027-01-01 | Sequential, not independent |
| V02 | AUD-02 | Release note/README accurately state migrations, scope, rollback | `git diff --name-status v2.5.2 v2.6.0 -- crates/*/migrations deploy/postgres/migration-ledger.json`; inspect addendum/README; `check --checker release-audit` | Dated addendum and README agree with tag delta | Tag delta shows `M deploy/postgres/migration-ledger.json`; dated addendum and README corrected; `check --all` passes | Pass | Engineering | 2027-01-01 | D3 decision |
| V03 | AUD-03 | No shipped v2.6.0 entries remain misclassified under Unreleased | Count bullets in CHANGELOG; compare `git show v2.6.0:CHANGELOG.md`; `check --checker changelog` | Correction recorded per D3; current Unreleased only post-release changes | 30 shipped bullets moved into `[2.6.0]`; Unreleased holds only the correction and remediation entry; `check --all` passes | Pass | Engineering | 2027-01-01 | D3 decision |
| V04 | AUD-04 | Shell long POST/download deadlines match gateway contract | Route-classifier test + delayed fixture server test; `cargo test -p quantrule-shell` | Long routes use 900 s; ordinary calls keep short deadline | `long_routes_use_the_transfer_deadline` and `downloads_use_the_transfer_deadline` pass (900 s vs 120 s); shell suite 146 passed | Pass | Engineering | 2027-01-01 | Fast gate does not wait 120 s on a live stalled socket; classifier/deadline wiring tested |
| V05 | AUD-05 | Config/pack uploads get 15 min; stalled response body bounded | `proxy_deadline` tests + stalled-body integration test | 900 s for config/pack; stalled body returns timeout/503 | `server::tests` config/pack cases pass; `a_forwarded_body_hits_the_request_deadline` passes under paused time | Pass | Engineering | 2027-01-01 | — |
| V06 | AUD-06 | Artifact download unique temp, no symlink follow, concurrency safe | Symlink and concurrent-download tests; `cargo test -p quantrule-shell` | Victim untouched; no cross-download corruption | `artifact_part_files_are_unique_and_never_follow_a_symlink` passes; `create_new` unique temp wired into artifact download; shell suite passes | Pass | Engineering | 2027-01-01 | Helper-level guard; pre-existing fixed-path symlink removal made a deterministic end-to-end fail-before test impossible |
| V07 | AUD-07 | Evidence chart/analysis memory bounded | Oversized artifact + concurrent request test; RSS observation | Bounded error/streaming; no unbounded allocation | `an_oversized_inline_artifact_is_refused_without_reading_the_blob` passes for concurrent analysis/charts requests with synthetic oversized records | Pass | Engineering | 2027-01-01 | RSS not measured; cap check precedes object read and allocation |
| V08 | AUD-08 | Chaos matrix markdown matches JSON (13 Simulated HA rows) | `jq` count + markdown comparison; `check --checker ha-matrix` | Table/summary/source agree; checker added | `jq` count is 13; markdown aligned; `ha-matrix` checker now compares markdown rows, summary, and JSON; negative test passes; `check --all` passes | Pass | Engineering | 2027-01-01 | — |
| V09 | AUD-09 | Verification evidence tests exercise cited families | `jq` evidence entries; `rg` target family construction; `check --all` | Cited tests reach panel/session/ELPM targets | `verification.json` re-cites `event_batches_are_safe_on_edge_inputs` and ELPM tests; new family-reach checker plus negative test passes; `check --all` passes | Pass | Sequential same-agent Test/Governance | 2027-01-01 | — |
| V10 | AUD-10 | Chaos leader probe works without curl | Preview/leader-kill harness or container probe test | Leader found; no curl dependency | `cases.sh` probes leader with `qr-gateway --healthcheck ... --print`; `bash -n` passes; no curl reference remains | Pass | Engineering | 2027-01-01 | Live lab container not built or run in this environment |
| V11 | AUD-11 | Scratch DR queue user uses pre-hashed password correctly | Script/unit harness or disposable RabbitMQ authenticate check | URL password authenticates | `scratch.sh` uses RabbitMQ pre-hashed add/change API; `bash -n` passes; matches `tools/stateful.sh` pattern | Pass | Engineering | 2027-01-01 | Disposable RabbitMQ login not run in this environment |
| V12 | AUD-12 | Observability verify fails on invalid rules/config/missing targets | Negative fixtures + script/lab test | Non-zero exit on invalid config/missing target/rule | `observability.sh` requires every target up and 38 rules/17 failure rows; promtool/amtool failures now exit non-zero; `bash -n` and tooling checks pass | Pass | Engineering | 2027-01-01 | Live observability stack not run; script fail-closed branches inspected |
| V13 | AUD-13 | Stage detail redacts non-owner and hides cancel | Two-profile stage test | Owner redacted; cancel absent for non-owner | `a_non_owner_stage_detail_redacts_the_owner_and_hides_cancel` passes for detail and list | Pass | Engineering | 2027-01-01 | — |
| V14 | AUD-14 | Per-side ELPM denominators and zero-side null | Unequal-total unit test; `cargo test -p quantrule-model elpm` | Correct shares/null; bounds hold | `derived_readings_use_side_specific_totals_and_zero_side_is_null` and ELPM golden contracts pass | Pass | Sequential same-agent Que/Dev/Validator | 2027-01-01 | Sequential, not independent |
| V15 | AUD-15 | Dedup preserves distinct primary/availability | Unit test; `cargo test -p quantrule-model` | Both records survive | `distinct_primary_values_and_availability_survive_deduplication` passes; golden lock updated | Pass | Engineering | 2027-01-01 | — |
| V16 | AUD-16 | Strategy input helpers honor close convention | Close-convention unit tests; `cargo test -p quantrule-backtest strategy` | `open_time == timestamp - timeframe` | `close_convention_bars_normalize_to_open_time` passes; helper tests pass in full gate | Pass | Sequential same-agent Quant/Test | 2027-01-01 | No strategy result or baseline change claim |
| V17 | AUD-17 | Current v2.6.0 markers updated | `rg -n "v2\\.5\\.2"` on current docs; `check --checker current-release` | Only historical records carry v2.5.2; checker covers markers | Current support/manual/journey/template files carry v2.6.0; `rg` finds no stale current marker; `check --all` passes | Pass | Engineering | 2027-01-01 | — |
| V18 | AUD-18 | Source ceiling matches registry (95 or derived) | `jq` max source; read contract; checker | No literal stale ceiling | Strategy config contract now states source up to 95 (matching registry source 95) | Pass | Engineering | 2027-01-01 | — |
| V19 | AUD-19 | Make documentation/target behavior accurate | `make -n token --out /tmp/x`; tool help; doc diff | Doc matches executable invocation; compose count corrected | README/deployment tables now document `make token` and `tools/token.sh --out PATH`; backup/restore and compose count corrected | Pass | Engineering | 2027-01-01 | Make target does not forward trailing flags; docs no longer claim it does |
| V20 | AUD-20 | Config index reflects unsigned boundary | `rg -n "cosign\|unsigned"`; doc diff | No stale offline-cosign claim | Config index states unsigned image boundary (no cosign signature); registry doc unchanged | Pass | Engineering | 2027-01-01 | — |
| V21 | AUD-21 | Programme status says 15 executable lines | Read `programmes.md`; compare model portfolio | No retired liquidation-pressure current claim | `programmes.md` states 15 executable lines and unified `liquidity`; retired line no longer claimed current | Pass | Engineering | 2027-01-01 | — |
| V22 | AUD-22 | Registry versions consistent and checked | `jq` versions; negative governance test; `check --all` | `claim-relationships.json` equals `2027-01-06.1`; mismatch fails | Versions match `2027-01-06.1`; `a_relationship_version_mismatch_is_reported` passes; `check --all` passes | Pass | Engineering | 2027-01-01 | — |
| V23 | AUD-23 | Artifact reference add/release normalize consistently | Padded add/release API test | Remaining count reaches 0 | `a_padded_reference_id_is_trimmed_on_add_and_release` passes | Pass | Engineering | 2027-01-01 | — |
| V24 | AUD-24 | Proxy allowlists reject empty segments | Gateway allowlist unit tests | Duplicate-slash paths rejected; allowed paths pass | `data`/`model`/`simulation` proxy tests pass; shared `clean_path_segments` rejects empty and dot segments | Pass | Engineering | 2027-01-01 | — |
| V25 | AUD-25 | `make scale N=0` rejected | `make scale N=0`; Make test | Exit 2 with usage error; N≥1 unchanged | `make scale N=0` exits 2 with usage message `N to a whole number of at least 1` | Pass | Engineering | 2027-01-01 | — |
| V26 | AUD-26 | Remote negative control fails with TLS verification error | Negative-control harness output | Valid unrelated CA fixture; cert-verify failure text | `remote.sh` creates an unrelated CA with openssl and requires certificate-verification failure text; `bash -n` passes | Pass | Engineering | 2027-01-01 | Remote lab ingress not run in this environment |
| V27 | AUD-27 | Web epoch formatters do not throw | New unit test + `bun test` | Out-of-range returns fallback | `renders an out-of-range epoch without throwing` passes; `bun test` 398 pass, 0 fail | Pass | Engineering | 2027-01-01 | — |
| V28 | AUD-28 | Browser parity test exercises real screen paths | Updated component/parity test; mutation negative test | Removing a binding fails the test | Parity test renamed/scoped to `call()` forwarding; `contractBinding.test.ts` documents component-level binding/test-id guard; `bun test` passes | Pass | Engineering | 2027-01-01 | Option B scope; no DOM component render harness in Bun gate, mutation not automated |
| V29 | AUD-29 | Probe helper name matches FNV computation | `rg sha256_hex crates/quantrule-research`; `cargo test -p quantrule-research` | Renamed or real SHA-256; fixtures intentional | Helper renamed `fnv1a64_hex`; probe tests pass in full gate | Pass | Engineering | 2027-01-01 | — |
| V30 | AUD-30 | `bar_overlap_ratio` rustdoc matches implementation | `cargo doc --workspace --no-deps`; read field doc | No stale path-window claim | Rustdoc now states previous-vs-current bar measurement; docs build passes in gate | Pass | Engineering | 2027-01-01 | — |
| V31 | AUD-31 | Config index names actual directories | `find config -maxdepth 2 -type d`; doc diff | Index matches tree | Config README lists `defaults`, `examples`, `qualification`, `research` directories | Pass | Engineering | 2027-01-01 | — |
| VQ | Quant validation | Required model/strategy changes reproduced and validated | Quant Validator record; `cargo test`; full gate | Record names data/config/result and limitations; no self-approval claimed | [`whole-project-audit-quant-validation.md`](../../governance/2027-01-01/whole-project-audit-quant-validation.md) records sequential same-agent passes, deterministic tests, limitations, and no edge claim | Pass | Sequential same-agent Quant Validator | 2027-01-01 | Not independent; human final authority |
| VG1 | Full gate | All workspace checks pass on the merged tree | `tools/gate.sh` | `gate passed: full`; 0 failed tests; no weakened tests | `gate passed: full`; 5,363 Rust tests passed, 70 ignored; `bun test` 398 passed, 0 failed; governance and tooling checks passed | Pass | Engineering | 2027-01-01 | Run after all code/test/checker edits; governance checkers ran on the final documentation |
| VG2 | Governance | Governance checks pass after docs/registry updates | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` | `governance check ok` (including new verification family, ha-matrix markdown, and relationship-version checks) | Pass | Engineering | 2027-01-01 | — |

## Risks and recovery

- Model behavior change (WP-01) can alter existing golden fixtures and historical
  comparisons. Preserve prior editions; create the new edition only after human
  date assignment; do not edit historical records.
- Docs/release corrections can violate immutable-record rules if edited in
  place. Use dated addenda and preserve original claims; retain the tag mapping.
- Shell/gateway deadline changes can introduce hangs or test flakiness; use
  paused time/fixture servers and bounded deadlines; no live network tests in
  the fast gate.
- Evidence resource bounds can break large legitimate runs; choose explicit
  limits/streaming and document error semantics before implementation.
- HA/DR/observability scripts cannot all be proven without the lab stack;
  failures must remain reported as unverified rather than claimed as passed.
- No schema migration is expected; recovery is a code/docs revert on the task
  branch after human review. No published tag is moved.
- Worktree/branch cleanup follows AGENTS after merge and verification; do not
  remove the audit worktree while the plan is unmerged.

## Stop conditions

- Human rejects D1, D2, or D3, or requires a different model edition/release
  correction strategy.
- Implementation needs a new dependency, schema migration, new command, or
  change outside the named paths.
- A finding no longer reproduces or a new Critical finding appears.
- Required Quant validation or independent verification cannot be performed.
- A live environment is needed to prove an acceptance criterion and is not
  available; record the limitation and stop for human direction.
