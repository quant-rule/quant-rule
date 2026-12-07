# ADR-PC-001: Close the Programme at the Research-Only v1.6.3 Boundary

- Date: 2026-11-29 (UTC)
- Status: Accepted (2026-11-29 UTC); amended 2026-12-07 by [`ADR-2026-12-07-01`](../2026-12-07/remote-accounts-client-boundary.md) — the second-machine client non-goal applies to open and token mode only; accounts mode supports remote clients over HTTPS.
- Decision owner: Human
- Approval: human approval of PC-001, 2026-11-29 (UTC)
- Related: [PC-001](../../execution-plans/2026-11-29/pc-001-programme-closure.md),
  [research artifacts](../../architecture/research-artifacts.md),
  [HA runtime](../../architecture/ha.md),
  [release index](../../releases/README.md)
- Supersedes the deferred parts of: ADR-1108 (mTLS), ADR-1120 (image signing),
  ADR-1121 (reference topologies and Real HA), and the v1.6.0–v1.6.2 release
  rows that describe a future signature or Real HA evidence.
- Claim type: ADR (Architecture Decision)

## Context

QuantRule is a self-hosted, single-principal research platform. It never trades.
The v1.6.2 release is the final product release; v1.6.3 is the documentation and
governance closure.

The programme originally listed a signed image, `Real HA` on separate physical
hosts, a second-machine remote client, a 72-hour soak, a v3 production
deployment, a v3 rolling update, and service-to-service mTLS as future evidence.
Those capabilities were not produced and will not be produced. Keeping them as
"pending" or "accepted risk" makes every current document read as unfinished and
re-opens a programme that the human has closed.

The v3 reference descriptors also carry the fixture application digest and
fixture `minio`, `minio_client`, and `patroni` pins. A production v3 deployment is
therefore not available from the checked-in descriptors. The executable v3 path
is the single-host three-VM lab, and its maximum evidence is `Simulated HA`.

## Decision

1. **Final boundary.** The supported product is research-only, single-principal,
   and never trades. The supported deployment is the single-host Compose stack;
   the v3 Swarm profile is a lab/reference profile for `Simulated HA`.
   Permanent non-goals: signed image, Real HA, second-machine client, 72-hour
   soak, v3 production deployment, v3 rolling-update continuity, and
   service-to-service HTTP mTLS.
2. **Unsigned image.** The release image is published by digest without a cosign
   signature or attestation bundle. The supply-chain evidence is the digest, the
   SPDX SBOM, and the CVE scan. `tools/swarm.sh` does not require a signature for
   a release descriptor. Optional signing code, if retained, is not a supported
   path and produces no claim.
3. **HA evidence.** `Simulated HA` on the single-host three-VM lab is the maximum.
   `Real HA`, separate physical hosts, power/AZ/disk-controller failure, and a
   true network partition are permanent non-goals. HA-22/HA-23 are recorded as
   `Permanent non-goal`, not `Unverified`.
4. **Client boundary.** The browser and CLI are supported on the same host as the
   gateway. A second-machine remote client, a public CA, and a public deployment
   are not supported or claimed.
5. **Soak.** The 48-hour single-host Compose soak is the final soak evidence. A
   72-hour soak is a permanent non-goal.
6. **Upgrade.** No v3 rolling-update continuity claim is made. The supported
   upgrade is a maintenance-window recreate; `tools/swarm.sh upgrade/rollback`
   remain best-effort operator tools outside the release guarantee.
7. **mTLS.** Service-to-service HTTP mTLS is not offered; internal HTTP stays on
   the encrypted overlay. etcd and Patroni mTLS are separate, implemented, and
   unchanged.
8. **History.** Dated release notes, reports, audits, and AI logs keep their
   original evidence. A closure banner marks them as historical; they are not
   rewritten. Current documents point to this ADR.
9. **No new capability.** A future signed image, Real HA run, second-machine
   client, 72-hour soak, production v3 descriptor, or HTTP mTLS needs a new ADR,
   a new human decision, and a new release; it is not a pending item of v1.6.x.

## Alternatives considered

| Alternative | Consequence | Rejected because |
|---|---|---|
| Keep the items as accepted risks | The boundary remains open and every release repeats the same caveats | The human closed the programme; a permanent non-goal is the honest state |
| Delete the historical records | A shorter document set | It would falsify what was verified and violate the release-record rule |
| Sign the image now | Stronger provenance | The human decided not to produce or maintain a signing key |
| Run Real HA on separate hosts | A stronger HA claim | The hardware and operator evidence will not be produced |
| Keep the v3 production claim | A broader deployment surface | The descriptors still use fixture digests; only the lab is executable |

## Consequences

- **Positive:** The product boundary is explicit and testable; current documents
  stop promising capabilities that will never exist.
- **Positive:** The unsigned release path becomes usable without a lab-only
  bypass; the digest, SBOM, and CVE remain the supply-chain evidence.
- **Negative:** The image has no cryptographic signature; registry compromise is
  a residual risk mitigated by digest pinning and the public GHCR package.
- **Negative:** HA evidence stops at `Simulated HA`; host power, AZ, and true
  network-partition behavior are unproven.
- **Negative:** v3 production remains a template, not a supported deployment.

## Invariants

- No current document presents a permanent non-goal as pending or required.
- A release descriptor is deployed by digest; no signature is required.
- HA-22/HA-23 are `Permanent non-goal`; no row claims `Real HA`.
- The 48-hour soak is the final soak evidence.
- A dated release note is annotated, never rewritten.
