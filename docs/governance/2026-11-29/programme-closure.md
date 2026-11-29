# Programme Closure Record — v1.6.3

- Date: 2026-11-29 (UTC)
- Status: Closed; approved by the human on 2026-11-29
- ADR: [`ADR-PC-001`](../../adr/2026-11-29/1230-programme-boundary.md)
- Plan: [`PC-001`](../../execution-plans/2026-11-29/pc-001-programme-closure.md)
- Manifest: [`programme-boundary.json`](programme-boundary.json)
- Claim type: ADR (Architecture Decision)

## 1. Final boundary

| Item | Final state |
|---|---|
| Product | Research-only, single-principal, never trades |
| Deployment | Single-host Compose is supported; v3 Swarm is a lab/reference profile |
| Image | Published by digest, unsigned; SBOM and CVE are the supply-chain evidence |
| HA evidence | `Simulated HA` on the single-host three-VM lab; no `Real HA` |
| Soak | 48 hours, single-host Compose; no 72-hour soak |
| Client | Same-host browser and CLI; no second-machine remote claim |
| Upgrade | Maintenance-window recreate; no v3 rolling-update continuity claim |
| mTLS | No service-to-service HTTP mTLS; etcd/Patroni mTLS is separate and unchanged |

Permanent non-goals: signed image, Real HA, second-machine client, 72-hour soak,
v3 production deployment, v3 rolling-update continuity, and service-to-service
HTTP mTLS. They are not pending work and need a new ADR and release if the human
reopens them.

## 2. What changed

- Current living documents now state the boundary and stop presenting the
  non-goals as pending, required, or accepted risk.
- Dated release notes, reports, audits, and AI logs keep their evidence and gain
  a closure banner. They are not rewritten.
- HA-22/HA-23 are `Permanent non-goal`; the Real HA operator gate is removed.
- The release checker accepts `Image signature: none` and rejects `pending`.
- The supported deploy path verifies the descriptor digest and release validity,
  not a cosign signature.
- The v1.6.3 release is the final documentation and governance tag.

## 3. Board audit

- Project: `quant-rule` #1, `https://github.com/orgs/quant-rule/projects/1`.
- Items: 1,268; status `Done` on every item.
- Open issues: 0. Open pull requests: 0.
- `Item type`: empty on all 1,268 items at inspection time. The closure backfills
  it where the content type is known and records any residue as a historical
  exception; no item is deleted, archived, or moved out of `Done`.
- `Claim Type`: the audit records missing values; a historical item without a
  claim type is not rewritten into a claim it never carried.
- Project README: the intended replacement names v1.6.3; the API update was
  rate-limited and is recorded as a metadata exception in the board audit.

## 4. Evidence boundary

The closure is documentation and governance evidence. It does not produce a
signed image, a Real HA run, a second-machine client, a 72-hour soak, a
production v3 deployment, a v3 rolling update, or HTTP mTLS. The 48-hour soak is
the v1.6.1 single-host Compose evidence; v1.6.2 and v1.6.3 add no soak run.

The v3 reference descriptors still carry the fixture application digest and
fixture `minio`, `minio_client`, and `patroni` pins. They are templates, not a
supported production deployment. A production v3 deployment needs a separate
decision and real digests.

## 5. Recovery

The previous release is `v1.6.2`; its tag, note, and image are unchanged. This
closure adds no migration. Rollback is a checkout of `v1.6.2` and its image. A
published tag is never moved or reused.
