# Course Deliverables

This folder holds the submission-ready course artifacts for the QuantRule
research platform, based on the verified `v2.6.0` submission baseline and
refreshed on 2027-01-02 with current assurance evidence, test inventory, and
PDFs after the `v2.8.0` release. The Markdown in each `src/` folder is
authoritative; the PDFs in `deliverables/` are generated submission artifacts.
The released `v2.7.0` and `v2.8.0` release notes remain immutable history.

```text
docs/course/
  architecture/
    src/
      diagrams/
    deliverables/
  methodology/
    src/
    deliverables/
    test-inventory.md
```

## General notes

Read [`methodology/src/00-general-notes.md`](methodology/src/00-general-notes.md)
first: it states the individual work split, named contributor and contribution,
AI transparency summary, how to run/verify, the reading map for every course
requirement, and known gaps.

## Architecture

| Deliverable | Source | PDF |
|---|---|---|
| Kata | `architecture/src/01-kata.md` | `architecture/deliverables/01-kata.pdf` |
| Architecture characteristics | `architecture/src/02-architecture-characteristics.md` | `architecture/deliverables/02-architecture-characteristics.pdf` |
| Architecture description | `architecture/src/03-architecture-description.md` | `architecture/deliverables/03-architecture-description.pdf` |
| User journey and value | `architecture/src/04-user-journey-and-value.md` | `architecture/deliverables/04-user-journey-and-value.pdf` |
| Deployment and operations | `architecture/src/05-deployment-and-operations.md` | `architecture/deliverables/05-deployment-and-operations.pdf` |
| Architecture diagram | `architecture/src/diagrams/system-architecture.svg` / `.png` | embedded in 03 |
| Run-flow diagram | `architecture/src/diagrams/run-flow.svg` / `.png` | embedded in 03 and Checkpoint D |

## Methodology

| Deliverable | Source | PDF |
|---|---|---|
| General notes | `methodology/src/00-general-notes.md` | `methodology/deliverables/00-general-notes.pdf` |
| Project overview | `methodology/src/00-project-overview.md` | `methodology/deliverables/00-project-overview.pdf` |
| Checkpoint A | `methodology/src/checkpoint-a-context.md` | `methodology/deliverables/checkpoint-a-context.pdf` |
| Checkpoint B | `methodology/src/checkpoint-b-operating-model.md` | `methodology/deliverables/checkpoint-b-operating-model.pdf` |
| Checkpoint C | `methodology/src/checkpoint-c-quality-evidence.md` | `methodology/deliverables/checkpoint-c-quality-evidence.pdf` |
| Checkpoint D | `methodology/src/checkpoint-d-architecture-changeability.md` | `methodology/deliverables/checkpoint-d-architecture-changeability.pdf` |
| Checkpoint E | `methodology/src/checkpoint-e-delivery-observation-recovery.md` | `methodology/deliverables/checkpoint-e-delivery-observation-recovery.pdf` |
| Security self-check | `methodology/src/security-self-check.md` | `methodology/deliverables/security-self-check.pdf` |
| Full test inventory | `methodology/test-inventory.md` | Markdown (listed in General Notes and Checkpoint C) |

## Build

```bash
tools/course/build_pdfs.sh
```

The build uses a Dockerized Pandoc/XeLaTeX image. It requires Docker and network
access on the first run to pull the image. The PDFs are committed; rebuild them
only when the source changes. Diagram PNGs are embedded via the source directory
resource path in the build script.

## Boundary

- The architecture sources describe the distributed platform in
  [`docs/architecture/`](../architecture/README.md): seven services, browser and
  command shell, Postgres/MinIO/RabbitMQ, and a separate simulation research
  plane. The `v2.6.0` baseline is retained and current assurance evidence is
  refreshed; where they differ, the living architecture documentation governs.
- Distribution is the container image and GitHub Release assets; the static
  download page and desktop distribution are retired.
- No candle data, credentials, or private run artifacts belong in this folder.
- The product supports multiple individual users; profiles are user-owned
  organisational scopes, not tenants.
