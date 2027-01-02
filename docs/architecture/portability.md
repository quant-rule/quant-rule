# Runtime Distribution and Portability

- Status: Current in v2.7.0
- Part of: [`README.md`](README.md)
- Decisions: [`ADR-2026-11-12-01`](../adr/2026-11-12/01-adopt-distributed-service-based-architecture.md), [`ADR-PC-001`](../adr/2026-11-29/1230-programme-boundary.md)
- Claim type: Behaviour Claim

## 1. Invariant

QuantRule is a distributed program by construction: seven service binaries in
one image. The same image runs on one machine with Compose or across several
hosts with a descriptor. Placement is configuration, not code.

No service assumes a co-located peer, a fixed hostname, or a specific machine.
The Compose defaults use the Compose service names; every value is overridable.

## 2. What the code depends on

| Dependency | Source |
|---|---|
| Peer service address | `QR_DATA_URL`, `QR_MODEL_URL`, `QR_EVIDENCE_URL`, `QR_SIMULATION_URL`, `QR_STRATEGY_URL`, `QR_BACKTEST_HEALTH_URL` |
| Database | `QR_DATABASE_URL_FILE` |
| Queue | `QR_QUEUE_URL_FILE` |
| Object store | `QR_OBJECT_STORE_URL` and its credential files |
| TLS trust | `QR_DATABASE_TLS_CA_PATH`, `QR_QUEUE_TLS_CA_PATH`, `QR_OBJECT_STORE_TLS_CA_PATH` |
| Bind address | `QR_BIND`; internal services use `QR_INTERNAL_ONLY=1` |

The only client-side loopback default is the shell's
`http://127.0.0.1:8080/api/v1`; `QUANTRULE_API_URL` overrides it. No server code
contains that default.

## 3. What changes between deployments

| Shape | Same image? | What changes |
|---|---|---|
| Single-host Compose | Yes | Nothing; this is the default |
| Multi-host descriptor | Yes | Host addresses, ports, `QR_*_URL`, TLS endpoints, CA paths, secrets |
| v3 Swarm lab | Yes | Descriptor, replicas, stateful units, ingress, observability |

The HA lab runs the same image on three VMs. When VMs are unavailable it is
simulated on one machine with Docker-in-Docker. It is the same program, not a
separate build.

## 4. What is not claimed

The supported deployment remains single-host. Multi-host is the lab/reference
shape; Real HA, multi-host production, a public CA, and HTTP mTLS are permanent
non-goals under [ADR-PC-001](../adr/2026-11-29/1230-programme-boundary.md).

## 5. How the claim is checked

| Check | Evidence |
|---|---|
| No server hostname assumption | `grep` over `crates/`; only the shell default and test bindings use loopback |
| Same image on every service | `docker compose ps` and the multi-host harness image-id check |
| Same canonical digest across placement | `tools/test_tiers.sh multi-host` and the composed tier |
| Config-only refactor | A changed descriptor or environment, with no binary change |

A placement check is evidence only when it records the image digest, the
descriptor or environment, and the canonical digest.

## 6. Related

- [Deployment](deployment.md)
- [Multi-host](multi-host.md)
- [Services](services.md)
- [Multi-host manual](../manual/14-multi-host.md)
- [End-to-end verification](../workflows/end-to-end-verification.md)
