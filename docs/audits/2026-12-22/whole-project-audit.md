# Whole-Project Audit — 2026-12-22

- Date: 2026-12-22 (UTC)
- Status: Published
- Baseline: `c4092df95b71fbfbfa543ee6c1bbbdc0507fda15` (`main`, clean working tree)
- Scope: Whole repository — engine crates, services, clients, configuration contracts, registry, and documentation.
- Claim type: Problem Claim

## Method

Read-only audit of the fixed baseline above. Inspected the architecture and workflow contracts, the indicator/event registry, the engine and service implementations, the evidence-service research and run routes, and the current model and configuration documents. No code, test, issue, or pull request was modified.

Checks run on the baseline:

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | Pass |
| `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |
| `CARGO_TARGET_DIR="$PWD/target/gate" cargo test --workspace --no-fail-fast` | Pass (4,889 passed, 0 failed) |
| `CARGO_TARGET_DIR="$PWD/target/gate" cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | Pass |
| `cd apps/web && bun run check && bun test && bun run build` | Pass (353 tests, 0 failed; svelte-check clean) |

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-22-01 | Major | model | Choppiness index is gated by the 20-bar path window and sums 13 true ranges for a 14-bar definition | `crates/quantrule-model/src/readings/extended/domain_extra.rs:485-534`; `config.rs:145,160`; `docs/registry/indicators.json:2795-2813`; fixture first non-null bar `19` | Published reading is unavailable on bars 13–18 and its TR accumulation disagrees with the registry | A: decouple and fix to registry; B: change registry/contract to match code | A | Availability and formula regression tests plus regenerated golden fixture | In progress | [plan](../../execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md) |
| AUD-2026-12-22-02 | Major | workflow | Research pre-registration and submission reject `quantrule.run/v5` configs | `crates/quantrule-evidence-service/src/routes/research/mod.rs:283-297`; `crates/quantrule-app/src/config/run.rs:622-639`; `routes/research/create.rs:53-61,222-241`; `routes/runs/submit.rs:121-148` | The current run schema cannot pre-register or submit an improvement run; only legacy v4 configs work | A: make coupling and model-artifact handling schema-aware; B: explicitly restrict research to v4 | A | Route tests for v5 fold-mode and signal-mode configs | In progress | [plan](../../execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md) |
| AUD-2026-12-22-03 | Major | workflow | Research routes hardcode `data.json` and `execution.json` instead of following `run.json` references | `crates/quantrule-evidence-service/src/routes/research/mod.rs:312-323`; `routes/research/validate.rs:154-164`; `crates/quantrule-data-service/src/configs/scan.rs:221-244`; `crates/quantrule-app/src/config/path.rs:18-39` | Valid config bundles with other relative filenames are refused or lose preflight context | A: resolve referenced names from `run.json`; B: canonicalize/enforce filenames in the config contract | A | Route test with `data: "prices.json"` and `execution: "fills.json"` | In progress | [plan](../../execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md) |
| AUD-2026-12-22-04 | Minor | docs | Current model contract states a stale registry version, counts, and code ranges | `docs/model/2026-12-13/price-core.md:5,150-161`; `docs/model/README.md:3-5,14,25-27`; `jq` outputs below | Readers and agents receive an incorrect model inventory and contradict the registry source of truth | A: update to current registry; B: mark the section as the frozen 2026-12-13 snapshot | B | Doc review against `docs/registry/indicators.json` and `validation.json` | In progress | [plan](../../execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md) |
| AUD-2026-12-22-05 | Minor | docs | Data-plane model output key omits the model object version and image digest segments | `docs/architecture/data-plane.md:34-39`; `crates/quantrule-model-service/src/routes/compute.rs:83-100` | Operators and agents reconstruct the wrong CAS key when inspecting or debugging model objects | A: correct the table row and document the `no-image` sentinel; B: centralize the key format and reference it from the doc | A | Compare the documented key template with `compute.rs` and a model object key test | In progress | [plan](../../execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md) |
| AUD-2026-12-22-06 | Minor | docs | `output_root` contract contradicts its own example and the loader does not enforce containment | `docs/config/2026-11-22/research-artifact-packs.md:216,229`; `crates/quantrule-app/src/config/run.rs:282,710-714`; `docs/config/2026-12-02/run-contract-supplement.md:38-46` | Config authors cannot tell whether escaping the config directory is allowed; the example teaches the opposite of the table | A: enforce containment and fix examples; B: document the actual relative-to-config-directory behavior | B | Doc review plus a config-loader test for the chosen rule | In progress | [plan](../../execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md) |

