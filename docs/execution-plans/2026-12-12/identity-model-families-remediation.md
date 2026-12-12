# Identity and Model Families Remediation — Execution Plan

- Date: 2026-12-12 (UTC)
- Status: Verified
- Claim type: Behaviour Claim
- Pull request: [#1659](https://github.com/quant-rule/quant-rule/pull/1659)
- Workflows: Execution Plan, Model Change, Change-Scope Gate, Release & Operations
- Branch: `fix/identity-model-families-remediation`
- Worktree: `quant-rule--identity-model-families-remediation`
- Original plan: `docs/execution-plans/2026-12-12/1633-identity-and-model-families.md`
- AI log: `docs/ai-transparency-log/2026-12-12/identity-model-families-remediation.md`
- Approval: human, 2026-12-12, this session
- Implementation: complete; PR #1659 merged; the two-run digest and original cleanup are recorded

## 1. Intent

Close the gaps left by the original identity and model-families work so the
original plan can be marked `Verified` without weakening an acceptance
criterion. The corrections are the model bundle's `model_version` identity,
the context-event filter rule, current-surface documentation, and the evidence
needed to prove them.

## 2. Findings

| ID | Severity | Finding |
|---|---|---|
| R-01 | High | The model service writes the registry version into `model_version`, while v5 treats the model-bundle field as the model identity. |
| R-02 | High | A context event is accepted as the sole entry condition; only diagnostics are rejected. |
| R-03 | High | The original plan is still `In Review`; its verification table is empty. |
| R-04 | Medium | The purge is inside the feature commit, not an isolated purge commit; the history file claims otherwise. |
| R-05 | Medium | Current config docs still contain legacy identities and links to purged evidence. |
| R-06 | Medium | No property tests; the generic edge suite omits the new reading columns. |
| R-07 | Low | Reading module docs point at non-existent event modules; momentum availability is too early for the slope output. |
| R-08 | Medium | The end-to-end tutorial still records the pre-change digest. |

## 3. Decisions

| ID | Decision | Status |
|---|---|---|
| D-R1 | `model_version` in `ModelBundleManifest` and `ModelObject` is the model identity; `quantrule.model-bundle` bumps to v2; the object-key segment stays the registry version. | Approved |
| D-R2 | An entry requires at least one `signal` event; `context` events may filter an entry but cannot be the sole entry. | Approved |
| D-R3 | Correct the purge history to the actual commit and counts; do not rewrite published history. | Approved |
| D-R4 | Split the family detectors under `events/extended/families/`; record the plan 7.6 path amendment. | Approved; original plan §17 records it |
| D-R5 | Pack `name` and `version` remain human labels, not identities; correct the identity doc. | Approved |
| D-R6 | Keep `model.path.window` for `drawdown_atr`; document the historical parameter name. | Approved |
| D-R7 | Add deterministic property tests without a new dependency. | Approved |
| D-R8 | Add a current digest block to the tutorial and keep the 2026-11-17 block historical. | Approved |
| D-R9 | Create this remediation plan and fill the original plan's verification table. | Approved |
| D-R10 | Run the full gate and the two-run digest; block rather than pass a check that cannot run. | Approved |

## 4. Scope

Included: model-service identity and model-bundle schema v2; context filter
enforcement; property, edge, event-golden, and v5 identity tests; momentum
availability; current-doc and purge-history corrections; plan and validation
records; full verification.

Excluded: new dependencies, history rewrite, new model families, new strategy
or edge claims, pack migration to line/date labels, port-parity golden rewrite,
live trading, release tags, and deployment.

## 5. Work breakdown

| Step | Work | Affected paths | Done when |
|---|---|---|---|
| 1 | Model bundle identity and schema v2 | `quantrule-model-service/src/{bundle,routes}.rs`, `quantrule-service-api/src/storage.rs`, `quantrule-app/src/pack/references.rs`, `quantrule-api/src/model.rs` | Manifest and object carry the identity; v1 is rejected; v5 accepts identity |
| 2 | Context filter enforcement | `quantrule-backtest/src/strategy/{event,config}.rs`, strategy tests | Context-only entry rejected; signal+context accepted |
| 3 | Property and edge evidence | `quantrule-model/tests/{family_properties,edge_cases,family_events_golden}.rs`, fixtures | New readings/events have property, edge, golden, causality, determinism evidence |
| 4 | Availability and module shape | `readings/momentum.rs`, `events/extended/families/**`, registry | Registry and code agree; reading docs name the real modules |
| 5 | Current docs and purge history | `docs/config/**`, `docs/workflows/portfolio-research.md`, `docs/registry/history.md`, `docs/architecture/{identity-and-naming,data-plane}.md` | No legacy identity or broken current evidence link |
| 6 | Plan and validation records | original plan, this plan, AI log, `CHANGELOG.md`, validation record | Every row `Pass` or approved exception |
| 7 | Full verification | workspace commands, gate, governance, digest | All green; digest reproduced twice |

## 6. Acceptance criteria

- The model bundle manifest and model object carry `model:price-core@2026-12-12` as `model_version`; a v1 bundle is rejected with a clear schema error.
- A context event cannot be the sole entry; a signal+context entry is accepted.
- Property and edge tests cover all seven new reading columns; codes 151–158 have a golden fixture.
- `momentum.availability` states the first available slope bar.
- No current config/doc contains a retired identity or links a purged file.
- `docs/registry/history.md` names the actual purge commit and counts.
- The original plan's verification table is filled and the plan is `Verified`.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `cargo doc --workspace --no-deps`, `tools/gate.sh`, and `qr-governance check --all` pass.
- The verification flow reproduces one canonical digest twice, or the row is recorded as blocked.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-V01 | Model-service identity | Manifest and object carry the model identity | `cargo test -p quantrule-model-service` | Identity in both | 16 + 1 + 4 + 5 + 2 + 1 + 8 tests passed | Pass | Test Engineer | 2026-12-12 | Includes the new identity assertions |
| R-V02 | Bundle schema v2 | Identity manifest accepted; v1 rejected | `cargo test -p quantrule-app config::run_v5` | Pass | 113 config tests passed, including the v1 rejection | Pass | Test Engineer | 2026-12-12 | `quantrule.model-bundle/v2` |
| R-V03 | Context filter | Context-only entry rejected; signal+context accepted | `cargo test -p quantrule-backtest strategy::event::tests`; `cargo test -p quantrule-app pack::strategy::tests` | Pass | 29 backtest event tests and 34 pack tests passed | Pass | Test Engineer | 2026-12-12 | Context never chooses a side |
| R-V04 | Property tests | Output length, finiteness, availability, causality, determinism | `cargo test -p quantrule-model --test family_properties` | Pass | 4 passed | Pass | Test Engineer | 2026-12-12 | Deterministic loops, no new dependency |
| R-V05 | Edge coverage | All new reading columns checked | `cargo test -p quantrule-model --test edge_cases` | Pass | 8 passed | Pass | Test Engineer | 2026-12-12 | `assert_extended_safe` includes seven columns |
| R-V06 | Family event golden | Codes 151–158 match a checked-in fixture | `cargo test -p quantrule-model --test event_validation`; family detector test | Pass | 9 passed, 1 ignored; family golden passed | Pass | Test Engineer | 2026-12-12 | Risk events have no natural fixture occurrence; golden test exercises them |
| R-V07 | Momentum availability | Slope first available at `window + slope_bars` | `cargo test -p quantrule-model momentum` | Pass | Passed; registry text updated | Pass | Test Engineer | 2026-12-12 | `momentum_atr_slope` needs 24 bars |
| R-V08 | Current docs | No old IDs or missing evidence paths | `rg`; `qr-governance check --checker research-readiness` | Pass | Checker passed; stale run-v3 and research-readiness links fixed | Pass | Test Engineer | 2026-12-12 | Historical records stay exempt |
| R-V09 | Purge history | Actual commit, counts, and recovery recorded | Read `docs/registry/history.md` | Pass | Correction recorded for `4e3bdcf9` | Pass | Test Engineer | 2026-12-12 | No history rewrite |
| R-V10 | Plan closure | Original table filled; remediation recorded | Read both plans | Pass | Original table filled; this plan records remediation | Pass | Test Engineer | 2026-12-12 | PR/cleanup gates remain |
| R-V11 | Format/lints | Clean | `cargo fmt --all -- --check`; `cargo clippy --all-targets -- -D warnings` | Pass | Both clean | Pass | Test Engineer | 2026-12-12 | Clippy compiled every target |
| R-V12 | Workspace tests | Pass | `cargo test --workspace` | Pass | All executed suites passed | Pass | Test Engineer | 2026-12-12 | Ignored tests are the documented database/benchmark gates |
| R-V13 | Docs | No warnings | `cargo doc --workspace --no-deps` | Pass | Finished without warnings | Pass | Test Engineer | 2026-12-12 | |
| R-V14 | Gate/governance | Pass | `tools/gate.sh`; `qr-governance check --all` | Pass | `gate passed: full`; governance check ok | Pass | Test Engineer | 2026-12-12 | Full gate includes web, docs, and governance |
| R-V15 | Digest | Two runs produce one canonical digest | Composed verification flow | Equal | Two runs: sha256:b2a814104f436762ba293a4d163b12f00a7c3652994a349806841f922ad8d343 | Pass | Release/Operations | 2026-12-12 | Fresh image sha256:7bdf293b1180661772601c92e11ac0899c6c6ae94d293f4e8c9c04ae44b60683; 13 artifacts, 3,875,377 bytes |
| R-V16 | Simulation | New bundle accepted; old bundle rejected | `cargo test -p quantrule-simulation-service` | Pass | All suites passed | Pass | Test Engineer | 2026-12-12 | |
| R-V17 | Port parity | Pass | `cargo test -p quantrule-simulation --test port_parity` | Pass | 6 passed | Pass | Test Engineer | 2026-12-12 | Fixture keeps historical identity by design |
| R-V18 | Cleanup | Worktree and branches removed after merge | `git worktree list`; `git branch -a` | Clean | Original worktree and branches removed | Pass | Orchestrator | 2026-12-12 | Record-only docs branch is separate |

## 8. Risks and recovery

- A model-bundle v2 change can break in-repo readers; update every reader and reject v1 with a clear error.
- Context enforcement can reject a legitimate existing pack; the current tree has no context-only entry, so stop if one appears.
- Moving detectors changes verification test names; regenerate the verification manifest and matrices.
- Published history cannot be made into an isolated purge commit; record the actual commit instead.
- If the composed digest cannot run, record the check as blocked and keep the plan `In Review`.

## 9. Stop conditions

Stop for human direction if a new dependency is required, a current strategy
requires a context-only entry, a service outside the scope cannot be updated,
the full gate fails outside this scope, the two-run digest differs, a port-parity
fixture would need rewriting, or an approved decision is contradicted.

## 10. Records

- This plan and `docs/ai-transparency-log/2026-12-12/identity-model-families-remediation.md`.
- Original plan verification table and status.
- Quant Validator addendum with no edge claim.
- `CHANGELOG.md` under `[Unreleased]`.
- PR body with the claim type, records, verification table, and risks.
