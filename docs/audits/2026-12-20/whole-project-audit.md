# Whole-Project Audit — 2026-12-20

- Date: 2026-12-20 (UTC)
- Baseline: `44083428` (`440834289d5aed4d890526162e9e85be5251e27b`) on `main`
- Status: Published; all four findings `Verified` on 2026-12-20
- Scope: whole QuantRule repository at the baseline above; read-only audit
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md)
- Format: [Audits README](../README.md)

The audit did not modify code, tests, issues, pull requests, or Git history. No prior audit or refactor records were used as evidence; every finding comes from inspection of the current tree.

## Baseline checks

| Check | Observed result |
|---|---|
| `cargo fmt --all -- --check` | Pass (exit 0) |
| `CARGO_TARGET_DIR="$PWD/target/audit" cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` (exit 0) |
| `CARGO_TARGET_DIR="$PWD/target/audit" cargo clippy --workspace --all-targets` | Pass (exit 0, no warnings) |
| `CARGO_TARGET_DIR="$PWD/target/audit" cargo test --workspace --no-fail-fast` | All suites `ok`; 4689 passed, 0 failed, 55 ignored (including opt-in Postgres tests) |

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-20-01 | Major | workflow | Simulation entry identity pins a retired model/registry and refuses current bundles | `grep -n "ENTRY_MODEL_VERSION\|ENTRY_REGISTRY_VERSION\|bundle.model_version" crates/quantrule-simulation-service/src/criteria.rs` → lines 52, 54, 425–430; `crates/quantrule-model/src/lib.rs:45`; `crates/quantrule-app/src/artifact/model_bundle/simulation.rs:70–85`; `docs/architecture/http-api.md:169`; `docs/workflows/simulation-research.md:63`; `docs/workflows/templates/simulation-run.md:6–7` | Current model bundles carry `model:price-core@2026-12-13` and registry `2026-12-17.2`; simulation create rejects them with `400 simulation.mark_invalid`, breaking the supported simulation workflow. Tests pass because fixtures pin the old tuple. | A Align constants/fixtures/docs to current identity / B validate against current model contract and registry version / C document legacy-only admission | A | Integration test creates a bundle with current model and `REGISTRY_VERSION` and gets `201`; legacy tuple refused; simulation crate tests pass | Verified | #1749, #1752 | [plan](../../execution-plans/2026-12-20/whole-project-audit-remediation.md) |
| AUD-2026-12-20-02 | Minor | docs | README links the retired 2026-12-12 price-core contract as current | `grep -n "docs/model/2026-12-12/price-core\|Model:" README.md docs/model/README.md` → `README.md:420`, `docs/model/README.md:4`; `docs/model/README.md:14` names `2026-12-13/price-core.md` as current | A reader following the README lands on a superseded contract and can derive the wrong model identity/registry assumptions. | A Update the link to `docs/model/2026-12-13/price-core.md` / B Link to `docs/model/README.md` as the canonical current-contract index | A | `grep -n "Current model contract" README.md` points to the existing current path; governance link check passes | Verified | #1749, #1752 | [plan](../../execution-plans/2026-12-20/whole-project-audit-remediation.md) |
| AUD-2026-12-20-03 | Minor | backtest | Public `ClaimCompositeConfig::new_with_lookup` can panic despite returning `Result` | `nl -ba crates/quantrule-backtest/src/strategy/claim.rs \| sed -n '321,365p;464,512p'` → line 360 `.expect("validated claim")`, second lookup at 360 after lookup at 481; public constructor at 321–327 | A stateful caller lookup that returns `Some` first and `None` second panics the library instead of returning `StrategyConfigError::ClaimUnregistered`; violates the no-panic library contract and the `.expect` ban. Production `new()` uses the immutable registry, limiting exposure. | A Return validated claim metadata from validation and reuse it / B Replace second lookup with `ok_or(StrategyConfigError::ClaimUnregistered)?` | A | Regression test with first-call-`Some`/second-call-`None` lookup returns `Err(ClaimUnregistered)`; backtest tests pass | Verified | #1750, #1753 | [plan](../../execution-plans/2026-12-20/whole-project-audit-remediation.md) |
| AUD-2026-12-20-04 | Minor | store | Library test doubles retain 39 `.expect()` lock unwraps forbidden by the library error contract | `cargo clippy -p quantrule-runtime --lib --no-deps -- -D clippy::expect_used -D clippy::unwrap_used` → 34 sites; same for `quantrule-data-service` → 3, `quantrule-evidence-service` → 2; examples: `crates/quantrule-runtime/src/client/artifacts.rs:93`, `crates/quantrule-data-service/src/catalog.rs:236`, `crates/quantrule-evidence-service/src/runs/memory.rs:286` | The in-memory clients/stores are compiled library code outside `#[cfg(test)]`. A poisoned mutex panics the thread instead of returning an explicit error; violates `AGENTS.md` section 3. | A Gate the test doubles behind test-support configuration / B Handle lock poisoning explicitly (`PoisonError::into_inner` with rationale or `ClientError`/`StoreError` mapping) / C Narrowly document an approved exception | B | The three-crate clippy command above passes from a clean target dir; affected crate tests pass | Verified | #1751, #1754, #1755, #1756 | [plan](../../execution-plans/2026-12-20/whole-project-audit-remediation.md) |

