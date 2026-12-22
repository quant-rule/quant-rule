# Whole-Project Audit 2026-12-22 — Remediation Plan

- Date: 2026-12-22 (UTC)
- Status: In Review
- Claim type: Problem Claim
- Audit: [`docs/audits/2026-12-22/whole-project-audit.md`](../../audits/2026-12-22/whole-project-audit.md)
- AI log: [`whole-project-audit-2026-12-22-remediation.md`](../../ai-transparency-log/2026-12-22/whole-project-audit-2026-12-22-remediation.md)
- Findings: `AUD-2026-12-22-01` through `AUD-2026-12-22-06`
- Human approval: 2026-12-22 UTC instruction `approved proceed` after review of the draft audit; commits, pushes, pull requests, merges, and releases remain separately gated.

## 1. Intent

Close the six confirmed findings from the whole-project audit at baseline `c4092df9`:
fix the choppiness indicator contract, make the research routes accept the current
run v5 schema and referenced config filenames, and correct three documentation
drifts. The user-facing outcome is that research pre-registration works with
current run configs, choppiness is available and computed as registered, and the
current docs match the code.

## 2. Current state

- `choppiness_index` is computed inside the `path_window` block in
  `crates/quantrule-model/src/readings/extended/domain_extra.rs:485-534`; its
  golden fixture first publishes at bar 19 instead of registry availability bar
  13, and its TR loop sums 13 ranges for the 14-bar definition.
- `require_coupled` in
  `crates/quantrule-evidence-service/src/routes/research/mod.rs:283-297` accepts
  only legacy `run.json.strategy`; v5 requires `strategy_pack` and rejects
  `strategy`. Research submission also passes `model_artifact_id: None`.
- Research partition and preflight context lookups hardcode `data.json` and
  `execution.json` in `routes/research/mod.rs:312-323` and
  `routes/research/validate.rs:154-164`.
- `docs/model/2026-12-13/price-core.md` and
  `docs/model/2026-12-14/typed-claims.md` still cite registry `2026-12-13.1`
  and old counts; `docs/architecture/data-plane.md` omits two model-key segments;
  `docs/config/2026-11-22/research-artifact-packs.md` contradicts its own
  `output_root` rule.

## 3. Scope

Included:
- Choppiness availability and TR accumulation fix, golden fixture regeneration,
  availability regression test, and sequential Quant Researcher / Quant Developer
  / Quant Validator record.
- Schema-aware research coupling, model-artifact propagation from v5 config
  references, and role-based config filename resolution.
- Research route regression tests for v5 fold mode, v5 model-artifact configs,
  and custom relative config filenames.
- Documentation updates for findings 04–06, audit status updates, execution plan,
  AI transparency log, and changelog entry.

Excluded:
- No change to strategy rules, execution/portfolio policies, event definitions,
  registry formulas, release tags, deployment, or historical audit documents.
- No commit, push, pull request, merge, issue creation, board update, or release.
- No composed, multi-host, HA, or Playwright tier execution.

## 4. Assumptions and uncertainty

- The registry definition and availability for `choppiness_index` are authoritative;
  the implementation is the drifted side.
- Run v5 configs arrive with their `references` populated by the data service;
  the research route derives the model artifact id from that reference set.
- `output_root` is a local relative path resolved against the config directory;
  the documentation table is the inaccurate side, not the loader.
- Choppiness is a model behavior change: the golden fixture change is intentional
  and requires the sequential Quant validation record. No claim or baseline is
  accepted or invalidated by this fix.
- The existing `docs/execution-plans/2026-12-22/whole-project-independent-audit-remediation.md`
  belongs to a different work item and is not modified.

## 5. Decisions

- **Finding 01:** choose Option A — decouple choppiness from the path-window gate,
  compute over `choppiness_window`, include 14 true ranges with the first-bar
  high-low seed, and regenerate the fixture. Quant roles are sequential
  same-agent passes, disclosed as not independent.
- **Finding 02:** choose Option A — accept v4 `strategy` and v5 `strategy_pack`
  in `require_coupled`, and derive the model artifact id from config references
  for research create/validate/submit (and governance probe submission).
- **Finding 03:** choose Option A — resolve `data` and `execution` filenames from
  `run.json` instead of hardcoding `data.json`/`execution.json`; v5 has no
  execution file, so preflight cost fields remain explicitly absent.
- **Finding 04:** choose Option B — label the price-core registry section as the
  frozen 2026-12-13 snapshot and point to current registry counts.
- **Finding 05:** choose Option A — correct the model output key row.
- **Finding 06:** choose Option B — document that `output_root` is a relative
  path resolved against the config directory and is not used by distributed
  workers.

## 6. Acceptance criteria

- Default `choppiness_index` is null through bar 12, non-null from bar 13, and
  the regenerated fixture matches the model definition and prefix causality.
- A valid v5 fold-mode config can be validated, created, and submitted through
  the research routes; a v5 config citing a model artifact propagates that id to
  submission.
- A valid config whose `run.json` references non-default relative filenames
  passes research validate/create/submit and reports the declared window/costs.
- Current model contract, data-plane table, and run v5 `output_root` docs agree
  with the registry and code.
- Relevant crate tests, clippy, fmt, doc, governance check, and web checks pass;
  no test is weakened or skipped.
- Audit findings are updated to `Fixed` only if a merge is authorized; otherwise
  they remain `In progress` with local evidence recorded.

## 7. Work breakdown