## Finding details

### AUD-2026-12-22-01 — Choppiness index is gated by the path window and uses a 13-TR window

- Expected invariant: `choppiness_index` follows the registry definition `100*log10(sum(TR,14)/(highest(high,14)-lowest(low,14)))/log10(14)` with availability at bar 13 (`docs/registry/indicators.json:2795-2813`), and `model.choppiness.window` controls its window.
- Observed: `domain_extra.rs:485-534` wraps the choppiness block inside the condition `bar + 1 >= path_window`; the default `path_window` is 20 while `choppiness_window` is 14 (`config.rs:145,160`). The golden fixture's first non-null `choppiness_index` value is at bar 19. The inner loop at `domain_extra.rs:518` iterates `(start + 1)..=bar`, summing 13 true ranges for a 14-bar window.
- Reproduction:
  - `jq -r '.indicators[] | select(.id=="choppiness_index") | "\(.code) \(.formula) \(.availability)"' docs/registry/indicators.json` → `78 100*log10(sum(TR,14)/(highest(high,14)-lowest(low,14)))/log10(14) bar 13`.
  - `awk -F, 'NR==1{for(i=1;i<=NF;i++) if($i=="choppiness_index") c=i; next} $c!=""{print "first_nonempty_bar=" $1; exit}' crates/quantrule-model/tests/fixtures/extended_domain_readings_golden.csv` → `first_nonempty_bar=19`.
  - `nl -ba crates/quantrule-model/src/readings/extended/domain_extra.rs | sed -n '485,534p'`.
- Root cause: Path-family indicators were grouped under one availability gate keyed to `path_window`, and the choppiness TR loop was written from `start + 1` rather than aligned to the registry's 14-TR definition.
- Impact: The published reading is missing for bars 13–18 under the default configuration, and later values use a 13-TR numerator while the registry advertises 14. Any event, strategy context, or report that consumes the reading sees a different availability and value contract than documented. This is a model behavior change and requires the Quant Researcher, Quant Developer, and Quant Validator during remediation.
- Affected contracts/docs: `docs/registry/indicators.json` (`choppiness_index`), `docs/model/2026-12-13/price-core.md`, the extended domain golden fixture, and any generated verification matrix that records availability.
- Dependencies: Quant roles; fixture regeneration; existing causality, determinism, edge-case, and property tests.
- Effort: Small code change, medium validation effort because the golden fixture and model verification records change.

#### Options
A. Decouple the choppiness computation from the `path_window` gate, gate it on `choppiness_window`, and reconcile the TR accumulation with the registry's 14-TR definition (including the first-bar seed rule). Regenerate the golden fixture and add explicit availability and value tests.
B. Treat the current implementation as authoritative and change the registry formula, availability, and model contract to describe the 20-bar gate and 13-TR accumulation. This avoids a model change but requires correcting the contract and the verification matrix.

#### Recommendation
A. The registry definition is explicit and the current fixture already encodes the unexpected bar-19 availability, so the implementation is the side that drifted.

#### Verification
Add a model test asserting the first non-null choppiness value at bar 13 for the default configuration and a value check against the registry formula; regenerate the golden fixture deliberately; run the model crate tests plus the Quant Validator reproduction record.

#### Links
None

### AUD-2026-12-22-02 — Research routes reject `quantrule.run/v5` configs

- Expected invariant: A coupled improvement run can use the current `quantrule.run/v5` config schema, which carries `strategy_pack` and optional `model_artifact` instead of a legacy `strategy` file (`docs/config/2026-11-22/research-artifact-packs.md:201-230`).
- Observed:
  - `require_coupled` only accepts a non-empty `run.json.strategy` string (`crates/quantrule-evidence-service/src/routes/research/mod.rs:283-297`).
  - The v5 parser explicitly rejects `strategy` and requires `strategy_pack` (`crates/quantrule-app/src/config/run.rs:622-639`).
  - `research create` and `research submit` construct `SubmitRunRequest` with `model_artifact_id: None` (`routes/research/create.rs:53-61,222-241`), while `submit_validated_pipeline` rejects a v5 config that cites a model artifact when the submission does not name it (`routes/runs/submit.rs:121-148`). `research validate` has the same `None` construction (`routes/research/validate.rs:39-43`).
  - `governance.rs:442-449` also calls `require_coupled` for probe execution and inherits the same v5 restriction.
