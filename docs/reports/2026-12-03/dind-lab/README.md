# v1.8.1 Docker-in-Docker lab — 2026-12-03

Status: **`Simulated HA`** for the executed worker, manager, ingress, database,
queue, object-store, and observability phases. The all-service image digest and
the two-run canonical digest are **Measured**. Chaos and the DR drill were
skipped and stay `Unverified`; `Real HA` is a permanent non-goal.

Boundary: three privileged Docker-in-Docker nodes on one physical host, one
Swarm manager per node, three gateway replicas, and a keepalived VIP. This is
`Simulated HA`; host power loss, a real three-host LAN, mTLS, and signed images
remain `Unverified`.

## Measured

| Item | Value |
|---|---|
| Host RAM | 5,728 MiB total; 1,438 MiB available with the full lab |
| Swap | 3,040 MiB used |
| DinD nodes | 1,021 / 603 / 444 MiB — about 2,068 MiB |
| Nodes | `lab-1..3` at `10.10.0.11..13`, three managers |
| VIP | `10.10.0.20`, keepalived on `lab-1`/`lab-2` |
| App image | `10.10.0.2:5000/quantrule/app:lab@sha256:a3f51d13…` |
| Registry | `10.10.0.2:5000` |

The 16 GiB / 150 GiB reference is a planning figure, not the measured DinD
minimum. The lab fits on this 5.6 GiB laptop; swap use is high, but no OOM was
observed.

## Matrix

| Phase | Result |
|---|---|
| Stateful tier | MinIO 3 nodes / 6 drives, EC:3, zero healing; etcd healthy; Patroni leader + sync standby; RabbitMQ 3/3 no alarms; psql through `postgres` |
| Worker drain | `data`/`evidence`/`simulation` stalled at `0/N`; the lab-only force update recovered them; verification digest equal |
| Manager stop/start | lab-3 stopped, quorum held, restored, digest equal; `etcd`/Patroni recreated from the persistent data |
| Ingress loss | VIP moved, 3 failed probes, 3 s outage, **zero 5xx**; direct edge closed, VIP 443 only; digest equal |
| Database | primary paused, new leader + sync in **32 s**, marker 1/2, LSN advanced, `pg_rewind`, digest equal |
| Queue | quorum leader stopped, 2 nodes + quorum, acknowledged publish survived, new leader, **RTO 7 s**, digest equal |
| Object store | node stopped, 4/6 drives, EC:3 write quorum survived, probe hash unchanged, heal to 0, **RTO 31 s**, digest equal |
| Observability | `SwarmManagerQuorumAtRisk` and `GatewayReplicaDown` fired and resolved; all targets up; 17 rule rows |
| All-service digest | 7/7 services `sha256:a3f51d13…` |
| End-to-end | two runs, 13 canonical artifacts each, `sha256:ab819eac436d0bbebf12088ae40bcea479517bc45359838d723978ef64925a45` |

## Defects fixed in this worktree

- RabbitMQ config target, HAProxy 3.2 syntax and Docker-DNS backend resolution.
- Patroni etcd host form, `pgdata` subdirectory, key mode, bootstrap ownership.
- MinIO fresh format, `qr_app` creation before policy attach, keepalived in the
  stateful manifest at mode 600.
- Docker 27 encrypted-overlay value, node label filter, and tag-only task image
  rows; the runtime digest probe stays strict.
- `stateful.sh` psql credential through a mode-600 env file; `db-bootstrap`
  starts psql through `postgres` with a pgpass file.
- Fresh evidence database: the owner defaults now grant sequence and function
  privileges, so the outbox sequence is usable after a new install.
- `tools/verify.sh` sends the bearer token on the raw config upload.
- Ingress retry middleware and three gateway replicas; direct-edge raw-table
  drop; manager address from `ManagerStatus.Addr`; gateway replica target
  selection; external-source negative control.
- Lab-only service recovery after a Docker 27 drain stall; `lab-stop/start`
  waits for the daemon and recreates etcd/Patroni/RabbitMQ; copy wrappers
  replace empty directory bind sources; keepalived starts with the stateful
  tier; queue probe runs on the overlay with the pinned RabbitMQ image.

## Not verified

- Chaos rows HA-18..HA-23 and the F-row live mappings (`--skip-chaos`).
- The in-place DR drill (`--skip-dr`).
- Real HA, real host power loss, the three-host LAN, mTLS, signed images.
- Loki/promtail Docker health status is informational only; their pinned
  images lack a shell or `wget`, and `tools/observability.sh` probes `/ready`
  over HTTP instead.
- Docker 27 did not reschedule three services automatically after the worker
  drain; the forced update is a recorded lab recovery, not a product claim.

## Evidence

- [`evidence/ha-run22.log`](evidence/ha-run22.log)
  — the passing full-matrix log.
- [`evidence/lab-dind.json`](evidence/lab-dind.json)
  — database failover.
- [`evidence/lab-dind.queue.json`](evidence/lab-dind.queue.json)
  — queue leader loss.
- [`evidence/lab-dind.minio.json`](evidence/lab-dind.minio.json)
  — object-store node loss.
- [`evidence/measure-2026-12-03T043300Z.json`](evidence/measure-2026-12-03T043300Z.json)
  — measured full-lab memory.
