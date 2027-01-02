# Checkpoint E — Delivery, Observation, Recovery

## Spoken script

The course baseline release is v2.6.0 (living release v2.8.0). It ships as one image with seven binaries, seven
services, one published gateway port, and ten long-running containers plus
one-shot setup and migration jobs. `make up` builds the stack, waits for health,
and prints a URL. The supported deployment is single-host and self-hosted:
Postgres, MinIO, and RabbitMQ run on internal TLS; browser and command shell are
the two clients; remote clients use accounts mode over HTTPS. The desktop
distribution is retired.

I observe the system in three places. `/health` reports local liveness; `/ready`
aggregates each dependency, queue depth, worker count, and the image digest.
Run detail reports the stage, provenance, canonical digest, and artifacts.
`make verify` submits two equivalent runs through the gateway and prints one
canonical digest. The image digest is part of the evidence identity: a
different build is a different run. The run record is the source of truth. A
dead-lettered message shows up as a failed run, not as a silent loss. Metrics,
logs, and request ids stay internal and never enter a model reading, strategy
decision, or digest.

Here is one recovery story. I kill a worker in the middle of a run. The lease
expires, the message is redelivered, and the recompute is idempotent; no partial
artifact becomes visible. A rerun gives the same digest. The queue also covers
retry, dead-letter, and cancellation. If the evidence stage goes down after
compute, the run stays running and finalization retries; it never becomes
succeeded with a missing artifact.

For data recovery, `make backup` stops services, dumps the four databases,
mirrors objects, and writes a hash manifest; `make restore` verifies the hashes
before writing and refuses a non-empty target without confirmation. Rollback
starts the previous verified image digest (v2.5.2 for v2.6.0); on v2.6.0 the
previous long-running services start without their migration jobs because the
schema is forward-only and expanded. A destructive contract migration closes
that window and recovery is the pgBackRest PITR or the last archive.

The limit is clear. There is no high availability and no failover in the
supported deployment; a host failure is an outage until I restart the stack.
That is a deliberate trade for a single-operator tool. There is no hosted
production environment or production traffic; the release workflow publishes
the image and release assets and the operator deploys by digest. Cross-machine
reproducibility remains reviewer-executed. A digest says nothing about the
rule's edge. The image is unsigned by design; SBOM and the CVE report are the
supply-chain evidence. The residual-risk owner is Santiago Rojas (human release
owner); the next check is a reviewer run on a second machine and a second day.

## Evidence appendix

### Delivery — reproducibility, CI/CD, release