## Finding details

### AUD-2026-12-20-01 — Simulation entry identity rejects current model bundles

- Expected invariant: A simulation run is created from a recorded model bundle of the current model edition. The current model is `model:price-core@2026-12-13` with registry version `2026-12-17.2` (`docs/model/README.md:4–5`, `docs/architecture/http-api.md:169`). The model-bundle writer stamps the run configuration's model identity and `quantrule_model::REGISTRY_VERSION` into bundle provenance (`crates/quantrule-app/src/artifact/model_bundle/simulation.rs:70–85`; `crates/quantrule-model/src/lib.rs:41–45`).
- Observed: The simulation service accepts only the retired tuple. `crates/quantrule-simulation-service/src/criteria.rs:52` sets `ENTRY_MODEL_VERSION = "model:price-core@2026-12-12"` and line 54 sets `ENTRY_REGISTRY_VERSION = "2026-12-12.2"`. `ensure_entry_identity` (lines 424–433) rejects every other bundle, and `crates/quantrule-simulation-service/src/routes/runs.rs:221–222` maps that rejection to `ErrorCode::SimulationMarkInvalid` (HTTP 400). Defaults and examples use `model:price-core@2026-12-13` (`config/defaults/README.md:12`, `config/examples/verify-mini/run.json:4`). The bundle writer sets `model_version` from `model_id` and `registry_version` from `quantrule_model::REGISTRY_VERSION` (`2026-12-17.2`). Therefore a current recorded model bundle fails `simulation create`.
- Documentation conflicts with the service and with itself: `docs/architecture/http-api.md:169` states that create refuses a bundle unless it is `model:price-core@2026-12-13`/`2026-12-17.2`, while `docs/workflows/simulation-research.md:63` and `docs/workflows/templates/simulation-run.md:6–7` still say `2026-12-13`/`2026-12-13.1`; the service enforces `2026-12-12`/`2026-12-12.2`.
- Why the test suite passes: simulation fixtures and assertions encode the stale tuple instead of using a bundle produced by the current writer: `crates/quantrule-simulation-service/tests/common/mod.rs:704–705`, `crates/quantrule-simulation-service/src/bundle.rs:374–375`, `crates/quantrule-simulation-service/src/research.rs:889–890`, `crates/quantrule-simulation-service/tests/simulation_identity.rs:140–141`, and `crates/quantrule-simulation-service/tests/concurrency.rs:40–41,413–419`. The passing `simulation_identity` suite therefore proves the old pin, not the current contract.
- Root cause: The identity contract moved from `2026-12-12`/`2026-12-12.2` to `2026-12-13`/`2026-12-17.2`, but the simulation admission constants, fixtures, assertions, workflow text, and template were not migrated. Tests mirror the constants rather than the model writer/registry.
- Impact: The supported chart-first simulation workflow cannot start from a currently recorded model bundle; it fails closed at create with `simulation.mark_invalid`. No silent artifact or data corruption was observed, but the workflow is blocked and the passing tests and docs obscure it.
- Affected contracts/docs: `quantrule.simulation` create contract, `docs/architecture/http-api.md` paragraph at line 169, `docs/workflows/simulation-research.md` section 4, `docs/workflows/templates/simulation-run.md`, simulation integration and unit fixtures.
- Dependencies: None for option A. Option B changes the admission rule and needs the same contract decision as a model-edition policy. Option C conflicts with the current model baseline and HTTP contract unless the human explicitly chooses legacy-only simulation.
- Effort: Small for option A (constants, fixtures, assertions, workflow/template text, one current-identity integration test); Medium for option B (validate against the current model contract and registry metadata).

