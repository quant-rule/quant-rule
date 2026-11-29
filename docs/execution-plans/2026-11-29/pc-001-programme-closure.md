# PC-001 — Programme Closure at v1.6.3

- Date: 2026-11-29 (UTC)
- Status: In Review; released as v1.6.3 on 2026-11-29; cleanup follows the post-release record
- Claim type: ADR (Architecture Decision)
- Workflow: [Execution Plan](../../workflows/execution-plan.md), [Release & Operations](../../workflows/release-operations.md)
- ADR: [`1230-programme-boundary.md`](../../adr/2026-11-29/1230-programme-boundary.md)
- Target: `v1.6.3` (documentation and governance patch)
- AI log: [`pc-001-programme-closure.md`](../../ai-transparency-log/2026-11-29/pc-001-programme-closure.md)

## 1. Intent

Close the programme at `v1.6.2`/`v1.6.3` as a research-only platform. The final
boundary is: unsigned image, `Simulated HA` maximum, 48-hour soak, single-host
client, no v3 production claim, no v3 rolling-update continuity, and no
service-to-service mTLS. Real HA, a signed image, a second-machine client, a
72-hour soak, a v3 production descriptor, and HTTP mTLS are permanent non-goals;
they are not pending work.

The change removes every current promise of those capabilities, makes the
boundary enforceable by governance, and records the historical evidence as
closed rather than as an open gap.

## 2. Current state

- `main` is clean at `680640c2`; `v1.6.2` is the latest release.
- Project #1 has 1,268 items, all `Done`; no issue or pull request is open.
  `Item type` is empty on all 1,268 items.
- Living documents still describe a signed image, `Real HA`, a second-machine
  client, a 72-hour soak, a v3 rolling update, or mTLS as pending or required.
- `tools/swarm.sh` verifies a cosign signature before `bootstrap`/`upgrade`;
  the release workflow records `Image signature: pending`.
- `deploy/v3/real-ha.sh` is the operator gate for HA-22/HA-23.
- The v3 reference descriptors use the fixture app digest and fixture `minio`,
  `minio_client`, and `patroni` pins; production v3 is not deployable from them.

## 3. Scope

Included:

- ADR-PC-001 and a programme-closure record.
- Current-document boundary rewrite and historical closure banners.
- HA/research matrices and governance checkers for the final boundary.
- Unsigned release/deploy path and removal of the `Real HA` operator gate.
- Board `Item type` backfill or an explicit exception; project README update.
- `v1.6.3` release note, changelog, and annotated tag.

Excluded:

- Engine, pack, signal, run, schema, database, or command-contract changes.
- Any signed image, Real HA run, second-machine deployment, 72-hour soak, v3
  production deployment, v3 rolling-update claim, or HTTP mTLS.
- Rewriting dated release notes, reports, audits, or AI logs.
- Board item deletion, archive, or status rewrite.

## 4. Decisions

| ID | Decision | Status |
|---|---|---|
| D1 | Final boundary is research-only, unsigned, `Simulated HA`, 48 h, single-host client, no rolling, no HTTP mTLS | Approved 2026-11-29 |
| D2 | v3 is a lab/reference profile; Compose is the supported deployment | Approved 2026-11-29 |
| D3 | Historical records are annotated, not rewritten | Approved 2026-11-29 |
| D4 | Unsigned image is supported; digest + SBOM + CVE replace cosign | Approved 2026-11-29 |
| D5 | Delete the Real HA operator gate; HA-22/23 are permanent non-goals | Approved 2026-11-29 |
| D6 | No v3 rolling-update continuity claim; upgrades are maintenance-window recreates | Approved 2026-11-29 |
| D7 | Board `Item type` backfill; `Claim Type` audit; no board deletions | Approved 2026-11-29 |
| D8 | `v1.6.3` is the final documentation/governance tag | Approved 2026-11-29 |

## 5. Acceptance criteria

- ADR-PC-001 is accepted and indexed.
- No living document presents a signed image, Real HA, second-machine client,
  72-hour soak, v3 production/rolling, or HTTP mTLS as pending or required.
- Historical v1.6.x notes and accepted-risk reports carry a closure banner and
  retain their original evidence text.
- HA-22/HA-23 are `Permanent non-goal`; research readiness has no future action
  to Real HA, a second machine, or a multi-host soak.
- The release checker accepts `Image signature: none` and rejects `pending`.
- `tools/swarm.sh` deploys an unsigned release descriptor without a signature.
- `deploy/v3/real-ha.sh` is absent; no current document references it.
- The board has no open item; `Item type` is complete or an explicit exception
  is recorded; the project README names v1.6.3 as final.
- `v1.6.3` is annotated, tagged, and published; `v1.6.2` is unchanged.
- Full gate and `qr-governance check --all` pass.

## 6. Work breakdown

