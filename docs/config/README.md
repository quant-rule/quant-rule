# Configuration Index

- Status: Current in v2.8.0
- Run contract: [`docs/workflows/run-contract.md`](../workflows/run-contract.md)
- Config tree: [`config/README.md`](../../config/README.md)

This folder holds the run, strategy, and engine configuration contracts. The
config tree holds the current examples and the historical evidence; a config
document states which schema and run version it applies to.

| Contract | Status | Path |
|---|---|---|
| Run v4 and the strategy | Current for a file-based full run; `run v4` binds the strategy to the run; data schema 3, model schema 4, `execution v2`, `portfolio v2` | `docs/config/2026-11-13/run-v4-strategy.md` |
| Research packs and run v5 | Current; strategy, portfolio policy and execution-simulation packs, the run-v5 reference contract, the persistent pack registry, run lineage, artifact retention, the signal artifact reference computation, the stateless strategy service and the pack/signal/lineage client surface implemented (RA-002–RA-009); run-v5 catalog/worker reachability current | `docs/config/2026-11-22/research-artifact-packs.md` |
| Signal artifact | Current; `quantrule.signal-artifact/v1`, the reference position, causality, identity, fold rejection and the internal strategy service route | `docs/config/2026-11-22/signal-artifact.md` |
| Deployment v3 | Current for schema, validate, render, check, and the read-only remote/overlay inspector; Swarm HA descriptor, four databases, 443-only ingress, Patroni/etcd/HAProxy, RabbitMQ broker/front door, MinIO erasure/front door/object bootstrap, pinned stateful units | `docs/config/2026-11-22/deploy-v3.md` |
| Reference topologies | Current for PLAT-008 phases 1-2: the 3-AZ and single-AZ reference descriptors, the four-rack layout, sizing/support matrix, lab addresses and preconditions, the managed-stateful boundary, and the 16 `images.*` keys (13 deployable pins plus Patroni base resolved; four blockers: app, `minio`, `minio_client`, derived Patroni) | `docs/config/2026-11-24/reference-topologies.md` |
| Image registry and supply chain | Current for PLAT-007 phase 1 and PLAT-008 phase 1: GHCR pull-by-digest, unsigned image boundary (digest, SPDX SBOM, and CVE evidence; no cosign signature), Grype plus `cargo audit` gate, pinned tools, descriptor pin, release-note fields, 16 `images.*` keys (13 deployable pins plus Patroni base resolved), and four blockers (app, `minio`, `minio_client`, derived Patroni) | `docs/config/2026-11-24/registry.md` |
| Patroni cluster | Current for the v3 Patroni/etcd/HAProxy render, synchronous mode, watchdog, mTLS, boot order, cluster bootstrap, secrets, check rows, and the database-failover lab; the 2026-11-25 lab records the failover as `Simulated HA` | `docs/config/2026-11-23/patroni-cluster.md` |
| RabbitMQ cluster | Current for the v3 three-node broker render, TLS-only 5671, Erlang cookie, HAProxy queue front door, seed/wait boot order, app-user bootstrap, consumer reconnect, check rows, definitions tool, and broker-loss lab; the 2026-11-25 lab records queue loss as `Simulated HA`, and the end-to-end digest is `Measured` only after `tools/verify.sh` | `docs/config/2026-11-23/rabbitmq-cluster.md` |
| MinIO cluster | Current for the v3 distributed erasure render, EC:2/EC:3 parity/quorum, TLS-only 9000, HAProxy `minio` front door, bucket/versioning/`qr_app` policy, object bootstrap, check rows, and node-loss lab; the 2026-11-25 lab records object loss as `Simulated HA`, and the end-to-end digest is `Measured` only after `tools/verify.sh` | `docs/config/2026-11-23/minio-cluster.md` |
| Observability | Current for phases 1–2: 16 image pins, Prometheus/Alertmanager distinct-host placement, seven-service and stateful scrape, 38 rules over 17 rows, one internal null receiver, Loki/promtail, four dashboards, `tools/observability.sh`, leader/term/missing-digest gauges, `check/observability.rs`, and the lab assertions | `docs/config/2026-11-23/observability.md` |
| Ingress | Current for the v3 cert-mode Traefik ingress; VIP/DNS, keepalived, static/dynamic config ownership, cert rotation, headers and limits, ingress check rows, private-CA client trust, and the VIP-loss lab | `docs/config/2026-11-23/ingress.md` |
| Swarm control plane | Current; three odd managers, node labels, bootstrap order, secret/config drift, stop-first rolling update, remote check, `ha` lab tier, and the `tools/swarm.sh` wrapper | `docs/config/2026-11-23/swarm-control.md` |
| Four logical databases | Current for local Compose, v2 multi-host, and the v3 Patroni cluster; owner/app roles, per-service app URLs, one-shot owner migration jobs | `docs/config/2026-11-22/four-databases.md` |
| Backup and restore | Current for HA-013 phases 1a, 2, and 3: one `quantrule` pgBackRest stanza, 13 check rows, the derived Patroni image, the four-database Compose archive, the backup-age signal, the off-host S3 reference, the stage lease/outbox, and `tools/queue-rebuild.sh`; the 2026-11-25 Compose restore and in-place DR are `Measured`, and the empty-broker drill remains not executed | `docs/config/2026-11-24/backup-restore.md` |
| HA failure and chaos matrix | Current for HA-014: the 23-row `quantrule.ha-matrix/v1` record, the `ha-matrix` governance checker, the opt-in `--chaos` lab cases, and the operator Real HA gate; the 2026-11-25 lab records 13 `Simulated HA` rows, HA-22/HA-23 are permanent non-goals, and the AZ1 MinIO/ingress limitation is an accepted risk | `docs/config/2026-11-24/chaos-matrix.md` |
| Research readiness | Current for HA-015: the eight-row `quantrule.research-readiness/v1` record, the research-only boundary, the accepted single-host lab risk, and the `research-readiness` governance checker | `docs/config/2026-11-25/research-readiness.md` |
| Support matrix and licence | Current for v2.8.0: supported OS/Docker/Compose, pinned component versions, unsupported list, support window, and the MIT licence; releases up to v1.6.0 retain their published dual grant | `docs/config/2026-11-25/support-and-licence.md` |
| File-backed secrets | Current; `*_FILE` contract, explicit S3 credentials, gateway token rotation, and the SMTP URL | `docs/config/2026-11-23/secret-files.md` |
| Email accounts and mail | Current in v2.8.0; modes, sessions, agent tokens, legacy claim, Mailpit dev stack | `docs/config/2026-12-04/accounts.md` |
| Schema migrations | Current; forward-only ledgers, checksum pin, expand/contract and rollback runbook | `docs/architecture/migrations.md` |
| Run v3 and portfolio constraints | Accepted for a model-only run; `run v3` must not carry a strategy | `docs/config/2026-11-11/run-v3-and-portfolio-constraints.md` |
| Local research memory | Historical; the local SQLite module was removed on 2026-11-16; memory lives in the evidence service (#661) | `docs/config/2026-11-11/research-memory-v1.md` |
| Client surfaces | Product 2.8.0: Svelte browser client and command shell; no desktop package | `docs/architecture/client.md` |
| Distribution | Current; container image and GitHub Release assets. The static page was retired | `ADR-2026-11-12-08` |
| Desktop profile | Removed in v1.5.0 | — |
| Config tree | Current; defaults, examples, qualification, and research directories (historical trees remain in Git history) | `config/README.md` |
| Available timeframes | `quantrule.data/v3` | `docs/config/2026-10-30/data-v3.md` |
| Session coverage | Current; optional weekly calendar and session-aware coverage | `docs/config/2026-11-09/data-change-SESSION-COVERAGE-01.md` |
| Model-dev BTCUSDT | Current; dense BTCUSDT model-tier admission; BTCUSD, XAUUSD, and ESANDP500 model-tier exclusions | `docs/config/2026-12-14/data-change-BTCUSDT-MODEL-DEV-01.md` |
| Engine artifacts | Current; stage bundle, provenance, and handoff contract | `docs/config/2026-11-06/engine-artifacts.md` |
| Strategy configuration | Current; `quantrule.strategy/v1`, both generic engines, and the decision record | `docs/config/2026-11-06/strategy-config.md` |
| Typed strategy consumption | Current; `quantrule.strategy/v11`, immutable claim references, measurement projection, and side authorization | `docs/config/2026-12-16/strategy-typed-consumption.md` |
| Multi-model portfolio and strategy selection | Current for Phase 0/1 and all 15 executable models (14 single-series including unified ELPM `liquidity` plus the panel `cross-asset` line); domain artifact slices, complete computation identity/cache, `quantrule.strategy/v12` model/baseline/ownership/composition checks, model-selection stage/manifest, roster/selection commands, and `price-core` compatibility | `docs/config/2026-12-17/model-portfolio.md` |
| Canonical OHLCV input | Current; permitted inputs/metadata, explicit `bar_start`/`bar_end`/`available_at`, no-forward-fill panel alignment, two-level split policy | `docs/config/2026-12-17/canonical-ohlcv.md` |
| Confirmation partition allocation | Approved allocation contract (D6); two-level confirmation partitions (`model_confirmation` 2023 and `strategy_validation` 2024), common panel boundaries, horizon-based purge and embargo; no confirmation data opened | `docs/config/2026-12-17/partition-allocation.md` |
| RVOL characterization tooling | Current; protocol validation, exact metrics, block/cluster inference, 100,000-draw controls, preflight/power gates, prepared-observation CLI, bundle extraction | `docs/config/2026-12-16/inference-evidence-tooling.md` |
| RVOL characterization protocol proposal | Amended protocol approved 2026-12-16; development run closed `no_edge` on human review with 12 claims retired and 14 underpowered claims pending; candidate edition `model:price-core@2026-12-16` | `docs/config/2026-12-16/rvol-characterization-protocol.md` |
| Qualification criteria | Historical; the qualification stage was retired and no current run writes a qualification artifact | `docs/config/2026-11-06/qualification-criteria.md` |
| Analytics benchmarks | Historical; the analytics stage was retired and current derived analysis is read on demand from `/runs/{id}/analysis` | `docs/config/2026-11-09/analytics-benchmarks.md` |
| Trade context | Historical; the Python exporter was retired by DIST-105, with the artifact and mark schemas retained as a record | `docs/config/2026-11-09/trade-context.md` |
| Strategy position excursions | Current; entry price/ATR, unrealized, MFE/MAE, giveback exit | `docs/config/2026-11-10/strategy-position-excursions.md` |
| Improvement run contract | Current; `quantrule.improvement-run/v3` is current, v2 is historical | `docs/workflows/run-contract.md` |

A file-based run uses `quantrule.run/v4`, which references the strategy alongside
the four engine files. `quantrule.run/v3` remains accepted for a model-only run
and must not carry a `strategy` field. `quantrule.run/v5` is additive: it names
the strategy pack, portfolio policy, execution-simulation pack, and the optional
model and signal artifacts by content hash. A v5 config is loaded through a
reference resolver backed by the persistent pack registry; v3 and v4 keep their
existing loaders and config hashes. `analytics` is still rejected; the retired
qualification criteria document is historical.