#### Options

A. Update `ENTRY_MODEL_VERSION`/`ENTRY_REGISTRY_VERSION`, every simulation fixture/assertion, the simulation workflow, and the template to the current `model:price-core@2026-12-13`/`2026-12-17.2`; add a test that starts from the current bundle writer output and keeps foreign/legacy identities rejected.
B. Replace the hard-coded tuple with contract-based validation: accept the current executable model line and require the bundle registry version to equal `quantrule_model::REGISTRY_VERSION`, with explicit errors for mismatched model or registry; update fixtures and docs. This avoids another hard-coded drift when the model edition advances.
C. Keep simulation intentionally pinned to `model:price-core@2026-12-12`/`2026-12-12.2` and update the HTTP contract, workflow, template, and tests to state legacy-only admission and how to obtain a compatible bundle. This requires a human decision because it diverges from the documented current-bundle workflow.

#### Recommendation

A. The model identity and registry version are already declared in the model index, HTTP contract, defaults, and bundle writer; the smallest correct fix aligns the service and tests to that existing contract. Option B is the better follow-up if simulation must survive future model editions.

#### Verification

Add an integration test in `crates/quantrule-simulation-service/tests/simulation_identity.rs` using a bundle whose provenance has `model_version = model:price-core@2026-12-13` and `registry_version = quantrule_model::REGISTRY_VERSION`; `POST /simulation/runs` must return `201`, and the run detail must echo both values. Keep a test that a different model or registry tuple returns `simulation.mark_invalid`. Run `cargo test -p quantrule-simulation-service` and `qr-governance check --all`, and update the workflow/template/HTTP references to one identity. The existing full workspace test pass is not closure evidence because its simulation fixtures pin the stale tuple.

#### Links

None. Potential remediation references: `docs/architecture/identity-and-naming.md`, `docs/model/README.md`.

### AUD-2026-12-20-02 — README links the retired 2026-12-12 price-core contract as current

- Expected invariant: A table row labelled “Current model contract” points to the current contract named by `docs/model/README.md` (`2026-12-13/price-core.md` for `model:price-core@2026-12-13`, registry `2026-12-17.2`).
- Observed: `README.md:420` links `docs/model/2026-12-12/price-core.md` and labels it `Current model contract`. `docs/model/README.md:4` names the current model as `model:price-core@2026-12-13`, line 5 names registry `2026-12-17.2`, and line 14 points the current `price-core` contract row to `2026-12-13/price-core.md`. The 2026-12-12 file exists but identifies `model:price-core@2026-12-12` and registry `2026-12-12.2` on its lines 3–5.
- Root cause: The README link was not updated when the model edition advanced on 2026-12-13; the link has remained at the older dated path.
- Impact: A human or agent following the README reaches a superseded model contract and may use the retired identity or indicators. This is a documentation navigation defect; no runtime behavior is changed.
- Affected contracts/docs: `README.md` documentation table, `docs/model/README.md` current index.
- Dependencies: None.
- Effort: Trivial (one line), or a small index-link change if option B is selected.

#### Options

A. Change the link label and URL to `docs/model/2026-12-13/price-core.md`.
B. Point the row to `docs/model/README.md` so the canonical model index owns the current-contract path and remains stable across dated editions.

#### Recommendation

A. It matches the existing direct-contract row and fixes the stale path with the smallest change; option B is reasonable if the README should avoid dated links in future.

#### Verification

`grep -n "Current model contract" README.md` shows the existing current path, and `qr-governance check --all` passes the link check. Do not rewrite historical dated references under `docs/`.

#### Links

None.

### AUD-2026-12-20-03 — Public `ClaimCompositeConfig::new_with_lookup` can panic despite returning `Result`

- Expected invariant: Library code returns explicit errors and does not use `unwrap`/`expect` (`AGENTS.md` section 3). A constructor returning `Result<Self, StrategyConfigError>` must not panic on caller-supplied input.
- Observed: `crates/quantrule-backtest/src/strategy/claim.rs:321–327` exposes public `new_with_lookup` taking `lookup: &dyn Fn(&str) -> Option<&'static ClaimMeta>`. In the entry loop, `validate_condition(condition, lookup)?` calls `lookup(event.claim_id)` at line 481 and returns `ClaimUnregistered` if absent. The loop then calls `lookup(event.claim_id).expect("validated claim")` at line 360. Because the closure is caller-supplied and `Fn` can have interior mutability, the second call can return `None` even though the first succeeded, causing a panic. The same `.expect` is also a direct violation of the library `.expect` ban.
- Root cause: The constructor performs a second lookup solely to recover metadata already retrieved during validation, assuming the lookup is pure and stable.
- Impact: A workspace caller that supplies a stateful or externally changing claim lookup can trigger a panic in the strategy configuration library instead of an error. The production `ClaimCompositeConfig::new()` path uses the compiled immutable registry, so the current production configuration path is unlikely to trigger it; severity is limited accordingly.
- Affected contracts/docs: `quantrule-backtest` strategy configuration API, `AGENTS.md` section 3 error contract.
- Dependencies: None.
- Effort: Small (have validation return the validated metadata or replace the second lookup with an explicit error; add a regression test).

