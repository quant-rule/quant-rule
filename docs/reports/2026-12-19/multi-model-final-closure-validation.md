# Multi-Model Final Closure — Verification Record

- Date: 2026-12-19 (UTC)
- Status: Implementation and verification complete; final fresh-context review
  approved at `47b35cb2`; dossier built and verified from snapshot `d3232ea0`;
  PR #1747 merged at `b945bcc6`; task worktree and branches removed;
  external expert send/diagnosis remains a human-only gate
- Plan: [`multi-model-final-closure.md`](../../execution-plans/2026-12-19/multi-model-final-closure.md)
- Decision record: [`multi-model-final-closure-decisions.md`](../../governance/2026-12-19/multi-model-final-closure-decisions.md)
- Claim type: Behaviour Claim / verification record

## 1. Scope and boundary

This record covers the implementation and verification of G1–G8, the
129-prior-cell / 887-opportunity reconciliation, migration 0042, ledger v2, and
the documentation/status reconciliation. No claim or baseline was accepted, no
confirmation/validation partition was accessed, no production migration was
performed, and `model:price-core@2026-12-13` / `MODEL-2026-12-15-01` remain
frozen.

## 2. Code and contract changes verified

| Item | Change | Verification |
|---|---|---|
| G1 | Direct evaluator rejects missing state conditions, empty/non-numeric values, mixed values and bounds, inverted bounds, non-context event `state_all` (event magnitude/risk), mixed `state_column`/`state_all`, state fields on non-consumer claim types (indicator magnitude/risk, structure, direction), missing-state context claims, and `state_all: null` presence; context event `state_all` is accepted per registry parity; numeric state types aligned across claim/prediction/condition parsers | `cargo test -p quantrule-governance --lib` — 417 passed; targeted `improvement::model_claim` negative tests cover the claim-type matrix and event/mixed/null cases; context event `state_all` positive path passes |
| G2 | Deterministic seeded permutation controls populated for non-event magnitude/risk claims; `control_draws` raises draws so the plus-one p-value floor can reach the corrected alpha | `non_event_campaign_control_is_deterministic_and_available_for_magnitude_and_risk`, `non_event_campaign_control_reaches_the_full_search_alpha`, `cli_reports_effective_and_requested_draws_for_corrected_alpha` (CLI `--primary-cells 887 --random-draws 2000`), and `model_prediction::control_draws_are_raised_for_the_corrected_alpha` passed; at `0.05/887` the effective floor resolves pass/fail magnitude controls and a risk control; historical raw result files unchanged |
| G3 | Domain and cross-asset provenance use `TradingCalendar::canonical_token()` | `artifact::model_bundle` tests — 36 passed; canonical session assertion added; price-core fixture test passed |
| G4 | Panel source paths restricted to normal relative components inside the spec directory; canonical resolution rejects absolute, parent-traversing, current-dir, and symlink-escaping paths; shell fixture uses a confined path | `config` tests — 140 passed; `artifact::model_bundle` — 36 passed including symlink-escape unit test; `report_spec_isolation` — 3 passed including real symlink escape; public-submission selection rejection remains |
| G5 | `close_location_volume_pressure` docs synchronized to `mean(volume, 5)`; construct status current | `qr-governance check --all` passed; registry/contracts synchronized |
| G6 | `V01–V40` traceability exists at `multi-model-gap-closure.md:135`; master VR/decision addendum cross-linked and reconciled | `qr-governance check --all` passed; document review |
| G7 | v2.2.1 plan set `Verified`; 2026-12-16 historical plans noted; stale later-wave/prerequisiteness text removed; status-reconciliation record added | `qr-governance check --all` passed; status scan recorded in `docs/governance/2026-12-19/status-reconciliation.md` |
| G8 | `rvol_time_of_day` documented/tested as UTC time-of-day slots; `time_of_day_baseline` and `calendar_seasonality_baseline` as session-timezone baselines | New UTC-slot and London DST tests passed; `per_row_extended_indicators` 67 passed |
| D-FIX-1/2 | Programme version 4 migration 0042; 129 prior cells (3 + 10 + 90 + 26), 887 opportunities, alpha `0.05/887 = 0.000056369785794813985`; ledger v2 with 279 entries; 447 legacy records bound by SHA-256; v1 ledger frozen; prior cell IDs validated against prior programme/claims records | Evidence-service migration tests 22 passed; `migration_contract` 5 passed; governance tests 417 passed (including ledger negative tests for wrong count, duplicate/unknown prefix, missing legacy ledger, hash mismatch, malformed legacy/prior records, and prior-cell reconciliation); live Postgres migration 0042 applied |

## 3. Gate and build evidence