| Phase | Role | Paths | Work |
|---|---|---|---|
| W1 | Quant Researcher / Quant Developer | `crates/quantrule-model/src/readings/extended/domain_extra.rs`, `crates/quantrule-model/tests/per_row_extended_indicators.rs`, `crates/quantrule-model/tests/fixtures/extended_domain_readings_golden.csv` | Decouple choppiness, fix 14-TR accumulation, add availability regression, regenerate fixture |
| W2 | Implementation | `crates/quantrule-evidence-service/src/routes/research/mod.rs`, `create.rs`, `validate.rs`, `routes/governance.rs` | Schema-aware coupling, model-artifact id helper, referenced filename resolution |
| W3 | Test Engineer | `crates/quantrule-evidence-service/tests/research_routes.rs`, `research_validate.rs`, `research_routes_support/mod.rs` | Regression tests for v5 configs, model-artifact propagation, custom filenames |
| W4 | Implementation | `docs/model/2026-12-13/price-core.md`, `docs/model/2026-12-14/typed-claims.md`, `docs/architecture/data-plane.md`, `docs/config/2026-11-22/research-artifact-packs.md` | Correct stale documentation |
| W5 | Quant Validator (sequential) | `docs/reports/2026-12-22/choppiness-index-availability-quant-validation.md` | Record reproduction, causality/determinism, limitations |
| W6 | Orchestrator | `docs/audits/2026-12-22/whole-project-audit.md`, `docs/ai-transparency-log/2026-12-22/whole-project-audit-2026-12-22-remediation.md`, `CHANGELOG.md` | Update audit status/evidence, AI log, changelog |

## 8. Verification

Run in the repository worktree with a worktree-local target directory:

- `cargo test -p quantrule-model` and the regenerated fixture diff (only choppiness
  column changes).
- `cargo test -p quantrule-evidence-service` for research route tests.
- `cargo fmt --all -- --check`.
- `cargo clippy --workspace --all-targets -- -D warnings`.
- `cargo test --workspace --no-fail-fast`.
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`.
- `cargo run --quiet -p quantrule-governance -- check --all`.
- `cd apps/web && bun run check && bun test && bun run build` if browser/generated
  contracts are touched (none expected, but run for the full gate).
- `git diff --check` and review the complete diff.

Limitations: no independent agent review; Quant roles are sequential same-agent
passes; no composed, multi-host, HA, or browser E2E tier.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | W1 choppiness | First non-null at bar 13; fixture matches; causality/determinism pass | `cargo test -p quantrule-model` and `awk` availability check | Pass | `first_nonempty_bar=13`; model suite passed; `choppiness_index_starts_at_registry_availability` passed | Pass | Sequential same-agent reviewer (not independent) | 2026-12-22 | 68 row-contract tests passed |
| V2 | W1 fixture | Only choppiness column changes in golden fixture | `git diff -- crates/quantrule-model/tests/fixtures/extended_domain_readings_golden.csv` | Pass | `only choppiness_index column changed` against `git show HEAD:...` | Pass | Sequential same-agent reviewer (not independent) | 2026-12-22 | Fixture regenerated deliberately |
| V3 | W2/W3 research v5 | v5 fold config create/validate/submit pass; model artifact id propagated | `cargo test -p quantrule-evidence-service research` | Pass | `research_v5_routes`: 3 passed; `research_routes`: 19 passed; `research_validate`: 4 passed | Pass | Sequential same-agent reviewer (not independent) | 2026-12-22 | Model-artifact test reaches stage lookup |
| V4 | W2/W3 filenames | Non-default data/execution names pass and report context | `cargo test -p quantrule-evidence-service research` | Pass | Custom `prices.json`/`fills.json` tests passed; validate reports window and costs | Pass | Sequential same-agent reviewer (not independent) | 2026-12-22 | v4 and v5 covered |
| V5 | W4 docs | Model contract, data-plane key, and output_root docs match code/registry | `cargo run --quiet -p quantrule-governance -- check --all` | Pass | `governance check ok` | Pass | Sequential same-agent reviewer (not independent) | 2026-12-22 | Snapshot labels and key row corrected |
| V6 | W5 quant record | Sequential Quant validation record exists with reproduction and limitations | File review | Pass | `docs/reports/2026-12-22/choppiness-index-availability-quant-validation.md` present | Pass | Sequential same-agent reviewer (not independent) | 2026-12-22 | Discloses non-independence |
| V7 | Gate | fmt, clippy, workspace tests, doc, governance, web checks pass | Commands in section 8 | Pass | fmt, clippy, workspace tests (4,894 passed, 0 failed, 59 ignored), doc, governance, web check/test/build (353 passed) passed | Pass | Sequential same-agent reviewer (not independent) | 2026-12-22 | `git diff --check` clean |
| V8 | W6 records | Audit status/evidence, AI log, changelog updated | File review | Pass | Audit findings marked In progress with plan link; AI log and changelog updated | Pass | Sequential same-agent reviewer (not independent) | 2026-12-22 | No merge performed |
| V9 | Closure | Commits/PR/merge/board/worktree cleanup remain gated | Human instruction | Pending human | No commit, push, PR, merge, issue, board update, or cleanup performed | Pending | | | Awaiting explicit Git authorization |

## 10. Risks and recovery

- Choppiness is a model reading change: the fixture and any downstream bundle
  output change intentionally; the Quant record documents the contract reason.
  Rollback is reverting the W1 code, test, and fixture together.
- Research route changes touch evidence-service behavior; existing v4 tests must
  remain green. Rollback is reverting W2/W3 together.
- No schema migration or stored-data rewrite is involved; existing stored configs
  and runs are read-only for this change.
- If a governance check rejects a documentation wording or line count, adjust the
  document rather than suppressing the check.

## 11. Stop conditions

Stop and request human direction if a fix requires a new architecture decision,
a dependency, a schema migration, a test weakening, a release/commit/PR action,
or if the choppiness change alters an event or strategy contract beyond the
published reading availability and value.