#### Options

A. Refactor `validate_condition` to return the validated `ClaimCondition` together with its matched `ClaimMeta` reference, and use that metadata at the direction check so there is only one lookup.
B. Keep the existing helper signature and replace line 360 with `lookup(event.claim_id).ok_or(StrategyConfigError::ClaimUnregistered)?`, returning the existing error instead of panicking.

#### Recommendation

A. It removes the duplicate lookup and the time-of-check/time-of-use assumption, while preserving the existing error behavior; B is an acceptable minimal fix.

#### Verification

Add a unit test in `crates/quantrule-backtest/src/strategy/claim.rs` whose lookup closure returns `Some(meta)` on the first call and `None` on the next, and assert `ClaimCompositeConfig::new_with_lookup(...)` returns `Err(StrategyConfigError::ClaimUnregistered)` without panicking. Run `cargo test -p quantrule-backtest` and confirm no non-test `.expect(` remains in `crates/quantrule-backtest/src/strategy/claim.rs`.

#### Links

None.

### AUD-2026-12-20-04 — Library test doubles retain 39 `.expect()` lock unwraps

- Expected invariant: Library crates use explicit errors and do not use `.expect`/`.unwrap`; test-only code is either under `#[cfg(test)]` or does not bypass the error contract (`AGENTS.md` section 3).
- Observed: Running the strict Clippy lints from a clean target reports 39 production-library sites (excluding `build.rs`, the binary-only governance crate, and the separate `claim.rs` site in AUD-2026-12-20-03):
  - `crates/quantrule-runtime/src/client.rs` (16 sites in `MemoryDataClient`: lines 581, 589, 597, 605, 614, 630, 651, 666, 680, 713, 728, 739, 757, 776, 798, 822);
  - `crates/quantrule-runtime/src/client/artifacts.rs:93,106`, `counts.rs:127,135,142`, `evidence.rs:455,477,506,524`, `memory.rs:29,38,51,55`, `model.rs:130,141,156`, `packs.rs:86,97`;
  - `crates/quantrule-data-service/src/artifacts/memory.rs:45`, `catalog.rs:236,252`;
  - `crates/quantrule-evidence-service/src/runs/memory.rs:286`, `stage/memory.rs:89`.
  These are all `.expect(...)` calls on `std::sync::Mutex::lock()`. The in-memory clients and stores are public library types compiled outside `#[cfg(test)]`; they are used by route and worker tests. A panic in another lock holder poisons the mutex and turns subsequent calls into a panic rather than a returned client/store error.
- Root cause: The fast test doubles use `lock().expect(...)` instead of following the explicit poison handling already present in adjacent Result-returning methods (for example `crates/quantrule-runtime/src/client/evidence.rs:427–430` maps a poisoned lock to `ClientError::InvalidResponse`).
- Impact: Limited to test doubles and in-process test clients, but it violates the explicit library error/no-panic rule and can turn a test-thread panic into cascading panics or obscure error reporting. No production database or network path was observed using these in-memory stores.
- Affected contracts/docs: `AGENTS.md` section 3 (Errors), library client/store error behavior.
- Dependencies: None for option B; option A requires coordinating cross-crate test-support wiring if the doubles are removed from always-compiled library code.

#### Options

A. Gate the in-memory test doubles behind a deliberate test-support feature/configuration so they are not always-compiled library code, and update tests accordingly.
B. Replace each `.expect` with explicit poison handling: use `PoisonError::into_inner` with a comment where the test-double API is intentionally infallible, or map the poison error to the crate's existing `ClientError`/`StoreError` for Result-returning methods.
C. Add a written, narrowly scoped exception to the repository rule for these test-double lock sites; this requires a human-approved rules change and is not recommended as a code-only change.

#### Recommendation

