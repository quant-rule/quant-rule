# Architecture Deliverables

- Status: Final; submission-ready for the v2.6.0 snapshot
- Course: CM0639 Software Architectures
- Claim type: Behaviour Claim
- Plan: [`docs/execution-plans/2027-01-01/cm0639-course-compliance-remediation.md`](../../execution-plans/2027-01-01/cm0639-course-compliance-remediation.md)

## Sources

| Source | Purpose |
|---|---|
| `src/01-kata.md` | One-page product kata (description, users, requirements, context/non-goals) |
| `src/02-architecture-characteristics.md` | Selected course-listed characteristics (8) and domain drivers (5), with 4 deliberately not optimized; SMART targets, measurements, observed evidence |
| `src/03-architecture-description.md` | Current seven-service architecture, code references, contracts, ADRs, changeability |
| `src/04-user-journey-and-value.md` | Users, first run, accounts/HTTPS, research loop, value |
| `src/05-deployment-and-operations.md` | Deployment, topology, configuration, health, backup, rollback, release |
| `src/diagrams/system-architecture.svg/.png` | Electronic architecture view: actors, boundary, components, flows, authoritative data, contracts, trust boundary |
| `src/diagrams/run-flow.svg/.png` | Electronic run-flow view |

## Deliverables

The PDFs in `deliverables/` are the submission copies. They are generated from
the source Markdown by `tools/course/build_pdfs.sh`; the source Markdown is
authoritative. The diagrams are embedded in `03-architecture-description.md`
and Checkpoint D.

## Boundary

Current snapshot is the distributed platform of `v2.6.0`: seven services, seven
binaries, one image, browser and command shell clients, Postgres/MinIO/RabbitMQ
on internal TLS, and a separate simulation research plane. The desktop
distribution is retired. Distribution is the container image and GitHub Release
assets; the static download page is retired. Where this package and
[`docs/architecture/`](../../architecture/README.md) differ, the living
architecture documentation governs.
