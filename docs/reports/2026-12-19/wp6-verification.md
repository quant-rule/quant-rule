# WP6 Verification Evidence — 2026-12-19

- Date: 2026-12-19 (UTC)
- Status: Verification evidence complete; final dossier and no-gap closure remain in the final package
- Program: `PROGRAM-2026-12-17-01`
- Master plan: [`close-all-remaining-gaps.md`](../../execution-plans/2026-12-18/close-all-remaining-gaps.md)
- Package plan and AI log: [`wp6-verification.md`](../../execution-plans/2026-12-19/wp6-verification.md), [`wp6-verification.md`](../../ai-transparency-log/2026-12-19/wp6-verification.md)
- Claim type: Behaviour Claim

## 1. Scope and boundary

This record closes the WP6 verification gate: fresh-context independent code/security review subagents, real Composed and local multi-host tiers, live migration/rollback compatibility, and the frozen `price-core` boundary. No release tag, production deployment, claim acceptance, baseline change, confirmation access, or `model:price-core@2026-12-13` / `MODEL-2026-12-15-01` change is claimed. The Phase 7 decision remains remain on frozen `price-core` with no production migration or release (`docs/governance/2026-12-18/final-closure-decisions.md`).

## 2. Independent code/security review

The first fresh-context subagent review (`docs/reports/2026-12-19/independent-code-security-review.md`) returned **Request changes** with two Major findings and four Minor findings:

- **F1 Major:** accepted-baseline validation was fail-open for single-model v12 selections and multi-model configs with a legacy strategy.
- **F2 Major:** panel `session_calendar` validation and provenance used Rust `Debug` output instead of the documented canonical token.
- **F3–F6 Minor:** strict legacy context state validation, fail-closed missing confidence bounds/randomization controls, model-contracts evidence scope/condition/path hardening, and WP5 closure-record inconsistencies.

The authoring session remediated all six findings:

- Moved v12 selection parsing to `strategy_selection.rs`; missing/malformed strategy files, legacy strategy plus `run.json.models`, mismatched selections, and missing/unknown/mismatched baseline references now fail closed; every single- or multi-model v12 run/stage selection requires accepted baselines. Added negative tests for all cases.
- Added `TradingCalendar::canonical_token()`/`matches_token()` with `utc-24x7` and deterministic weekly tokens; canonical metadata, panel metadata validation, and provenance use the token; added a `load_panel_series` end-to-end test.
- Added strict context state validation/parsing and fail-closed bounds/randomization control checks with negative tests; hardened `model_contracts` scope/condition vocabulary and symlink-contained `docs/` evidence paths; completed the trend protocol summary/cells and validator report addendum.
- Note: the internal application `RunConfig` loader still does not enforce the accepted-baseline ledger itself; all public run, research, probe, and stage submission paths do. This boundary assumption is recorded by the re-review.

The follow-up fresh-context subagent re-review (`docs/reports/2026-12-19/independent-code-security-re-review.md`) returned **Approve** with no Critical/Major findings. Its remaining non-blocking minor notes were: direct custom-claims CLI can still construct an event state filter without a condition (normal registry validation rejects it), non-event claims cannot populate `random_p` so their campaign verdict fails closed, and domain/cross-asset provenance retains legacy session representation to preserve frozen `price-core` bytes. The final verification-fix addendum (`docs/reports/2026-12-19/independent-code-security-re-review-addendum.md`) also returned **Approve**; its pre-existing Minor M4 (`gate.rs` build inputs did not include `validation.json`/`claim-relationships.json`) was fixed with a regression test after the addendum.

Independence limitation: both records are fresh-context subagent reviews, not external human security audits or external model validation.

## 3. Composed and multi-host tiers

A current branch image was built from the verified worktree:

- Image before verification: `quantrule-server:pre-wp6-rollback` = `sha256:917b9a348fa0291e130c253ee200e9e68d625bd1d7455a043fdec5bfb6934988` (2026-12-15).
- Verified image: `quantrule-server:local` = `sha256:8b90c12124194a4bf7237e7238d818f7f13ba591c13a9f9232c3170fe7e7607a` (2026-12-19).
- Fresh isolated Compose project `quantrule-wp6` startup: all four one-shot migrations exited 0, all services healthy; `/health` and `/ready` reported healthy postgres/data/model/evidence/simulation/strategy with image digest `sha256:8b90…`; `/version` reported product `2.1.1`, API `quantrule.api/v1`.