B. It is local, preserves the existing test-double signatures, and makes poison behavior explicit without weakening the general library error rule.

#### Verification

From a clean target directory, run:

`CARGO_TARGET_DIR="$PWD/target/audit" cargo clippy -p quantrule-runtime -p quantrule-data-service -p quantrule-evidence-service --lib --no-deps -- -D clippy::expect_used -D clippy::unwrap_used`

It must exit successfully after the change, and `cargo test -p quantrule-runtime -p quantrule-data-service -p quantrule-evidence-service` must pass. The lint also reports `build.rs` and binary-crate sites outside this finding; those are not counted here because the finding scopes the library-code rule in `AGENTS.md` section 3.

#### Links

None.

## Limitations and unexamined areas

- This was a static, read-only audit of the current baseline plus formatting, governance, workspace test, and strict Clippy checks. It did not run the Docker/Compose stack, multi-host or HA tiers, or Postgres-backed tests; 55 workspace tests were reported ignored because they require opt-in infrastructure.
- `deploy/v3/evidence` is root-owned mode 700 and was unreadable; no claim is made about its contents.
- The audit did not use prior audit or refactor records as evidence and did not evaluate trading hypotheses, model profitability, or live-market behavior.
- The audit did not review every generated command table or every web UI file line by line; the governance checks reported no contract, command-count, client-parity, or link failures at this baseline.
- No code, test, issue, PR, or commit was changed by this audit. The approved plan is [whole-project-audit-remediation.md](../../execution-plans/2026-12-20/whole-project-audit-remediation.md); all four findings are `Verified` on 2026-12-20 after PRs #1752 (AUD-01/02), #1753 (AUD-03), #1754 (AUD-04), and #1756 (AUD-04 regression-guard follow-up #1755) merged and independent verification. The task worktrees and branches for #1749, #1750, #1751, and #1755 were removed; `Done` board items remain.

## Verification addendum — 2026-12-20

All four findings were independently verified as `Verified` by the Improvement Verifier on 2026-12-20 after their remediation merged to `main` at `00ffbb17`. This addendum records closure evidence and one evidence correction without rewriting the published baseline observations above.

- **Closure evidence:**
  - `AUD-2026-12-20-01` and `AUD-2026-12-20-02`: PR #1752 merged at `ae23de40` (issue #1749). Current-identity simulation admission tests and current-model workflow/template/README references passed; legacy/foreign identities remain refused.
  - `AUD-2026-12-20-03`: PR #1753 merged at `5b81310d` (issue #1750). The constructor returns `ClaimUnregistered` on an inconsistent lookup; the `.expect("validated claim")` panic path is removed.
  - `AUD-2026-12-20-04`: PR #1754 merged at `c185f158` (issue #1751) removed the 39 baseline `.expect` sites. The independent verifier returned the finding for a missing regression guard; follow-up issue #1755 / PR #1756 merged at `00ffbb17` adds 12 poison-lock tests across 11 modules in the three affected crates. After re-verification, the Improvement Verifier marked `AUD-2026-12-20-04` `Verified`.
  - Final merged-tree check on `main` at `00ffbb17`: `tools/gate.sh` passed the full gate (exit 0): formatting, workspace clippy with warnings denied, workspace tests, rustdoc with warnings denied, governance `check --all`, and Bun checks (svelte-check 0 errors/warnings; 335 passed, 0 failed; production build). Focused `cargo test -p quantrule-runtime -p quantrule-data-service -p quantrule-evidence-service poison_tests` passed all 12 poison tests.
  - Issues #1749, #1750, #1751, and #1755 are closed and `Done`; PRs #1752, #1753, #1754, and #1756 are merged and `Done` with `Behaviour Claim`. All four task worktrees and their local/remote branches were removed; `Done` board items remain.
- **Correction to baseline evidence wording for `AUD-2026-12-20-04`:** The 39 baseline `.expect` sites were 37 `Mutex::lock()` `.expect` calls and 2 `Option` `.expect("the run")` calls in `crates/quantrule-runtime/src/client/evidence.rs` at baseline lines 506 and 524. The prose in the finding above that says all 39 were lock expects is corrected here; all 39 were replaced in PR #1754. All 12 regression tests in PR #1756 poison a mutex; 11 fail against the pre-#1754 `.expect()` implementation, while the supplemental `a_poisoned_evidence_lock_returns_a_typed_claim_error` test was already passing at baseline because `MemoryEvidence::claim` mapped poison errors before #1754.
