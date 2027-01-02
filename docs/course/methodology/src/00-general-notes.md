# General Notes — CM0639 Project (QuantRule)

## Project and audience

QuantRule is a deterministic research platform that turns an OHLCV hypothesis
into reproducible, portfolio-constrained evidence. This package is written for
the person who takes the project over after Santiago Rojas: it states what the
system is, how to run it, where each course requirement is answered, what was
verified, and what remains a limit.

- **Project type:** individual project (sole human contributor and decision
  owner: Santiago Rojas).
- **Course baseline / current tree:** the package keeps the verified `v2.6.0` (2026-12-31) submission baseline and is refreshed 2027-01-02 after the `v2.7.0` release with current assurance evidence and test inventory; `v2.7.0` is the current living release.
- **Repository:** `quant-rule/quant-rule`; all files and the full commit history
  are the submission. The source Markdown in `docs/course/` is authoritative;
  PDFs under `docs/course/**/deliverables/` are generated from it.
- **Course modules:** Software Architectures (CM0639 module 1) and Development
  Methodologies (CM0639 module 2), combined 12-CFU project.

## Work split and contribution

There is no team: Santiago Rojas is the sole human contributor, decision owner,
and examiner-facing explainer. Santiago Rojas owns the problem, scope,
requirements, architecture choices, acceptance decisions, residual-risk
acceptance, and every claim in this package. Santiago Rojas wrote or reviewed
the claims and verified them against the repository, tests, and independent
rules.

AI assistance is disclosed per work item in
[`docs/ai-transparency-log/`](../../../ai-transparency-log/). The material
course-package logs are:

- `docs/ai-transparency-log/2026-11-16/course-methodology-10-10.md`
- `docs/ai-transparency-log/2026-11-16/course-methodology-v1.0.0.md`
- `docs/ai-transparency-log/2026-11-16/course-methodology-tag-consistency.md`
- `docs/ai-transparency-log/2027-01-01/cm0639-course-compliance-remediation.md`
  (this remediation work item)
- `docs/ai-transparency-log/2027-01-02/course-teachings-verification-closure.md`
  (final verification closure)
- the per-work-item logs for the distributed platform, simulation, profiles,
  accounts, model, and gate described by the architecture logs from
  `2026-11-12` onward.

AI contributions in this project include drafting and editing documentation,
proposing architecture options, writing implementation/tests under approved
plans, and running verification commands. The AI did not approve the plan,
choose product direction unilaterally, accept residual risk, or verify claims
without a recorded command or source. Santiago Rojas reviewed each output and
retained responsibility for corrections and rejected suggestions; see the logs
for the recorded rejected options and lessons. Santiago Rojas must be able to
explain every submitted claim and artifact in their own words at the oral
check; the AI record is evidence of assistance, not a substitute for that
understanding.

## Claim, method, and evidence in one line

For one quantitative researcher on one dataset, QuantRule produces one evidence
bundle and two equivalent runs over the same inputs and image digest produce
the same canonical digest, measured by a two-run comparison through the
gateway, with the limitation that a digest says nothing about whether the rule
has an edge. The lifecycle is iterative/incremental with pre-registered frozen
hypothesis increments; the platform may iterate freely, a hypothesis may not.
The claim, the architecture characteristics, and the evidence limits are
developed in Checkpoints A–E.

## How to run and verify

Prerequisites: Docker Engine or Podman Compose on Linux, or the Windows Compose
path in the README; Bun for the browser checks and the gate; Rust through the
pinned `rust-toolchain.toml`. No Python is used or present in the image.

```bash
make up          # create secrets/PKI, build, start, wait for health, print URL
make verify      # submit two equivalent fixture configs; print canonical digest
make down        # stop, keep volumes
make reset       # stop and delete volumes, with confirmation
make gate        # full workspace gate (Rust, governance, browser)
tools/course/build_pdfs.sh   # rebuild this course package (Docker + network)
```

At the `v2.6.0` baseline tag `make up` prints `QuantRule v2.6.0 ready →
http://localhost:8080`; on the current refreshed `v2.7.0` tree it prints the
current version. The supported deployment is single-host; browser and command
shell are the two clients. For multi-user remote access use accounts mode over
HTTPS; for the token-lab path use `make remote` only on a private network or
behind TLS. The run contract, recovery, and configuration are in
[`05-deployment-and-operations.md`](../../architecture/src/05-deployment-and-operations.md)
and the repository [`README.md`](../../../../README.md).

