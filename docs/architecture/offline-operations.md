# Offline and Disconnected-First Operations

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`deployment.md`](deployment.md), [`operations.md`](operations.md), [`security.md`](security.md)
- Claim type: Behaviour Claim

QuantRule is single-host, self-hosted, and designed to keep data and control on
the operator's network. The relaxed edge/deployment principle from the Galdi
case study is adopted as **disconnected-first**: the supported stack runs,
recovers, and upgrades without a cloud control plane, Argo CD, Kubernetes, or a
managed service. Those tools are not added by this contract.

## 1. Offline install/upgrade procedure

1. Record the current image digest, canonical digest from `make verify`, and a
   complete backup (`make backup`) before any change.
2. Bring the approved release image and its SBOM/CVE evidence onto the host
   without relying on runtime Internet access (image archive/registry mirror is
   operator-owned; verify the digest matches the release note).
3. Run `make down`; load/verify the image digest; run `make up`; wait for
   `ready` and inspect migration jobs. Never bypass a failed migration with
   `QR_MIGRATE=1`.
4. Run `make verify` and compare the documented canonical digest; keep the
   previous image digest and volumes until the new stack passes.
5. If verification fails, follow the rollback route: start the previous digest
   without its migration job; schema is forward-only, so use backup/PITR when a
   destructive change is involved.
6. Record the digest, backup reference, observed checks and residual risk in the
   release/operations note.

## 2. Command verification and limits

The runbook commands map to existing Makefile targets (`make backup`,
`make verify`, `make down`, `make up`), `tools/backup.sh`, and `tools/restore.sh`;
the governance test `crates/quantrule-governance/tests/security_hardening.rs`
checks these command references remain present. No automatic fleet/GitOps
reconciliation, air-gapped supplier attestation, remote patch orchestration, or
cloud backup is claimed. Upgrade validation is manual/scripted and
operator-owned. Backups and secrets stay on infrastructure the operator
controls; keep an offline/isolated backup copy and test restore.