- Root cause: Research routes were written against the legacy v4 config shape and were not updated when run v5 introduced `strategy_pack` and content-addressed model artifacts.
- Impact: The current run schema cannot be used for research pre-registration, validation, or submission; only legacy v4 configs with a `strategy` file pass. Signal-mode v5 configs that cite a model artifact also fail the model-artifact consistency check even if the coupling check is relaxed.
- Affected contracts/docs: `docs/workflows/run-contract.md` (improvement-run coupling rule), `docs/config/2026-11-22/research-artifact-packs.md` (run v5), and the research command surface.
- Dependencies: A shared schema-aware coupling validator; route test fixtures for v5 fold-mode and signal-mode configs; evidence-service tests.
- Effort: Medium.

#### Options
A. Make the coupling check schema-aware: accept legacy `strategy` for v4 and `strategy_pack` for v5, derive the model-artifact id from the config references when present, and pass it through the research submission request. Share the rule with the run submission path and add v5 fold-mode and signal-mode route tests.
B. Keep the research workflow restricted to legacy v4 by contract: reject v5 with an explicit documented error and update the research and run-contract documentation. This leaves the current run schema unavailable for improvement runs.

#### Recommendation
A. The platform supports both schemas and the research workflow is part of the current command surface; rejecting the current schema is a capability gap rather than an intentional contract boundary.

#### Verification
Add evidence-service route tests that create, validate, and submit a coupled v5 fold-mode config and a v5 signal-mode config with a model artifact; assert the created manifest links the submitted run and that a mismatched model-artifact id is refused.

#### Links
None

### AUD-2026-12-22-03 — Research routes hardcode legacy config filenames

- Expected invariant: A config bundle is a `run.json` that references its data, model, execution, portfolio, and strategy documents by relative names inside the bundle; those names are not required to be the conventional `data.json` or `execution.json` (`crates/quantrule-app/src/config/path.rs:18-39`, `crates/quantrule-app/src/config/run.rs:197-224`).
- Observed:
  - `ensure_partition_window` looks up the literal key `"data.json"` and fails with `research.invalid` when absent (`crates/quantrule-evidence-service/src/routes/research/mod.rs:312-323`).
  - The validation preflight's `config_context` looks up literal `"data.json"` and `"execution.json"` (`routes/research/validate.rs:154-164`).
  - The data-service bundle builder stores each referenced document under the relative name written in `run.json` (`crates/quantrule-data-service/src/configs/scan.rs:221-244`), so a valid bundle with `"data": "prices.json"` and `"execution": "fills.json"` is stored under those keys and cannot be found by the research routes.
  - v5 has no `execution.json` at all (it names an execution-simulation pack), so the preflight's fee/slippage context is also unavailable for v5 configs even after the coupling issue in AUD-2026-12-22-02 is fixed.
- Root cause: The research routes read raw `ConfigBundle.files` entries by conventional filenames instead of resolving the names referenced by `run.json` or using the parsed config.
- Impact: Valid config bundles with non-conventional relative filenames fail research create, submit, and partition-window validation, or lose the preflight window/cost context. The error message reports a missing `data.json` even when the bundle contains a valid data document under another name.
- Affected contracts/docs: `docs/config/2026-11-13/run-v4-strategy.md`, `docs/config/2026-11-22/research-artifact-packs.md`, and the research command contract.
- Dependencies: A shared helper on `ConfigBundle` or the parsed run config to resolve role-to-document names; tests for legacy v4 and v5 configs.
- Effort: Small to medium.