| Verb | Evidence |
|---|---|
| **Reproduce** | Runtime: pinned Rust toolchain, Bun-built static client, Docker/Podman, pinned Postgres/MinIO/RabbitMQ images. Config: environment variables plus file-backed secrets; no config file only for service start. Commands: `make up`, `make verify`, `make gate`; course PDFs `tools/course/build_pdfs.sh`. Exact artifact: v2.6.0 image `ghcr.io/quant-rule/quantrule-platform:v2.6.0`, digest `sha256:52c13a6e1a4e1e1cde310dcc0d1308cdde16a0c142e8acaf5a13070691df6c02`, recorded in the release note. |
| **Integrate** | Triggers: `.github/workflows/ci.yml` on push to `main` and pull requests; `.github/workflows/release.yml` on `v*` tags and manual recovery. People and owners: implementer/reviewer open the PR; release owner (`Release / Operations Verifier` role + human) authorizes the tag; CI runner executes the workflows. Meaningful gates: `plan-and-check` runs `check --all` and tooling checks; `rust` runs fmt, clippy `-D warnings`, tests, rustdoc; `web` runs Bun check/test/build; `web-e2e` and `web-cross-browser` run Chromium and Firefox; the `gate` aggregator fails if a needed job failed or was skipped. A red gate blocks merge/release. Release workflow gates: tag gate, CLI Linux/Windows, browser/tooling including e2e/Firefox, image contract/no-Python, composed tier on the local image, staging digest, SBOM, CVE gate, release evidence, `/health` digest check, GitHub release. |
| **CD boundary** | The release workflow is the CD step for a self-hosted product: it publishes the tagged image digest, SBOM, CVE report, and GitHub release assets. Deployment to an operator host is the documented `make up` by digest; there is no hosted production environment under `ADR-PC-001`. This boundary is deliberate, not an unverified production claim. |
| **Release** | Exposure: single-host stack on the operator's network; remote clients use accounts mode over HTTPS or a private-network/token gate. User-visible signal: a submitted run reaches `succeeded` with a complete verifiable bundle, and two equivalent fixture runs print the same canonical digest. Window: the release verification run before publication. Threshold/action: release only if the full gate, composed tier, release workflow checks, and two-run digest pass; any failure pauses the release and the release owner inspects. Owner: Release / Operations Verifier prepares readiness; the human release owner authorizes, pauses, or rolls back. |
| **SLI/SLO (external vocabulary)** | SLI: good fixture journeys divided by eligible fixture journeys, where a good journey is a submitted fixture run that succeeds with complete artifacts and a canonical digest matching its pair. SLO: for each release verification window, 100% of fixture pairs match (the deterministic fixture is small and controlled, not production traffic); a target below 100% pauses the release. The live product has no hosted production traffic and no availability SLO; `/ready` and run states are the operational signals. |
| **Recover** | Check state: previous image v2.5.2 does not require a new migration for v2.6.0, but the schema is expanded; rollback starts the previous long-running services without their migration jobs (release-note addendum), and a destructive contract migration needs backup/PITR. Check contracts: clients remain on `quantrule.api/v1`; a breaking change requires a new version. Check effects: artifacts are immutable; external result emails can duplicate after an accepted send, bounded by the unique email log; queue messages are rebuilt from run/stage rows. Choose fallback for code regression; choose fall-forward with a new migration for irreversible schema/data changes. Recovery sequence: observe user outcome → pause wider exposure → assess state/contracts/side effects → act → verify the user journey and record residual risk. |
| **Bound** | Demonstrated: v2.6.0 release note records full gate, release workflow, composed tier, staging digest, SBOM, CVE report, `/health` digest; local queue/CAS/restore/DR evidence is recorded in repo logs. Missing: hosted production traffic/environment (none exists); live multi-host/HA/DR tiers are opt-in and not run by this docs-only change; cross-machine determinism is reviewer-executed; a second day/second machine rerun is not claimed. Residual risk: backed-up PII, unsigned image, shared v2 credential residual, email account takeover/no second factor; owner: Santiago Rojas (human release owner); next check: reviewer second-machine determinism and the next release's full/composed gate. |

### Observation signals

| Signal | Where | What I do |
|---|---|---|
| Service state and dependency | `/health`, `/ready`, per dependency | restart the failing dependency; `/ready` is routing authority |
| Queue depth and workers | `/ready` aggregate, internal metrics | add or restart a worker; inspect dead letters |
| Run state and failed stage | run detail, operations screen | fix input, resubmit; cancellation by first submitter |
| Canonical digest | run detail, `make verify` | compare; a mismatch is a defect |
| Image digest | `/health`, provenance | a different build is a different run |
| Metrics/logs/trace id | internal `/metrics`, JSON logs, `x-request-id` | investigate; never evidence or identity |

### Recovery evidence

| Failure | Recovery | Evidence |
|---|---|---|
| Worker killed mid-run | lease expires; message redelivered; recompute idempotent; same digest | queue/lease/CAS tests; run record |
| Evidence stage down after compute | finalization retries; run stays running; never succeeded with missing artifact | finalization/outbox tests; service boundaries |
| Database lost | restore archive or pgBackRest PITR; record data-loss window | `tools/test_backup.sh`; backup contract; measured 2026-11-25 drill boundary |
| Object store lost | restore from backup; missing objects make runs unverifiable | `tools/restore.sh --check`; object archive contract |
| Queue loss | acknowledged messages survive one broker loss; rebuild from `queued` rows | queue/outbox tests; dead-letter boundary |
| Bad image | start previous verified digest without its migration job; schema stays expanded | v2.6.0 release-note rollback addendum; migrations §5 |

Links: [baseline release note](../../../releases/2026-12-31/v2.6.0.md),
[release operations](../../../workflows/release-operations.md),
[deployment](../../../architecture/deployment.md),
[operations](../../../architecture/operations.md),
[migrations](../../../architecture/migrations.md),
[security self-check](security-self-check.md),
[test inventory](../test-inventory.md).