## Reading map

| Course requirement | Where it is answered |
|---|---|
| Kata (description, users, requirements, context/non-goals) | [`01-kata.md`](../../architecture/src/01-kata.md) |
| Architecture characteristics, rating, SMART target, evidence | [`02-architecture-characteristics.md`](../../architecture/src/02-architecture-characteristics.md) |
| Architecture description with code references and ADR links | [`03-architecture-description.md`](../../architecture/src/03-architecture-description.md) |
| Electronic architecture and run-flow diagrams | [`system-architecture.png`](../../architecture/src/diagrams/system-architecture.png), [`run-flow.png`](../../architecture/src/diagrams/run-flow.png), embedded in 03 and Checkpoint D |
| User journey and product value | [`04-user-journey-and-value.md`](../../architecture/src/04-user-journey-and-value.md) |
| Deployment, operations, backup, rollback, release | [`05-deployment-and-operations.md`](../../architecture/src/05-deployment-and-operations.md) |
| Checkpoint A — context and first behaviour | [`checkpoint-a-context.md`](checkpoint-a-context.md) |
| Checkpoint B — SDLC, flow, feedback, change | [`checkpoint-b-operating-model.md`](checkpoint-b-operating-model.md) |
| Checkpoint C — risks, tests, review, AI, residual risk | [`checkpoint-c-quality-evidence.md`](checkpoint-c-quality-evidence.md) |
| Checkpoint D — architecture, flows, choices, unknowns | [`checkpoint-d-architecture-changeability.md`](checkpoint-d-architecture-changeability.md) |
| Checkpoint E — build, CI/CD, release, monitoring, recovery | [`checkpoint-e-delivery-observation-recovery.md`](checkpoint-e-delivery-observation-recovery.md) |
| Every test case (Rust and browser) | [`../test-inventory.md`](../test-inventory.md) (complete generated inventory) |
| Security self-check (threats, tests, pipeline, residual risk) | [`security-self-check.md`](security-self-check.md) |
| Risk control matrix | Checkpoint C, §Evidence appendix |
| Decision records | Architecture decisions in [`docs/adr/README.md`](../../../adr/README.md); methodology decision record in Checkpoint B |
| AI transparency | [`docs/ai-transparency-log/`](../../../ai-transparency-log/) and this section |
| Reproducible build/run | Repository [`README.md`](../../../../README.md), [`05-deployment-and-operations.md`](../../architecture/src/05-deployment-and-operations.md) |

## Evidence snapshot and known gaps

- **Verified on this snapshot:** repository tests and governance checkers in the
  current tree; release `v2.6.0` release note records the full gate, release
  workflow gates, composed tier, staging digest, SBOM, CVE gate, and `/health`
  digest check. The exact test names are listed in the test inventory; the exact
  observed gate counts are recorded in the current AI log and release records.
- **Not claimed / missing:** no hosted production environment; the supported
  deployment is single-host and self-hosted. Real HA/failover, a signed image, a
  public CA/public deployment, production v3 deployment, and v3 rolling-update
  continuity are permanent non-goals. The maximum lab HA claim is `Simulated HA`.
  Cross-machine determinism and a second-day/second-machine reviewer rerun are
  reviewer-executed, not claimed as observed here. The release image is unsigned
  by design; the open security residual risks are listed in the security
  self-check and `docs/architecture/security.md`.
- **Test boundaries:** the inventory lists **5,551 Rust** test cases (70
  ignored separately), **404 Bun** unit tests (404 pass, 0 fail on this
  worktree), and **250 Playwright** e2e source titles. Ignored tests are listed
  separately in the inventory. It does not imply every opt-in tier was executed
  on this machine. Live composed, multi-host, HA, and DR tiers are opt-in and
  are not run by a docs-only change.
- **Course boundary:** written exams and the oral check are separate assessment
  components; this repository prepares the project hand-in and reference
  evidence, not written-exam answers. Santiago Rojas must keep the instructor's
  read access and the submission deadline current.
