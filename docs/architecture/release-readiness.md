# Release Readiness, Observation and Recovery

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`operations.md`](operations.md), [`../workflows/release-operations.md`](../workflows/release-operations.md), [`failure-matrix.md`](failure-matrix.md)
- Claim type: Behaviour Claim

## 1. Readiness chain

A release readiness claim has five connected parts: **reproduce** (runtime,
configuration, commands, exact artifact/digest), **integrate** (trigger, people,
meaningful failing gate), **release** (exposure, user-visible signal, named
owner), **recover** (fallback/fall-forward route, state/contract/side-effect
checks), and **bound** (demonstrated evidence, missing evidence, residual risk).

| Field | Required content | Owner |
|---|---|---|
| Demonstrated | Exact image digest, full gate, composed/release checks and fixture canonical digest | Release verifier |
| Missing | Traffic/environment/failure paths not exercised; opt-in tiers not run | Release verifier |
| Recovery | Route (fallback vs fall-forward), state compatibility, side effects, owner | Incident responder |
| Residual risk | What remains, why, who accepts, next check | Human release owner |

## 2. SLI/SLO and release signal

QuantRule is self-hosted with no hosted production traffic; the release signal
is the controlled fixture journey, not a customer SLO:

- **SLI:** good fixture journeys / eligible fixture journeys. Good = a submitted
  fixture run reaches `succeeded` with complete, verifiable artifacts and a
  canonical digest matching its equivalent pair.
- **SLO:** for the release verification window, 100% of fixture pairs match
  (small controlled fixture, not production traffic). A target below 100% pauses
  the release.
- **Release signal:** threshold 100% over the release verification window;
  action pause/inspect/rollback by the Release/Operations Verifier and human
  release owner; named owner recorded in the release note.
- Operational signals `/ready`, queue depth, worker count and run state are
  supporting observations. A green `/ready` does not prove a completed user
  journey; count delivered `succeeded` runs/artifacts, not only accepted requests.

## 3. Deployment and exposure

The supported deployment is single-host, self-hosted, operator-deployed by
image digest. The release pipeline's CD boundary is publishing the verified
image digest, SBOM and CVE evidence; there is no hosted production deployment.
Rolling/blue-green/canary/feature-flag strategies are not the default for one
operator/single host; if a multi-host/fleet mode is later proposed, choose by
state compatibility, capacity, signal, side effects and owner, and record the
decision in an ADR. The current release mechanism is build-once immutable image
plus `make up` by digest and rollback by previous digest.

## 4. Recovery

Check **state** (can the previous image read expanded schema/data?), **contracts**
(versioned `quantrule.*/v1` compatibility), and **effects** (emails, backup,
external side effects) before choosing:

- **Fallback:** restore known behavior when state is compatible; cost is lost
  new data/features. Redeploy previous verified image without its migration
  job.
- **Fall-forward:** apply a corrective migration/version when reversal is
  unsafe; cost is extra change and verification. Never silently revert the
  schema.
- **Sequence:** observe user outcome -> pause wider exposure -> assess
  state/contracts/side effects -> act -> verify the user journey and digest ->
  record residual risk and next check.

A destructive contract migration closes the rollback window; recovery is the
last archive/PITR restore with a recorded data-loss window. See
[`migrations.md`](migrations.md), [`operations.md`](operations.md) and the
release note for the concrete digest/rollback evidence.

## 5. Limits

No hosted production service, public CA, Real HA/failover, live multi-host/HA
tier or second-machine determinism is claimed here; those remain reviewer-executed
or permanent non-goals under ADR-PC-001.
