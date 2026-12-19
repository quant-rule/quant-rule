# v2.2.0 Release Remediation — Execution Plan

- Date: 2026-12-19 (UTC)
- Status: Superseded (remediation verified; v2.2.0 withdrawn by release CVE gate and superseded by v2.2.1)
- Approved: Human instruction `aprove proceed` (2026-12-19 UTC), approving the remediation findings and v2.2.0 release checklist
- Claim type: Behaviour Claim / release remediation
- Workflow: Audit remediation + Model Change + Release & Operations + Execution Plan
- Plan and AI log: `docs/execution-plans/2026-12-19/v2-2-0-release-remediation.md`, `docs/ai-transparency-log/2026-12-19/v2-2-0-release-remediation.md`

## 1. Intent

Close the confirmed correctness, contract, coverage, documentation, and release-record
gaps found in the read-only re-review so `v2.2.0` can be cut from a verified `main`
without changing the frozen `model:price-core@2026-12-13` production model or any
claim/baseline/confirmation state.

## 2. Confirmed remediation scope

1. `price_impact_proxy`: null on zero/non-positive volume; resolve the D3 zero-range
   contract mismatch; cover mixed zero-volume/positive-mean bars, finiteness, and
   update verification evidence.
2. Canonical OHLCV provenance: make `bar_start`/`bar_end` depend on the declared
   timestamp convention in domain and cross-asset provenance; correct the contract
   document; add a close-convention test.
3. Partition governance: reconcile all living partition docs with `data/partitions.json`
   and the approved 2026-12-16 `model_confirmation` 2023 partition.
4. Verification coverage: extend new-domain/session edge/finiteness assertions and add a
   real 15-model identity orchestration integration test.
5. Living documentation drift: stale registry counts, status rows, construct formula,
   and canonical metadata wording.
6. Release records: new dated human decision addendum superseding the prior
   no-release-tag decision for `v2.2.0` only (no production migration), version bump,
   generated contract/oracle updates, living release markers, changelog, release note,
   release index, full gate, and tag workflow.

## 3. Explicit non-goals

- No production migration off `model:price-core@2026-12-13`; no claim or baseline
  acceptance; no confirmation/validation partition access; no change to
  `MODEL-2026-12-15-01`.
- No new model hypothesis, no re-run of retired premises, and no change to the
  frozen closure dispositions.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Worktree and records | Dedicated worktree/branch, plan, and AI log before edits | `git worktree list`; files present | Present | Worktree `quant-rule--v2-2-0-release-remediation` on `chore/v2-2-0-release-remediation`; plan and AI log present | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| R-02 | F1 price impact and edge tests | Zero-volume bar null; zero-range rule enforced; new-domain/session edge assertions exercised | `cargo test -p quantrule-model --test edge_cases --test per_row_extended_indicators` | Pass | 9 edge tests and 67 row-contract tests passed; new regression test covers mixed zero-volume and zero-range bars; verification builder updated | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| R-03 | F2 close-convention provenance | Domain and cross-asset `bar_start`/`bar_end` match `CanonicalMetadata::bar_bounds`; doc corrected; close test | app model_bundle tests | Pass | 11 domain-bundle tests passed, including `close_convention_provenance_reports_close_bar_bounds_and_availability`; doc corrected | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| R-04 | F3 partition docs | All living partition docs match `data/partitions.json` (`model_confirmation` 2023, no blanket 2023 exclusion) | manual review; `qr-governance check --all` | Consistent | D6 allocation, AGENTS, architecture/config indexes, and workflow contracts reconciled; `check --all` ok | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| R-05 | F4 real 15-model integration | Test selects all 15 real model identities and folds deterministic 15-model manifest | app orchestration test | Pass | 6 orchestration tests passed, including `all_fifteen_real_domain_models_plan_and_fold_deterministically` | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| R-06 | F5 docs drift | Stale counts/statuses/formula corrected | `qr-governance check --all`; review | Consistent | 447-record registry count, Approved D6, model-portfolio status, formula, and canonical wording corrected; `check --all` ok | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| R-07 | Release decision and version | Human decision addendum recorded; all version markers and generated artifacts at 2.2.0 | `qr-governance check --all`; `check --checker version`/`current-release` | Pass | Decision addendum recorded; Cargo/web/contract/generated hashes and living markers at 2.2.0; model-service oracle hash updated; `check --all` ok | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| R-08 | Release records | Changelog 2.2.0, release note, index/map, policy checks | `qr-governance release note --tag v2.2.0`; `check --all` | Pass | Changelog `## [2.2.0] - 2026-12-19`, prepared release note, index/map, and current-release statements verified | Pass | Sequential same-agent verifier | 2026-12-19 | Release workflow pending tag |
| R-09 | Full gate | fmt, clippy, workspace tests, rustdoc, web tests, governance, gate | `tools/gate.sh`; `qr-governance check --all` | Pass | `tools/gate.sh` passed full with worktree-local target after one verification-manifest regeneration fix; 335 web tests passed; governance ok | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| R-10 | Release tag | PR merged, green CI, annotated `v2.2.0` tag, release workflow evidence recorded, cleanup | GitHub PR/CI/release; `git worktree list` | Complete | PR #1742 merged at `ab99dc4b`; main CI `50441353919` green; annotated tag `v2.2.0` pushed; release run `50442057754` failed the strict CVE gate on false package attributions; v2.2.0 withdrawn and superseded by v2.2.1 | Fail | Sequential same-agent verifier | 2026-12-19 | Release evidence closed in v2.2.1 |
