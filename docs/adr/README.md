# Architecture Decision Records

- Status: Current
- Contract: a decision, the alternatives, and the consequences

A decision record is accepted once. A later decision supersedes it; the old
record keeps its path and gains a superseded status.

| Decision | Status | Path |
|---|---|---|
| Flat indicator/event model; composite axes removed from decisions | Accepted 2026-11-03 | `docs/adr/2026-11-03/flat-indicator-event-model.md` |
| History, retention, and display policy | Accepted | `docs/adr/2026-10-25/history-retention-and-display-policy.md` |
| Market analysis and full-execution backtest boundaries | Accepted; partly superseded by the 2026-11-05 cutover | `docs/adr/2026-10-27/analysis-and-backtest-boundaries.md` |
| Extended-range M1 window | Accepted | `docs/adr/2026-10-27/extended-range-window.md` |
| Abstraction levels and engine boundaries | Accepted 2026-10-30 | `docs/adr/2026-10-30/abstraction-levels-and-engine-boundaries.md` |
| Rule purity and statistics boundary | Accepted 2026-10-30 | `docs/adr/2026-10-30/rule-purity-and-statistics-boundary.md` |
| Stateless strategy and the position parameter | Accepted 2026-10-30 | `docs/adr/2026-10-30/stateless-strategy-position-parameter.md` |
| One-way timeframe ladder and trade-intent boundary | Accepted 2026-10-30 | `docs/adr/2026-10-30/one-way-timeframe-ladder.md` |
| Trustworthy backtest kata and architecture characteristics | Accepted 2026-10-31 | `docs/adr/2026-10-31/adopt-architecture-baseline.md` |
| One program, two first-class surfaces | Accepted 2026-11-11 | `docs/adr/2026-11-11/one-program-first-class-desktop.md` |
| Stage execution and evidence boundary | Accepted 2026-11-16 | `docs/adr/2026-11-16/01-stage-execution-and-evidence-boundary.md` |
| Retire the desktop distribution and embedded profile | Accepted 2026-11-21 | `docs/adr/2026-11-21/992-retire-desktop-distribution.md` |
| Browser GUI and terminal CLI boundary | Accepted 2026-11-21 | `docs/adr/2026-11-21/992-browser-cli-boundary.md` |
| Zero Python in the repository | Accepted 2026-11-21 | `docs/adr/2026-11-21/992-zero-python-governance.md` |
| Build once, release fast, and time out safely | Accepted 2026-11-21 | `docs/adr/2026-11-21/992-ci-build-once-release.md` |
| Research artifact layer and seventh strategy service | Accepted 2026-11-22 | `docs/adr/2026-11-22/1082-research-artifact-layer.md` |
| HA deployment profile, four databases and reliability contract | Accepted 2026-11-22 | `docs/adr/2026-11-22/1082-ha-deployment-profile.md` |
| Image distribution, signing, and supply-chain evidence | Accepted 2026-11-24 | `docs/adr/2026-11-24/1120-image-distribution.md` |
| Reference topologies, four rack domains, and the managed-stateful boundary | Accepted 2026-11-24 | `docs/adr/2026-11-24/1121-reference-topologies.md` |
| pgBackRest, the derived Patroni image, and the Compose archive | Accepted 2026-11-24 | `docs/adr/2026-11-24/1111-backup-restore.md` |
| Programme closure: research-only v1.6.3 boundary | Accepted 2026-11-29; amended 2026-12-07 by ADR-2026-12-07-01 | `docs/adr/2026-11-29/1230-programme-boundary.md` |
| One contract, two generated hosts | Accepted 2026-12-01 | `docs/adr/2026-12-01/1358-one-contract-two-hosts.md` |
| Five test tiers; ADR-13 superseded | Accepted 2026-12-03 | `docs/adr/2026-12-03/five-test-tiers.md` |
| Email accounts and user-owned profiles | Accepted 2026-12-04; supersedes ADR-03, amends ADR-11 | `docs/adr/2026-12-04/01-email-accounts-user-owned-profiles.md` |
| Result emails via a gateway consumer | Accepted 2026-12-04 | `docs/adr/2026-12-04/02-notification-delivery.md` |
| Browser rebuild boundary and capability split | Accepted 2026-12-06 | `docs/adr/2026-12-06/browser-rebuild-boundary.md` |
| Remote accounts over HTTPS; amends the ADR-PC-001 second-machine client non-goal | Accepted 2026-12-07 | `docs/adr/2026-12-07/remote-accounts-client-boundary.md` |
| Line@date identity and one model with measurement families | Accepted 2026-12-12 | `docs/adr/2026-12-12/identity-and-naming.md` |
| Typed model claims; direction is one claim type | Accepted 2026-12-14 | `docs/adr/2026-12-14/typed-model-claims.md` |
| Expert assessment workflow; frozen self-contained dossier and diagnosis | Accepted 2026-12-14 | `docs/adr/2026-12-14/expert-assessment-workflow.md` |
| Deterministic shared PDF documents and report-email attachments (D1–D4) | Accepted 2026-12-22 | `docs/adr/2026-12-22/01-pdf-document-renderer.md` |
| Verified browser document exports, email receipts/preview, and document email identity | Accepted 2026-12-22 | `docs/adr/2026-12-22/02-verified-document-export-and-email-receipts.md` |
| The Four-Axis Analytical Model | Superseded for axes; accepted 2026-10-21 | `docs/adr/2026-10-21/four-axis-analytical-model.md` |
| The SQLite Per-Bar Store and Research Schema | Accepted 2026-10-24 | `docs/adr/2026-10-24/sqlite-store.md` |
| Config-Driven Engines and Per-Engine Reports | Accepted 2026-10-28 | `docs/adr/2026-10-28/config-driven-engines-and-reports.md` |
| Retirement of the Axis-Agreement Strategy | Accepted; superseded by `ladder-context` | `docs/adr/2026-10-30/axis-agreement-retirement.md` |
| Improvement Workflow and Audit Workflow (Superseded) | Superseded 2026-11-01 | `docs/adr/2026-10-30/governing-swarm-and-improvement-loop.md` |
| A Separate Cross-Engine Diagnosis Artifact | Accepted 2026-10-31 | `docs/adr/2026-10-31/diagnosis-artifact.md` |
| Separate the Model-Correctness Baseline from the Strategy-Edge Gate | Accepted 2026-11-01 | `docs/adr/2026-11-01/model-gate-separation.md` |
| Workflow Reset — Audit Workflow and Improvement Workflow | Accepted 2026-11-01 | `docs/adr/2026-11-01/workflow-reset.md` |
| Adopt a Local-First Tauri Platform and Defer the Team Cloud | Superseded 2026-11-12 | `docs/adr/2026-11-11/adopt-local-first-tauri-platform.md` |
| Adopt a Distributed Service-Based Architecture | Accepted 2026-11-12 | `docs/adr/2026-11-12/01-adopt-distributed-service-based-architecture.md` |
| Separate the Control Plane from the Data Plane | Accepted 2026-11-12 | `docs/adr/2026-11-12/02-two-plane-control-and-data.md` |
| Single Principal, No Accounts | Superseded by ADR-2026-12-04-01 | `docs/adr/2026-11-12/03-single-principal-no-accounts.md` |
| Content-Addressed Exchange and a Single Image | Accepted 2026-11-12 | `docs/adr/2026-11-12/04-content-addressed-exchange-and-single-image.md` |
| Svelte-Only Web Client | Accepted 2026-11-12 | `docs/adr/2026-11-12/05-svelte-only-web-client.md` |
| A Run Is the Full Pipeline | Accepted 2026-11-12 | `docs/adr/2026-11-12/06-a-run-is-the-full-pipeline.md` |
| Canonical Digest and the Determinism Claim Boundary | Accepted 2026-11-12 | `docs/adr/2026-11-12/07-canonical-digest-and-claim-boundary.md` |
| Retire the Static Download Site | Accepted 2026-11-12 | `docs/adr/2026-11-12/08-retire-static-download-site.md` |
| Add a Simulation Service and a Research Plane | Accepted 2026-11-12 | `docs/adr/2026-11-12/09-add-simulation-service.md` |
| Confine Python to Repository Governance | Superseded | `docs/adr/2026-11-12/10-python-boundary.md` |
| Profiles Are Organisational Scoping, Not a Security Boundary | Amended by ADR-2026-12-04-01 | `docs/adr/2026-11-12/11-profiles.md` |
| Desktop Distribution: Shell Now, Embedded Later, In-Process Never | Accepted 2026-11-12 | `docs/adr/2026-11-12/12-desktop-distribution.md` |
| Three Test Tiers: Fast, Composed, and Port Parity | Superseded by five test tiers | `docs/adr/2026-11-14/13-three-tier-testing.md` |
| Service Crate Boundaries for the Six-Service Split | Accepted 2026-11-14 | `docs/adr/2026-11-14/14-service-crate-boundaries.md` |
| Multi-Host Service Deployment Profile | Accepted 2026-11-20 | `docs/adr/2026-11-20/958-multi-host-deployment.md` |
| Internal TLS, Private CA and the Deferred mTLS Boundary | Accepted 2026-11-23 | `docs/adr/2026-11-23/1108-internal-tls.md` |
| Run v5 Resolution, Lineage and Worker Consumption | Accepted 2026-11-26 | `docs/adr/2026-11-26/1204-run-v5-resolution.md` |
| Object DR — One-Way Archive, Not Replication | Accepted 2026-11-26 | `docs/adr/2026-11-26/1227-minio-object-dr.md` |
| Keep Signal Computation in `quantrule-app::signal` | Accepted 2026-11-26 | `docs/adr/2026-11-26/1229-strategy-boundary.md` |
| Read-only programme and charter context | Accepted 2026-12-02 | `docs/adr/2026-12-02/1415-programme-view.md` |
| Artifact Key Ownership | Accepted 2026-12-05 | `docs/adr/2026-12-05/01-artifact-key-ownership.md` |
| Immutable Validation-Claim Identity and History | Accepted 2026-12-16 | `docs/adr/2026-12-16/immutable-claim-registry.md` |
| Typed Strategy Consumption of Validated Claims | Accepted 2026-12-16 | `docs/adr/2026-12-16/typed-strategy-consumption.md` |
| Rule-Pure Bollinger Bands with Mean Absolute Deviation | Accepted 2026-12-17 | `docs/adr/2026-12-17/bollinger-mad.md` |
| Narrow Numerical Exception for Choppiness Index | Accepted 2026-12-17 | `docs/adr/2026-12-17/choppiness-log.md` |
