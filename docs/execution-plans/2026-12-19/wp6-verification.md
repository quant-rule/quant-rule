# WP6 Verification Evidence — Execution Plan

- Date: 2026-12-19 (UTC)
- Status: Verified
- Approved: Human, 2026-12-18/19 instruction `aprove proceed` (human gates considered approved; Phase 7 decision recorded as remain on frozen `price-core` with no production migration/release)
- Claim type: Behaviour Claim
- Workflow: Release & Operations + Execution Plan
- Plan and AI log: `docs/execution-plans/2026-12-19/wp6-verification.md`, `docs/ai-transparency-log/2026-12-19/wp6-verification.md`

## 1. Intent

Produce the remaining WP6 verification evidence after WP5 final closure: fresh-context
independent code/security review subagent, real composed and multi-host tier runs
against a healthy stack, migration/rollback and price-core compatibility checks,
security review of queue/auth/control-plane changes, and updated WP6 status.

## 2. Scope

Included:

1. Create worktree and plan/AI log.
2. Spawn fresh-context independent code/security review subagent; record findings and
   remediate any blocking findings.
3. Start/repair the Compose stack from this main worktree; verify `/health` and
   `/version`; run `tools/test_tiers.sh composed` and save real output log.
4. Ensure the current `quantrule-server:local` image; run `tools/test_tiers.sh multi-host`
   and save real output log.
5. Run migration/rollback and `price-core` historical compatibility checks; record
   commands and observed evidence.
6. Update WP6 blocker report/master row, docs/changelog/AI log, gate, PR/CI/merge/cleanup.

Excluded:

- Production deployment/release/tag, `price-core` changes, claim acceptance, baseline
  change, confirmation access, or fabricated verification evidence.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|
| WV-01 | Independent code/security review | Fresh-context subagent reviews WP0–WP6 diffs, queue/auth/control-plane changes, migration safety, and records findings | subagent reports `docs/reports/2026-12-19/independent-code-security-review.md`, `independent-code-security-re-review.md`, `independent-code-security-re-review-addendum.md` | Complete | Initial review Request changes (F1–F2 Major, F3–F6 Minor); all six remediated; re-review Approve; addendum Approve after Dockerfile/Postgres/multi-host fixes; minor M1–M4 non-blocking, M4 (build-input gate classification) fixed in `gate.rs` | Pass | Fresh-context subagents | 2026-12-19 | Not external human audit |
| WV-02 | Composed tier | Healthy Compose stack; `tools/test_tiers.sh composed` exits 0 with recorded log | `COMPOSE_PROJECT_NAME=quantrule-wp6 ... tools/test_tiers.sh composed` | Pass | Fresh project on image `sha256:8b90…`; queue isolation generation 2; 17 Postgres targets passed; RabbitMQ quorum passed; v4 digest `sha256:553498…`, v5 digest `sha256:6fa5c2…`; final `composed` line passed (after fixing Dockerfile build context and Postgres baseline SELECT) | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent; local Compose not HA |
| WV-03 | Multi-host tier | Current image exists; `tools/test_tiers.sh multi-host` exits 0 with recorded log | `tools/test_tiers.sh multi-host` | Pass | Image `sha256:8b90…`; six services same digest; only gateway published; four migrations; token-mode harness fixed to use `qr-gateway --healthcheck`; one-worker and two-worker canonical digest `sha256:553498…` matching Composed v4 | Pass | Sequential same-agent verifier | 2026-12-19 | Local single-network harness, not LAN |
| WV-04 | Migration/rollback/compatibility | Migration/rollback and governance/evidence tests pass; price-core compatibility checks unchanged | `cargo test -p quantrule-runtime --test migration_contract`; evidence migrations; live Postgres; previous-image rollback smoke; `price_core` tests | Pass | Migration contract 5 passed; evidence migrations 20 passed; live ledger version 39 checksum `4f34242c6b8a22b1`; nullable `jsonb` column; previous image `sha256:917b…` evidence service started with `QR_MIGRATE=0` and probed healthy on migrated schema; `price_core` 2 passed and model-service model 8 passed; no frozen price-core/validation change | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| WV-05 | Records and gate | WP6 report/master row/docs/changelog/AI log updated; fmt/governance/full gate/CI pass; merged/cleanup | `cargo fmt --all -- --check`, `tools/gate.sh`, CI | Pass | `cargo fmt --all -- --check`, `qr-governance check --all`, and `tools/gate.sh` passed full with worktree-local target after final updates; PR CI/merge/cleanup follow this verified row | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