| Step | Work | Paths |
|---:|---|---|
| 1 | ADR-PC-001 and closure record | `docs/adr/2026-11-29/`, `docs/governance/2026-11-29/` |
| 2 | Living-doc boundary rewrite | `README.md`, `AGENTS.md`, `docs/architecture/`, `docs/manual/`, `docs/workflows/`, `docs/config/2026-11-25/support-and-licence.md` |
| 3 | Matrices and governance checkers | `docs/config/2026-11-24/chaos-matrix.*`, `docs/config/2026-11-25/research-readiness.*`, `crates/quantrule-governance/src/checks/` |
| 4 | Unsigned release/deploy | `tools/swarm.sh`, `.github/workflows/release.yml`, `crates/quantrule-governance/src/checks/releases.rs` |
| 5 | Real HA gate removal | `deploy/v3/real-ha.sh`, `crates/quantrule-deploy/tests/`, `deploy/v3/README.md` |
| 6 | Historical annotation | v1.6.0/1/2 notes, `docs/reports/2026-11-26/`, `docs/execution-plans/2026-11-22/1082-v1.6.0-ra-ha.md` |
| 7 | Board audit/backfill | `.github/scripts/board-backfill.sh`, `docs/reports/2026-11-29/board-audit.md` |
| 8 | v1.6.3 release | `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `docs/releases/2026-11-29/v1.6.3.md`, `docs/releases/README.md`, `README.md` |

## 7. Verification

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p quantrule-governance -p quantrule-deploy
cargo run -p quantrule-governance -- check --all
tools/gate.sh
rg -n "signature is pending|Image signature: pending|Real HA is|second-machine|72-hour|rolling update" README.md docs/architecture docs/manual docs/workflows docs/config/2026-11-25 AGENTS.md
gh issue list --state open
gh pr list --state open
git worktree list
```

Limitations: no signed image, no Real HA, no second machine, no 72-hour soak, no
v3 production deployment, and no v3 rolling-update evidence are produced. The
48-hour soak remains the v1.6.1 single-host Compose evidence.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P01 | ADR-PC-001 | Accepted and indexed | `test -f docs/adr/2026-11-29/1230-programme-boundary.md` | Present | Present; indexed in `docs/adr/README.md` | Pass | agent | 2026-11-29 |  |
| P02 | Living docs | No forbidden pending claim | `qr-governance check --checker programme-boundary` | Pass | `governance check ok` | Pass | agent | 2026-11-29 |  |
| P03 | History | Banners only, no body rewrite | `git diff` on v1.6.x notes | Banners only | Banners added; bodies retained | Pass | agent | 2026-11-29 |  |
| P04 | HA matrix | HA-22/23 permanent non-goals | `cargo test -p quantrule-governance` | Pass | 142 tests passed | Pass | agent | 2026-11-29 |  |
| P05 | Research readiness | No future Real HA/second-machine action | `qr-governance check --checker research-readiness` | Pass | `governance check ok` | Pass | agent | 2026-11-29 |  |
| P06 | Release note | `none` accepted, `pending` rejected | `qr-governance check --checker releases` | Pass | `governance check ok` | Pass | agent | 2026-11-29 |  |
| P07 | Unsigned deploy | No signature gate for release profiles | `cargo test -p quantrule-deploy` | Pass | 284 + integration tests passed | Pass | agent | 2026-11-29 |  |
| P08 | Real HA removed | No current `real-ha.sh` reference | `rg "real-ha\\.sh"` on living docs/code | None | Historical records retain it; current docs/code do not | Pass | agent | 2026-11-29 |  |
| P09 | Board | No open item; metadata backfilled or exception | board audit | Pass | 1,268 `Done`; 0 open; 24/26 `Item type` backfilled; 2 item types and the project README update are rate-limited metadata exceptions | Pass | agent | 2026-11-29 |  |
| P10 | Gate | Full gate | `tools/gate.sh` | `gate passed: full` | `gate passed: full` with the worktree-local `target/gate` | Pass | agent | 2026-11-29 |  |
| P11 | Release | v1.6.3 is annotated and published | `git cat-file -p v1.6.3` | Tag exists | Tag object `407021ca4ceb00d9e21139f116e0533593a3bb4b` on commit `2f1cc8e6`; release `46218709464` published image `sha256:aac219b6…` with SBOM and CVE | Pass | agent | 2026-11-29 |  |
| P12 | Cleanup | Worktree and branches removed | `git worktree list` | Only main |  |  | agent | 2026-11-29 |  |

## 9. Risks and recovery

- Unsigned image is a security trade-off. Digest pinning, public GHCR, SBOM and
  CVE remain; the residual risk is recorded in ADR-PC-001.
- Checker changes must reject the old claims, not merely permit the new ones.
- Deleting `real-ha.sh` must update every test and current document in the same
  change.
- Board backfill may hit rate limits; the script supports `--plan` and resume.
- Historical records are annotated; a rewrite is a stop condition.
- Rollback is the previous `v1.6.2` tag and image; this release adds no migration.

## 10. Stop conditions

Stop if a change rewrites a dated release fact, weakens a checker without a
failing-before test, requires a v3 production deployment, or needs a new
capability outside this boundary.