#### Options
A. Resolve the data, execution, and strategy document names from `run.json` and read the corresponding bundle entries through a shared helper. For v5, resolve the execution pack/account context instead of looking for `execution.json`, or explicitly report unavailable preflight fields.
B. Canonicalize bundle file keys to fixed role names when the data service stores a config, or enforce the conventional filenames in the config contract and reject other names during config validation. This requires changing the config contract and migrating existing bundles.
C. Parse the bundle through the application config loader in the evidence service and derive window/cost context from the resolved config instead of raw JSON. This avoids duplicating filename knowledge but requires a reference-resolver seam in the evidence service.

#### Recommendation
A or C. A is the smallest change; C removes the duplicate config interpretation if the service boundary permits it.

#### Verification
Add route tests with a valid bundle whose `run.json` references `prices.json` and `fills.json`; assert `research validate`, `research create`, and `research submit` succeed and report the expected window and cost context.

#### Links
None

### AUD-2026-12-22-04 — Current model contract states a stale registry version and counts

- Expected invariant: `docs/model/README.md` identifies `model:price-core@2026-12-13` as the current model contract and states that the registry is the source of truth for indicator and event counts (`docs/model/README.md:3-5,25-27`).
- Observed: `docs/model/2026-12-13/price-core.md:5` says `Registry: 2026-12-13.1`, and its Registry section (`:150-161`) lists 52 indicators, 154 active events, 206 validation claims, 114 parameters, and new code ranges 50–52 / 58–60 / 151–158. The current registry reports:
  - `jq '{version, indicators:(.indicators|length), active_events:(.events|map(select(.status=="active"))|length), parameters:(.parameters|length)}' docs/registry/indicators.json` → version `2026-12-20.1`, 87 indicators, 174 active events, 152 parameters.
  - `jq '.claims|length' docs/registry/validation.json` → 448.
  - `docs/model/README.md:5,25-27` and `docs/registry/README.md:4` already state the current version and counts (87 indicators, 174 active events, 448 claims, 152 parameters).
  - `docs/model/2026-12-14/typed-claims.md:7` also still cites registry `2026-12-13.1`.
- Root cause: The model contract was written for the 2026-12-13 registry snapshot and was not updated or labeled as historical when later model-wave indicators and claims were added.
- Impact: A reader or agent following the current model contract receives an outdated inventory and code ranges that contradict the registry and the generated verification matrices. The ambiguity matters because `price-core` is a frozen model identity while the registry continues to grow with other model lines.
- Affected contracts/docs: `docs/model/2026-12-13/price-core.md`, `docs/model/2026-12-14/typed-claims.md`, and the model index.
- Dependencies: A decision on whether `price-core.md` is a frozen model snapshot or a living contract page.
- Effort: Small.

#### Options
A. Update `price-core.md` to the current registry version, counts, and code ranges, and remove stale historical code-range claims.
B. Mark the Registry section explicitly as the frozen 2026-12-13 snapshot that accompanied the model identity, point readers to `docs/registry/README.md` and `docs/model/README.md` for current counts, and annotate `typed-claims.md` similarly.

#### Recommendation
B. The model identity is frozen at `model:price-core@2026-12-13`, so preserving the snapshot is accurate; the defect is presenting the old counts as the current registry without a snapshot label.

#### Verification
Review the updated model contract against `docs/registry/indicators.json` and `docs/registry/validation.json`; run `cargo run --quiet -p quantrule-governance -- check --all` to confirm the documentation and registry checks still pass.

#### Links
None

### AUD-2026-12-22-05 — Data-plane model output key omits version and image segments

- Expected invariant: The data-plane content-addressing table describes the actual object-store key written by the model service.
- Observed: `docs/architecture/data-plane.md:34-39` documents model output as `model/{data_version}/{config_hash}/{registry_version}/{ladder}.json`. The model service builds `model/{data_version}/{config_hash}/{registry_version}/{MODEL_OBJECT_VERSION}/{image}/{ladder}.json` (`crates/quantrule-model-service/src/routes/compute.rs:83-100`), where `MODEL_OBJECT_VERSION` is the compiled package version and `image` is the image digest or the `no-image` sentinel. The adjacent model bundle cache row already includes `{image_digest}` and matches `crates/quantrule-model-service/src/bundle.rs:252-273`.
- Root cause: The model output key gained version and image identity segments to prevent an upgrade from resolving to older bytes, but the architecture table was not updated.
- Impact: Operators and agents reconstructing the CAS key for inspection or debugging look in the wrong location; the current architecture document contradicts the code and the neighboring cache row.
- Affected contracts/docs: `docs/architecture/data-plane.md` section 2.
- Dependencies: None.
- Effort: Small.

