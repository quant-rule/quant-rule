# Methodology Deliverables

- Status: Final; submission-ready `v2.6.0` baseline, refreshed 2027-01-02 with current assurance evidence
- Course: CM0639 Development Methodologies
- Claim type: Behaviour Claim
- Plan: [`docs/execution-plans/2027-01-01/cm0639-course-compliance-remediation.md`](../../execution-plans/2027-01-01/cm0639-course-compliance-remediation.md); current gap closure [`2027-01-02/course-teachings-gap-closure.md`](../../execution-plans/2027-01-02/course-teachings-gap-closure.md)
- Release: [`docs/releases/2026-12-31/v2.6.0.md`](../../releases/2026-12-31/v2.6.0.md); current tree at `v2.8.0` plus 2027-01-02 refresh

> **Refresh note.** Current release: `v2.8.0` (2027-01-02); this course
> package keeps the verified `v2.6.0` submission baseline and refreshes the
> inventory/PDF/evidence counts for the current tree. The authoritative tag map
> is [`docs/releases/README.md`](../../releases/README.md).

Each checkpoint has two layers: a spoken script in the first person, then a
compact evidence appendix with exact tests, commands, and links. The spoken
script for A runs 45-60 seconds; B is about three minutes. The spoken scripts
carry the claim, evidence, limit, and decision in prose. The appendices carry
the traceable detail. General Notes gives the work split, contribution, AI
summary, how to run, reading map, and known gaps. Appendix length varies with
the evidence included; the course prescribes no page cap for the hand-in
source. The execution plan records the human-approved page-count exception:
General Notes 3 pages, overview 1, Checkpoint A 2, B 3, C 3, D 5, E 5, and
security self-check 6; the detailed appendices are retained.

## Sources and deliverables

| Source / artifact | Deliverable / use |
|---|---|
| `src/00-general-notes.md` | `deliverables/00-general-notes.pdf` — work split, contribution, AI, run instructions, reading map, gaps |
| `src/00-project-overview.md` | `deliverables/00-project-overview.pdf` |
| `src/checkpoint-a-context.md` | `deliverables/checkpoint-a-context.pdf` |
| `src/checkpoint-b-operating-model.md` | `deliverables/checkpoint-b-operating-model.pdf` |
| `src/checkpoint-c-quality-evidence.md` | `deliverables/checkpoint-c-quality-evidence.pdf` |
| `src/checkpoint-d-architecture-changeability.md` | `deliverables/checkpoint-d-architecture-changeability.pdf` |
| `src/checkpoint-e-delivery-observation-recovery.md` | `deliverables/checkpoint-e-delivery-observation-recovery.pdf` |
| `src/security-self-check.md` | `deliverables/security-self-check.pdf` — L23 self-check |
| `test-inventory.md` | Complete Rust/Bun/e2e test inventory (Markdown; not a PDF) |

The course baseline scope is release `v2.6.0` (the current living release is
`v2.8.0`): seven services in one image, browser and command shell clients,
seven binaries, ten long-running containers plus one-shot setup/migration
jobs, accounts/profiles over HTTPS for remote deployment, and the retired
desktop distribution. The product is single-host supported and supports
multiple individual users; it is not a team or tenant product.
