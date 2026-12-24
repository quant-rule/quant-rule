# Remediation Verification Report — 2026-12-24

- Date: 2026-12-24 (UTC)
- Status: Verified (AI sequential verification; human acceptance via PR #1837 merge and review)
- Baseline: `af2f7f0afd2b6776826affb3b5c5019ac574861a` (merged PR #1837, version 2.5.2)
- Local image id: `sha256:20854b5f7e135a02ac4570981f8803d03f4a3ae77b4ea50bfc1870b8bd89c7e1`
- Evidence root: `/home/zantgo/quant-rule-data/evidence/2026-12-24/audit-closure/`
- Evidence manifest: `manifest.sha256` — SHA-256 `0819081c39b7721ab2ae032d7cf562841b0637bc8cd98a6e783509b5d5493998` (9 files verified)
- Quant Validator record: [`quant-validator-remediation.md`](quant-validator-remediation.md)
- Improvement Verifier closure: [`improvement-verifier-closure.md`](improvement-verifier-closure.md)

This report records post-merge verification of the audit remediation on the version 2.5.2 tree. It is operational verification, not research evidence, not a baseline, and not a release tag.

## Results

| Check | Result | Evidence |
|---|---|---|
| Merged-tree full gate | **Pass** — `gate passed: full` (fmt, clippy, all Rust tests, rustdoc, governance, 369 browser unit tests, web build) | `gate-merged.log` |
| Post-closure full gate | **Pass** — `gate passed: full` after closure record/tools/test fixes | `gate-closure.log` |
| Governance check | **Pass** — `governance check ok` on merged and closure trees | local command output |
| Composed tier, merged 2.5.2 | **Pass** — queue isolation, quorum/DLQ, **19 Postgres targets** (including newly wired `quantrule-data-service ladder` and `quantrule-simulation-service retention_sweep`), v4/v5 parity | `composed-2.log` |
| Shared-stage guards | **Pass** — `stage_conformance` 4 passed, including per-profile TTL co-submitter events | `composed-2.log` |
| Simulation retention guards | **Pass** — failed-delete pending tombstone + retry sweep completed; archive event excluded from mirror-deletion pending count | `composed-2.log` |
| Small-pool ladder guard | **Pass** — `a_small_pool_concurrent_ladder_cache_miss_completes` | `composed-2.log` |
| Atomic email cap | **Pass** — 11 concurrent distinct subjects accept exactly 10 in Postgres | `composed-2.log` |
| v4 canonical digest | **Pass** — `sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6`, matches `docs/workflows/full-run.md` | `composed-2.log` |
| v5 canonical digest | **Pass** — `sha256:adfe547a4ae418c640cf20821c4b3afb784f868ee8ed6f60a6be45e2dbc643a1`, matches `docs/workflows/full-run.md` | `composed-2.log` |
| Verified PDF export on 2.5.2 | **Pass** — 31,475-byte PDF, SHA-256 `8c8dbf2d8dadb13aae6f48b79f26b43de4d0b8de9dd2fec28408173a14129002`; gateway schema/renderer/SHA-256 headers matched | `pdf-export-receipt.json`, `pdf.headers` |
| Accounts smoke | **Pass** — 17 passed, 0 failed | `accounts-strict.log` |
| Strict live accounts E2E | **Pass** — 2/2 on a fresh seeded 2.5.2 accounts stack, non-empty mailbox; the temporary already-accepted early return was removed, so fresh send/attachment assertions execute | `accounts-strict.log` |

## Closure corrective actions

- Wired ignored Postgres guards into `tools/postgres_composed.sh`: `quantrule-data-service ladder` and `quantrule-simulation-service retention_sweep`; composed tier now runs 19 targets.
- Corrected the retention sweep test query to count only mirror-deletion events (`object_keys IS NOT NULL`); the archive event is not a pending mirror deletion.
- Removed the repeated-run early return from `accounts-live.e2e.ts`; strict fresh-send assertions pass on a fresh seeded stack. Because email is idempotent per run, a second run against the same database is expected to return "Already accepted", so repeat verification requires a fresh database/seed.
- Added the Quant Validator and Improvement Verifier records.
- Corrected stale current docs: `AGENTS.md` command-surface reference location, `deploy/v3/README.md` `--confirm` and fixture-secret opt-in wording, and `docs/workflows/strategy-research.md` baseline/gating text.
- Re-ran full gate and governance checks after the closure changes.

## Limitations

- This is merged-tree operational verification; no release tag, published image digest, HA/stateful lab, DR drill, or Windows/macOS run was executed in the closure pass.
- Verification was performed by sequential AI role passes and disclosed as such; it is not independent human review. No Quant Validator independence is claimed.
- The updated full-run reference digests are reproduced on the merged 2.5.2 tree and were accepted through the PR #1837 review/merge; any future release must re-run the full run against its own tagged digest.
- External raw evidence and manifest are local; the committed reports are summaries, not copies of the bytes.