#### Options
A. Update the model output row to include `{model_object_version}` and `{image_digest}` and note the `no-image` fallback.
B. Define the key template in one shared constant or helper in the model service and have tests assert the documented template, so future key changes require a doc update.

#### Recommendation
A. The code comment at `compute.rs:83-86` already explains the rationale; the table should mirror it.

#### Verification
Compare the documented template with `compute.rs:92-100` and run the model-service key tests; run `cargo run --quiet -p quantrule-governance -- check --all`.

#### Links
None

### AUD-2026-12-22-06 — `output_root` contract contradicts its example and is not validated

- Expected invariant: The run v5 field table says `output_root` is "A relative path inside the config directory" (`docs/config/2026-11-22/research-artifact-packs.md:229`), and the loader should accept or reject paths consistently with that rule.
- Observed:
  - The v5 example in the same document uses `"output_root": "../../../data/labs/btcusd-2024-alpha"` (`research-artifact-packs.md:216`), which escapes the config directory.
  - The loader parses `output_root` as any non-empty string (`crates/quantrule-app/src/config/run.rs:710-714`) and resolves it with `base.join(&run.output_root)` (`run.rs:282`) without the containment check used for `data`, `model`, and other referenced files (`crates/quantrule-app/src/config/path.rs:18-39`).
  - `docs/config/2026-12-02/run-contract-supplement.md:38-46` states that the v2 `output_root` paths are historical and that a v3 record does not use `output_root`, which is not reconciled with the current v5 table.
- Root cause: The field originated as a local CLI output location resolved relative to the config directory, and the v5 contract table wording was written as a containment rule without changing the loader or the examples.
- Impact: Config authors cannot tell whether `..` is allowed; the example teaches a path outside the config directory while the table forbids it. Impact is limited because distributed workers pass an explicit output directory, but local CLI and export paths still read `config.output_root` (`crates/quantrule-app/src/export.rs:26`).
- Affected contracts/docs: `docs/config/2026-11-22/research-artifact-packs.md`, `docs/config/2026-12-02/run-contract-supplement.md`, and the run config loader.
- Dependencies: A decision on whether containment is a real security/contract requirement or whether the table wording is wrong.
- Effort: Small.

#### Options
A. Enforce the table rule in the loader: reject absolute paths and `..` components for `output_root`, and change the v5 example to a path inside the config directory. This may require migrating existing local configs that use `../../../data/labs/...`.
B. Document the actual behavior: state that `output_root` is a relative path resolved against the config directory (and may contain `..`), update the table wording, and note that distributed workers ignore it. If `output_root` is no longer intended for current configs, mark it deprecated in the v5 contract.

#### Recommendation
B. Existing examples and local workflows deliberately point at `data/labs/...` outside the config directory, so the table wording is the inaccurate side unless the human decides containment is required.

#### Verification
Apply the chosen rule in `docs/config/2026-11-22/research-artifact-packs.md` and, if containment is chosen, add a loader test rejecting `../` and absolute `output_root`; run the config crate tests and the governance check.

#### Links
None

## Limitations and unexamined areas

- This was a read-only static inspection plus the checks listed above; no composed, multi-host, or HA test tier was run.
- No historical audit documents were read or reused as evidence.
- The audit did not re-derive every indicator formula; the model finding above was confirmed by direct code, registry, and fixture comparison, while the remaining indicators were covered only by the passing golden/property/causality tests and the registry/governance checks.
- Browser and shell parity were exercised through the existing test suites and generated-contract checks, not through a live gateway/browser session.
- The external expert-assessment dossiers and historical assessment documents were not treated as current evidence.
- The `quantrule-deploy` YAML builder's documented panic on non-mapping input was reviewed as a programming-error guard in a binary-only crate and is not recorded as a confirmed defect.

## Remediation note

The findings are being remediated under
[`docs/execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md`](../../execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md).
The fixes and local checks are complete on the working tree; the findings remain
`In progress` because no commit, pull request, merge, independent verification,
or closure has occurred.
