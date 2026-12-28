# Volume Profile and Fibonacci Model Change — Execution Plan

- Status: In Review (PR #1848 and remediation PR #1849 merged; post-merge audit remediation on `fix/volume-profile-fibonacci-audit-remediation`)
- Date: 2026-12-28 (UTC); model edition freeze date `2026-12-30` (UTC)
- Issue: unassigned (agreed slug `volume-profile-fibonacci`)
- Claim type: Behaviour Claim
- Owner: Orchestrator
- Workflows: Model Change + Execution Plan
- Approved: Human, 2026-12-28 (UTC), instructions `aproved follow your recomendations`, `aprove proceed`, and `aprove proceed` for post-merge audit remediation
- Plan path: `docs/execution-plans/2026-12-28/volume-profile-fibonacci.md`
- AI log: `docs/ai-transparency-log/2026-12-28/volume-profile-fibonacci.md`

## 1. Intent

Replace the shallow rolling volume profile and single-leg Fibonacci
retracement with causal, deterministic, rule-pure measurements: range-aware
volume allocation, developing session and composite profiles, HVN/LVN nodes,
bounded naked-POC tracking, primary and secondary Fibonacci legs, extensions,
confluence, lifecycle invalidation, and confirmed reaction/break events. Freeze
the result as `model:price-core@2026-12-30` / registry `2026-12-29.2` with new
claims left `pending`; no edge or baseline is accepted.

## 2. Scope

- In-place revision of indicators `volume_profile` (12) and `fibonacci` (48),
  their readings, events, fixed parameters, and implementation revisions.
- New volume-profile events: `signal.profile_va_acceptance`,
  `level.profile_hvn_test`, `level.profile_lvn_test`,
  `level.profile_session_poc_test`, `level.profile_session_va_break`,
  `signal.profile_session_va_acceptance`, `level.profile_naked_poc_test`.
- New Fibonacci events: `level.fib_extension_test`, `signal.fib_reaction`,
  `level.fib_break`, `level.fib_invalidation`, `level.fib_confluence_test`.
- Twelve fixed parameters, twelve appended validation claims
  `CLM-0451`..`CLM-0462`, contracts/relationships, generated registry table,
  verification manifest/matrices, labels, model golden fixtures, model identity,
  simulation entry pins, changelog, and docs.
- New focused unit/integration tests for formulas, events, causality,
  determinism, edge cases, session/composite/naked-POC behavior, and Fibonacci
  extensions/confluence/invalidation.
- Non-goals: strategy rules, validation runs, edge/baseline claims, new data
  sources, dependencies, commands, endpoints, migrations, or UI features.

## 3. Decisions

| ID | Decision | Consequence |
|---|---|---|
| D1 | Revise indicators 12 and 48 in place | New frozen edition; prior editions and baselines remain history |
| D2 | Uniform within-bar range allocation | Transparent reconstructed OHLCV profile with conservation tests |
| D3 | Full scope set: rolling, London session developing, 3-session composite, HVN/LVN, naked POC | Causal scoped outputs and bounded retention |
| D4 | Fibonacci primary + minor secondary legs, 1.272/1.618/2.618 extensions, confluence within 0.25 ATR | Deterministic multi-level measurement; no repainting |
| D5 | New claims stay pending; no model baseline acceptance | Research validation remains a separate workflow |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | Worktree and plan | Dedicated worktree/branch and plan/AI log exist | `git worktree list`, `git status --short --branch` | `quant-rule--volume-profile-fibonacci` on `feat/volume-profile-fibonacci` | Worktree and branch created; plan and AI log written | Pass | Sequential AI review (not independent) | 2026-12-29 | |
| V02 | Volume profile formula | Range allocation, POC/VA, session/composite, HVN/LVN, naked POC | `cargo test -p quantrule-model --test profile_fibonacci_extended` | Focused profile tests pass | 4 focused tests passed: allocation, session/composite, naked-POC event, Fibonacci extensions/legs | Pass | Sequential AI Quant Developer | 2026-12-29 | |
| V03 | Volume events | Seven new events construct with one-occurrence policy and re-arm | `cargo test -p quantrule-model --lib profile_fib_extended`, `event_validation::one_occurrence_is_recorded_once` | Row construct tests and occurrence uniqueness pass | 16 focused unit tests passed; occurrence uniqueness passed after duplicate suppression | Pass | Sequential AI Quant Developer | 2026-12-29 | |
| V04 | Fibonacci formula/events | Secondary leg, extensions, confluence, invalidation, reaction/break timing | `cargo test -p quantrule-model --test profile_fibonacci_extended`, focused event tests | Formula, causality, and confirmation-bar tests pass | Focused tests passed; reaction occurred at test bar and available at confirmation bar | Pass | Sequential AI Quant Developer | 2026-12-29 | |
| V05 | Model tests | All model unit/integration tests including goldens, edge, property | `cargo test -p quantrule-model --no-fail-fast` | All pass | All model tests passed after deliberate golden regeneration | Pass | Sequential AI Test Engineer | 2026-12-29 | |
| V06 | Registry and claims | Registry `2026-12-29.2`, 88 indicators, 187 active events, 462 claims, 166 parameters | `qr-governance registry --write`, `check --checker registry`, `validation`, `claims`, `contract` | Governance checks pass | Registry and all listed checks passed | Pass | Sequential AI review (not independent) | 2026-12-29 | |
| V07 | Contracts and relationships | Contracts/relationships align with registry and immutable claims | `qr-governance check --checker model-contracts` | Check passes | Passed after owner/relationship alignment and manifest hash update | Pass | Sequential AI review (not independent) | 2026-12-29 | |
| V08 | Verification evidence | Every active indicator/event has required evidence map and generated matrices | `qr-governance verification build`, `check --checker verification`, `verification-matrix` | Build writes and checks pass | `verification build` wrote 88 indicators/187 events; checks passed | Pass | Sequential AI Test Engineer | 2026-12-29 | |
| V09 | Labels and docs | Generated labels and current docs agree with registry | `qr-governance labels generate --write`, `check --all` | `governance check ok` | `governance check ok` with updated model/registry references | Pass | Sequential AI review (not independent) | 2026-12-29 | |
| V10 | Identity and golden lock | New edition/registry pins, lock digest, simulation criteria, service goldens | `check --checker model-identity`, app/backtest-service tests | Identity check passes; deliberate golden digests updated | Passed; lock updated; v5 digest `sha256:8346d6ae…`; coupled digest `sha256:55257f04…` | Pass | Sequential AI Release verifier | 2026-12-29 | |
| V11 | Formatting and lints | Format and clippy clean | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` | No warnings | Formatting applied; clippy passed with `-D warnings` | Pass | Sequential AI review (not independent) | 2026-12-29 | |
| V12 | Full workspace tests | All workspace tests pass | `cargo test --workspace --no-fail-fast` | All targets pass | Workspace tests passed after deliberate golden/identity updates; no failures | Pass | Sequential AI Test Engineer | 2026-12-29 | |
| V13 | Full gate | `tools/gate.sh` full gate green | `tools/gate.sh` | `gate passed: full` | `gate passed: full` with fmt, clippy, workspace tests, rustdoc, governance, web checks, and build | Pass | Sequential AI Release verifier | 2026-12-29 | |
| V14 | Validation record | Quant Validator record and residual-risk disclosure | `docs/reports/2026-12-29/volume-profile-fibonacci-model-change-validation.md`; sequential same-agent pass disclosed | Record present; no independent review claimed | Record written; commands and limitations recorded; human review remains required | Pass | Sequential AI Quant Validator (not independent) | 2026-12-29 | Independent review not claimed |
| V15 | PR and cleanup | Authorized PR, CI, human acceptance, worktree/branch cleanup after merge | `gh pr view 1848`, worktree check | PR open and clean after merge | PR #1848 merged; original worktree and branch removed; remediation worktree is `quant-rule--volume-profile-fibonacci-fix` | Pass | Sequential AI review (not independent) | 2026-12-28 | Remediation follow-up pending human-authorized commit/PR |

## 4. Risks and stop conditions

New outputs change model artifacts and require a new edition; old editions and
accepted baselines remain frozen and are not comparable to the new outputs.
Claims remain pending; no strategy, edge, or baseline claim is made. Stop if the
full gate fails, a golden changes unexpectedly, or a scope/dependency decision
outside this plan is needed.

## 5. Remediation verification checklist (2026-12-28 UTC)

This pass was performed in `../quant-rule--volume-profile-fibonacci-fix` on branch
`fix/volume-profile-fibonacci-remediation`. Reviewer is the sequential AI pass
(not independent); human acceptance and an independent Quant Validator pass
remain pending.

| ID | Verification item | Evidence / command | Observed result | Status |
|---|---|---|---|---|
| V-01 | Plan and AI log | plan + AI log present and updated | Plan and AI log updated for the remediation pass | Pass |
| V-02 | Worktree/branch discipline | `git worktree list`, `git status --short --branch` | Dedicated fix worktree/branch; main clean | Pass |
| V-03 | Contract completeness | `docs/model/2026-12-30/volume-profile-fibonacci.md` + price-core link | Full formulas, parameters, outputs, availability, events, lifecycle, edge cases documented; price-core linked | Pass |
| V-04 | Registry consistency | `qr-governance registry --write`; `check --all` | Registry check passed after formula/label updates | Pass |
| V-05 | Claim immutability/coverage | `qr-governance check --all` | 462 claims unchanged; 12 new claims pending; checks passed | Pass |
| V-06 | Contract evidence | `check --checker model-contracts` | `governance check ok` | Pass |
| V-07 | Verification evidence map | row test fix + new unit/integration tests; checks | `fib_secondary_500` row column restored; 12 new event/feature tests added; checks passed | Pass |
| V-08 | Allocation conservation | `allocation_conserves_total_volume` | Sum equals total within 1e-9 across 1/2/3/7/24 bins | Pass |
| V-09 | Profile structure | unit profile tests + `profile_session_golden` | POC/VA/HVN/LVN/session/composite/naked POC and 96-row multi-session golden (80 composite rows, retention 10) | Pass |
| V-10 | Volume event semantics | `cargo test -p quantrule-model --lib profile_fib_extended` | 25 focused tests passed: acceptance inside/available rule, ATR suppression, re-arm, naked-POC once | Pass |
| V-11 | Volume causality | `profile_and_fibonacci_outputs_are_causal_and_deterministic` | Prefix and mutated-future outputs/events unchanged before cutoff | Pass |
| V-12 | Volume determinism/edges | contract suite (9 tests) | Repeated runs identical; empty/single/short/zero-range/zero-volume/missing-volume/ties/session/24h/partial/retention covered | Pass |
| V-13 | Fibonacci formulas | unit formula test + contract suite | Retracements/extensions/up/down/nearest formulas match expected values | Pass |
| V-14 | Fibonacci legs/confirmation | contract suite + prefix causality | Confirmed pivots only; primary/secondary independent; no future effect | Pass |
| V-15 | Fibonacci confluence | unit confluence/nearest tests + contract suite | Single-linkage tolerance, arithmetic mean, count >= 2, lower tie, active-primary gate tested | Pass |
| V-16 | Fibonacci lifecycle | invalidation tests + unit invalidation identity test | Origin/levels all null on invalidation; one event per leg; supersession not an event | Pass |
| V-17 | Fibonacci reaction timing | reaction window/cancel unit tests | occurred at test bar, available at confirmation, window boundary 3 bars, cancellation on invalidation | Pass |
| V-18 | Fibonacci determinism/edges | contract suite + existing edge tests | Missing ATR suppression, short/missing pivots, zero-span, equal-distance tie, deterministic repeats covered | Pass |
| V-19 | Purity/layer boundaries | `qr-governance check --all` (`structure`, `file-size`, module docs) | `governance check ok`; pure arithmetic, limits respected | Pass |
| V-20 | Model edition identity | `check --checker model-identity`; lock digest | Lock updated after audit remediation to `sha256:789c985f…`; identity checks pass | Pass |
| V-21 | Labels/client parity | `labels generate --write`; web and shell generated tables | New event labels and `fib_leg_states` / `FIB_LEG_STATES` / `fib_leg_state_label` generated | Pass |
| V-22 | Artifact/bundle integration | artifact tests; `check --all`; model-service oracle | New columns/rows serialize; headers unique; provenance keys present; oracle updated to `sha256:b9641042…` | Pass |
| V-23 | Simulation entry pins | workspace tests | Simulation identity/entry tests passed in full gate | Pass |
| V-24 | Backtest reproducibility | workspace tests; golden updates | Existing reproducibility tests passed; coupled digest updated to `sha256:57e32c71…`; v5 `sha256:4f9b979a…` | Pass |
| V-25 | Docs/generated matrices | `qr-governance check --all`; `doc-length` | Generated tables current; counts/stale prose fixed; check passed | Pass |
| V-26 | Changelog/AI log | Review of `CHANGELOG.md`, AI log, validation report | Unreleased entry present; AI log and validation record document remediation and limitations | Pass |
| V-27 | Formatting/lints/tests | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; workspace tests | Clean; all workspace tests passed in full gate | Pass |
| V-28 | Full gate | `tools/gate.sh` | `gate passed: full` with fmt, clippy, tests, rustdoc, governance, web checks/build | Pass |
| V-29 | Quant Validator reproduction | Separate reviewer/session reproduction | Separate subagent session reproduction completed; same model family disclosed; see `docs/reports/2026-12-28/volume-profile-fibonacci-revalidation.md`; D-01 fixed after report | Pass |
| V-30 | Final review | Full diff and scope review | Diff limited to remediation, tests, fixtures, docs, generated labels | Pass |
| V-31 | PR/approval gates | Commit/PR/checks/human review | PR #1849 merged and human authorization recorded | Pass |
| V-32 | Post-merge cleanup | Cleanup after authorized merge | Original and remediation worktrees/branches removed | Pass |


## 6. Post-merge audit remediation checklist (2026-12-28 UTC)

This pass runs in `../quant-rule--volume-profile-fibonacci-audit-remediation`
on branch `fix/volume-profile-fibonacci-audit-remediation`. Reviewer is the
sequential AI pass (not independent); independent Quant Validator review and
PR approval remain pending.

| ID | Verification item | Evidence / command | Observed result | Status |
|---|---|---|---|---|
| V-33 | VAH/VAL band-entry re-arm | `cargo test -p quantrule-model --lib profile_fib_extended` | Previous-bar high/low predicates used; new VAH and VAL re-arm regression tests pass (27 focused tests) | Pass |
| V-34 | Event config propagation | `cargo test -p quantrule-model --test scoped_domain_artifacts extended_configuration_reaches_the_fibonacci_reaction_window` | New `ExtendedEventConfig` setters wired from `ExtendedConfig`; scoped reaction-window regression passes | Pass |
| V-35 | Current edition pins and docs | `cargo test -p quantrule-app --lib config::tests::the_example_config_loads_and_resolves`; `rg 2026-12-29 config/examples` | Seven example configs, README contract link, roles reference, and test expectation updated to 2026-12-30 | Pass |
| V-36 | Verification evidence map | `verification build --root .`; `check --all` | New contract, golden, formula, and edge tests recorded; 88 indicators and 187 events regenerated | Pass |
| V-37 | Golden fixture and lock | `event_validation` regeneration and diff review; `check --checker model-identity` | Only eight added VAH/VAL events (codes 31 and 32); model golden lock `sha256:789c985f…` | Pass |
| V-38 | Formatting, tests, full gate | `cargo fmt --all -- --check`; `tools/gate.sh` | `gate passed: full` with fmt, clippy, workspace tests, rustdoc, governance, and web checks/build | Pass |
| V-39 | Independent Quant Validator | Separate reviewer reproduction | Separate agent-session reproduction performed (`docs/reports/2026-12-28/volume-profile-fibonacci-revalidation.md`); same model family disclosed; no blocking defect after D-01 fix | Pass |
