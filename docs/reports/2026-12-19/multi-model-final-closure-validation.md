# Multi-Model Final Closure — Verification Record

- Date: 2026-12-19 (UTC)
- Status: Implementation verification passed; fresh-context audit
  remediation and re-review, dossier snapshot, and merge/cleanup gates remain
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
| G1 | Direct evaluator rejects missing state conditions, empty/non-numeric values, mixed values and bounds, inverted bounds, event `state_all`, and mixed `state_column`/`state_all`; numeric state types aligned across claim/prediction/condition parsers | `cargo test -p quantrule-governance --lib` — 411 passed; targeted `improvement::model_claim` negative tests cover event `state_all` and mixed state-column/state_all |
| G2 | Deterministic seeded permutation controls populated for non-event magnitude/risk claims; `control_draws` raises draws so the plus-one p-value floor can reach the corrected alpha | `non_event_campaign_control_is_deterministic_and_available_for_magnitude_and_risk` plus `non_event_campaign_control_reaches_the_full_search_alpha` passed: at `0.05/887` with 2,000 requested draws the effective draw floor resolves pass/fail magnitude controls and a risk control; historical raw result files unchanged |
| G3 | Domain and cross-asset provenance use `TradingCalendar::canonical_token()` | `artifact::model_bundle` tests — 36 passed; canonical session assertion added; price-core fixture test passed |
| G4 | Panel source paths restricted to normal relative components inside the spec directory; canonical resolution rejects absolute, parent-traversing, current-dir, and symlink-escaping paths; shell fixture uses a confined path | `config` tests — 140 passed; `artifact::model_bundle` — 36 passed including symlink-escape unit test; `report_spec_isolation` — 3 passed including real symlink escape; public-submission selection rejection remains |
| G5 | `close_location_volume_pressure` docs synchronized to `mean(volume, 5)`; construct status current | `qr-governance check --all` passed; registry/contracts synchronized |
| G6 | `V01–V40` traceability exists at `multi-model-gap-closure.md:135`; master VR/decision addendum cross-linked and reconciled | `qr-governance check --all` passed; document review |
| G7 | v2.2.1 plan set `Verified`; 2026-12-16 historical plans noted; stale later-wave/prerequisiteness text removed; status-reconciliation record added | `qr-governance check --all` passed; status scan recorded in `docs/governance/2026-12-19/status-reconciliation.md` |
| G8 | `rvol_time_of_day` documented/tested as UTC time-of-day slots; `time_of_day_baseline` and `calendar_seasonality_baseline` as session-timezone baselines | New UTC-slot and London DST tests passed; `per_row_extended_indicators` 67 passed |
| D-FIX-1/2 | Programme version 4 migration 0042; 129 prior cells (3 + 10 + 90 + 26), 887 opportunities, alpha `0.05/887 = 0.000056369785794813985`; ledger v2 with 279 entries; 447 legacy records bound by SHA-256; v1 ledger frozen; prior cell IDs validated against prior programme/claims records | Evidence-service migration tests 22 passed; `migration_contract` 5 passed; governance tests 411 passed (including ledger negative tests for wrong count, duplicate/unknown prefix, missing legacy ledger, hash mismatch); live Postgres migration 0042 applied |

## 3. Gate and build evidence

- Current-source `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.
- `tools/gate.sh`: exit 0, `gate passed: full`; includes fmt, clippy,
  workspace tests, rustdoc, governance, and 335 browser tests (svelte-check 0
  errors/0 warnings).
- Clean image build: `docker build --platform linux/amd64 -t quantrule-server:local .`
  — exit 0; image ID `sha256:9ed3c0ea6e729a9378fc67cabc2c139680e8ce4096ff5496a24a815e01b84c95`.
- Composed tier against fresh project `quantrule-final` on port 18081:
  `tools/test_tiers.sh composed` — exit 0; queue isolation verified; 17 Postgres
  targets passed; RabbitMQ quorum passed; v4 canonical digest
  `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5`;
  v5 canonical digest
  `sha256:6fa5c2853df13e9b3aa6618868bffecebec020f2835db9b14612ffa695a9645c`.
- Multi-host tier: `QR_IMAGE=quantrule-server:local tools/test_tiers.sh multi-host`
  — exit 0; six services same image digest; only gateway published; one-worker
  and two-worker canonical digest match Composed v4
  `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5`.
- Live migration: fresh stack `runs.schema_migrations` has version `42`,
  name `programme-search-space-v4`, checksum `8b70dab0274b8e2d`;
  `research.programme_versions` has versions 1–4 and version 4 records
  `887` / `0.000056369785794813985` / `129`; `runs.runs.model_selection` is
  nullable `jsonb`.
- Rollback smoke: previous image `quantrule-server:pre-wp6-rollback`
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
- The refreshed expert dossier is built separately from this record and
  remains a human send/diagnosis gate.
- The fresh-context review at commit `5da4ee1a` returned findings; remediation
  is recorded in
  [`multi-model-final-closure-review.md`](multi-model-final-closure-review.md)
  and a fresh re-review is recorded before the dossier snapshot.

## 5. Residual boundaries

- The direct app/worker config loader retains the legacy fixture shape used by
  synthetic multi-model integration harnesses; public submission paths reject
  legacy strategy plus `models` and require accepted baselines. This boundary
  is documented in `status-reconciliation.md` and is not a public bypass.
- Independent review is a fresh-context AI audit, not an external human audit
  or external model validation; external expert diagnosis was not performed.