The evidence below was produced on final code commit `68484ec6` after all
code fixes from the fresh-context reviews.

- Current-source `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.
- `tools/gate.sh` at `68484ec6`: exit 0, `gate passed: full`; includes fmt, clippy,
  workspace tests, rustdoc, governance, and 335 browser tests (svelte-check 0
  errors/0 warnings).
- Clean image build at `68484ec6`:
  `docker build --platform linux/amd64 -t quantrule-server:local .`
  — exit 0; image ID `sha256:090cbf6c06482a42abad779b1d6b2c77c555a47ac9c12f36fee84cd053b829dd`.
- Composed tier at `68484ec6` against fresh project `quantrule-final` on port 18081:
  `tools/test_tiers.sh composed` — exit 0; queue isolation verified; 17 Postgres
  targets passed; RabbitMQ quorum passed; v4 canonical digest
  `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5`;
  v5 canonical digest
  `sha256:6fa5c2853df13e9b3aa6618868bffecebec020f2835db9b14612ffa695a9645c`.
- Multi-host tier at `68484ec6`:
  `QR_IMAGE=quantrule-server:local tools/test_tiers.sh multi-host`
  — exit 0; six services same image digest; only gateway published; one-worker
  and two-worker canonical digest match Composed v4
  `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5`.
- Live migration at `68484ec6`: fresh stack `runs.schema_migrations` has version
  `42`, name `programme-search-space-v4`, checksum `8b70dab0274b8e2d`;
  `research.programme_versions` has versions 1–4 and version 4 records
  `recorded_opportunities=887`, `full_search_alpha=0.000056369785794813985`,
  `prior_campaign_cells=129`; `runs.runs.model_selection` is nullable `jsonb`.
- Rollback smoke (previous image, unchanged migration files): previous image
  `quantrule-server:pre-wp6-rollback`
  (`sha256:917b9a348fa0291e130c253ee200e9e68d625bd1d7455a043fdec5bfb6934988`)
  started a one-off `qr-evidence` with `QR_MIGRATE=0` on the migrated network;
  logs showed `starting evidence service`; `qr-gateway --healthcheck` returned
  healthy (`exit 0`).

## 4. Frozen and historical boundaries

- `git diff main -- docs/registry/validation.json` is empty; no raw historical
  result files under `docs/reports/2026-12-18/model-premise-results/` were
  modified except the summary `cell-results.json` multiplicity metadata;
  `experiment-ledger.json` remains the frozen v1 ledger.
- `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain unchanged;
  production migration is not approved; confirmation/validation partitions
  remain closed.
- The refreshed expert dossier `ASSESS-2026-12-19-02` was built from snapshot
  `d3232ea0` (313 included files, status `draft`); briefing/Markdown/PDF hashes
  match the manifest build metadata, `check --checker assessments` and
  `check --all` pass, and external send/diagnosis remains a human gate.
- The initial fresh-context review at commit `5da4ee1a` returned findings
  A-01–A-09, remediated in `3c589d8d`; the fresh-context re-review at
  `3c589d8d` returned findings M1, M2, N1–N3, recorded in
  [`multi-model-final-closure-re-review.md`](multi-model-final-closure-re-review.md)
  and remediated in this package. Subsequent fresh-context reviews returned
  dossier/record wording findings, all remediated; the final review at
  `47b35cb2` returned **Approve** (no Critical/Major/Minor), recorded in
  [`multi-model-final-closure-final-review.md`](multi-model-final-closure-final-review.md).

## 5. Residual boundaries

- The direct app/worker config loader retains the legacy fixture shape used by
  synthetic multi-model integration harnesses; public submission paths reject
  legacy strategy plus `models` and require accepted baselines. This boundary
  is documented in `status-reconciliation.md` and is not a public bypass.
- Independent review is a fresh-context AI audit, not an external human audit
  or external model validation; external expert diagnosis was not performed.

## 6. Merge and cleanup

- PR [#1747](https://github.com/quant-rule/quant-rule/pull/1747) passed CI
  checks `plan_and_check`, `rust`, `web`, `web-cross-browser`, `web-e2e`,
  `Gate`, and `sync`, then merged at
  `b945bcc6e1600ea5c529edf4b088befdf202f179` (2026-12-19 UTC).
- `qr-governance worktree check` reported clean after generated ignored build
  artifacts were removed; the task worktree
  `quant-rule--multi-model-final-closure` and local/remote branch
  `fix/multi-model-final-closure` were removed, and `main` is clean at the
  merge commit.
- No claim/baseline acceptance, confirmation/validation access, production
  migration, release tag, or external expert send/diagnosis occurred; the
  dossier remains `draft`.