The initial verification runs found and fixed three real environment defects (also see §4):

1. `Dockerfile` did not copy `docs/registry/claim-relationships.json` into the Rust build context, so a clean image build failed in `quantrule-backtest/build.rs`. Added the missing `COPY`.
2. Composed Postgres conformance `research_ledger` failed decoding baseline column 7 because `baselines()` selected 9 of the 10 `BaselineRow` columns (omitting `model_version`). Added `model_version` to the query.
3. The local multi-host harness used `curl` inside the product image (the image has no curl) and started the gateway in open auth mode on a non-loopback bind. Switched probes to `qr-gateway --healthcheck`, configured token mode with a harness token file, and passed `QUANTRULE_TOKEN_FILE` to `tools/verify.sh`.

Final tier records (run against the fresh `quantrule-wp6` project for Composed and the local harness for multi-host):

- `COMPOSE_PROJECT_NAME=quantrule-wp6 ... tools/test_tiers.sh composed` — **exit 0**:
  - queue isolation: generation 2, 1 run consumer and one stage consumer on 2 channels; quorum work queues, notification queue, DLQ, and 2 confirm-mode publisher channels verified;
  - Postgres tier: 17 targets passed against a disposable Postgres; four databases, owner/app roles, and no cross-database access verified;
  - RabbitMQ quorum: `acknowledged_quorum_messages_survive_and_exhausted_deliveries_reach_the_dlq` passed;
  - v4 parity: run ids `sha256:84460ddc…` / `sha256:64839ab8…`, 13 artifacts / 3,857,085 bytes each, canonical digest `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5`;
  - v5 parity: 13 artifacts / 3,537,377 bytes each, canonical digest `sha256:6fa5c2853df13e9b3aa6618868bffecebec020f2835db9b14612ffa695a9645c`;
  - final line: `composed: gateway healthy, product 2.1.1, queue isolation verified, quorum/DLQ verified, v4 and v5 run parity verified`.
- `tools/test_tiers.sh multi-host` — **exit 0**:
  - all six services reported the same image digest `sha256:8b90…`; only the gateway published a host port; owner/app role isolation and four one-shot migrations passed;
  - one-worker and two-worker runs both produced canonical digest `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5`, matching Composed v4;
  - final line: `multi-host test: ok, canonical digest sha256:553498…`.
  - This is the local multi-host harness (single Docker network), not the real three-host LAN or HA lab.

## 4. Migration / rollback and compatibility

- Live schema on the fresh migrated stack: `runs.schema_migrations` has version `39`, name `run-model-selection`, checksum `4f34242c6b8a22b1`; `runs.runs.model_selection` is `jsonb`, nullable `YES`; `evidence-migrate` exited 0 and logged `applied: 32`.
- Rollback smoke: `quantrule-server:pre-wp6-rollback` (`sha256:917b…`) started a one-off `qr-evidence` service on the migrated network with `QR_MIGRATE=0`; logs showed `starting evidence service`, and a `qr-gateway --healthcheck http://quantrule-wp6-rollback-evidence:8080/health '"state":"healthy"'` probe exited 0. The previous image tolerates the additive nullable column without running its own migration job.
- Fast checks: `cargo test -q -p quantrule-runtime --test migration_contract` 5 passed; `cargo test -q -p quantrule-evidence-service --lib migrations` 20 passed; `cargo test -q -p quantrule-app --lib price_core` 2 passed; `cargo test -q -p quantrule-model-service --test model` 8 passed.
- `price-core` boundary: no formula, model config, claim, baseline, or `price-core` artifact change was made; `validation.json` remains unchanged from `main`; Phase 7 decision remains no production migration/release.
- Fast gate: `cargo fmt --all -- --check`, `qr-governance check --all`, and `tools/gate.sh` passed full with worktree-local target after final updates.

## 5. Residual limitations

- The independent reviews are fresh-context subagent records, not external human audits.
- The Composed proof is the single-host Compose profile; multi-host is the local harness. Neither is a real three-host LAN or HA claim.
- Non-blocking minor notes remain in the re-review (direct custom-claims CLI state-filter validation and non-event `random_p` conservatism; the legacy `Debug` session string in domain provenance is intentionally retained to keep frozen bytes).
- Final dossier `ASSESS-2026-12-18-01` and the no-gap audit are the remaining closure steps outside this package.
