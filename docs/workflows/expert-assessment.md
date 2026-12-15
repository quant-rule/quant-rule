# Expert Assessment Workflow

- Date: 2026-12-14 (UTC)
- Status: Current; approved 2026-12-14
- Scope: assembling a frozen, self-contained dossier for an external expert and recording the expert's diagnosis
- Owner: Orchestrator (assembly), Technical Writer (briefing), Reviewer (verification), Human (scope, send, triage)
- Contract: [`AGENTS.md`](../../AGENTS.md) sections 5, 6, 7, 9, 11, 12, 13, and 14
- Claim type: ADR (Architecture Decision)
- Related: [`docs/workflows/README.md`](README.md), [`docs/workflows/recordkeeping.md`](recordkeeping.md), [`docs/assessments/README.md`](../assessments/README.md), [`docs/architecture/decision-layers.md`](../architecture/decision-layers.md)

## 1. Purpose

The Expert Assessment Workflow packages a frozen system snapshot into one
self-contained dossier addressed to an external expert and records the expert's
answer. It answers one question: what does an expert need to understand this
subject from first principles and advise us on the next fundamental decision?

It is a packaging and briefing workflow. It does not audit, refactor, run
research, accept a baseline, or implement the expert's advice.

## 2. When to use

Use it when:

- a fundamental question about model, strategy, execution, portfolio, data,
  platform/architecture, or security needs independent expert advice;
- the evidence must be frozen and the expert must receive every needed
  document, code file, test, config, registry, and report in full;
- a previous path is blocked and the next decision needs an outside assessment.

Do not use it when:

- a defect or contract drift is known: use the [Audit Workflow](audit-workflow.md);
- the problem is structural: use the [Refactor Workflow](refactor-workflow.md);
- a new capability is being specified: use [Requirements & Design](requirements-design.md);
- a model, strategy, or portfolio hypothesis needs an experiment: use
  [Model Research](model-research.md), [Strategy Research](strategy-research.md),
  or [Portfolio Research](portfolio-research.md);
- a release or incident is being handled: use [Release & Operations](release-operations.md).

## 3. Stages

| Stage | Question | Owner | Output | Gate |
|---|---|---|---|---|
| 1. Request | Which decision, subject, audience, and questions? | Human + Orchestrator | Assessment ID, scope, audience | Human request |
| 2. Freeze | Which commit, release, identities, and files are the evidence? | Orchestrator | Snapshot metadata | Clean tracked snapshot |
| 3. Briefing | What must the expert understand and decide? | Technical Writer + Orchestrator | `ASSESS-<id>.briefing.md` | Human approves framing |
| 4. Manifest | What is included in full, and what is excluded and why? | Orchestrator + Reviewer | `ASSESS-<id>.manifest.json` | Complete inclusion list |
| 5. Build | Assemble the self-contained Markdown and PDF | Implementation Agent / `qr-governance assessment build` | `ASSESS-<id>.md`, `.pdf` | Build passes |
| 6. Verify | Is every evidence file present, legible, and safe to share? | Reviewer + Test Engineer | Verification record | Human review before send |
| 7. Send | Send the dossier to the expert | Human | Sent dossier | Human action |
| 8. Diagnosis | Record the expert's answer in Markdown and PDF | Technical Writer + Human | `diagnosis/ASSESS-<id>.md`, `.pdf` | Both formats present |
| 9. Triage | Which workflow owns each recommendation? | Human + Orchestrator | Links to existing records | Human decision |

## 4. Roles and boundaries

| Role | Responsibility | Boundary |
|---|---|---|
| Orchestrator | Freeze snapshot, assemble manifest, run builder and checker | No system changes; no findings |
| Technical Writer | Write the expert-facing briefing and transcribe the diagnosis | No technical editing of the expert's answer |
| Architect | Frame architecture, constraints, and options for a CS/architecture audience | No approval |
| Reviewer / Test Engineer | Verify completeness, evidence presence, exclusions, legibility, and PDF/MD pairing | Cannot waive a missing evidence file |
| Human | Approve scope and questions, send, receive, triage, accept residual risk | Sole decision owner |
| External Expert | Read and answer the questions | Response is evidence, not approval |

## 5. Inputs and outputs

| Item | Path or shape | Owner |
|---|---|---|
| Assessment request | Human instruction or `docs/workflows/templates/expert-assessment.md` | Human |
| Briefing | `docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-<id>.briefing.md` | Technical Writer |
| Manifest | `docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-<id>.manifest.json` | Orchestrator |
| Dossier Markdown | `docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-<id>.md` | Builder |
| Dossier PDF | `docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-<id>.pdf` | Builder |
| Diagnosis Markdown | `docs/assessments/<YYYY-MM-DD>/diagnosis/ASSESS-<id>.md` | Technical Writer |
| Diagnosis PDF | `docs/assessments/<YYYY-MM-DD>/diagnosis/ASSESS-<id>.pdf` | Builder |
| Assessment index | `docs/assessments/README.md` | Orchestrator |

## 6. Evidence and inclusion rules

- The briefing carries an explicit **Evidence** section describing what the
  evidence says, including negative results, failed cells, and limitations.
- The manifest names every included file in an ordered list of parts. Every
  included file is copied into the merged Markdown and PDF **in full**. A path
  or link is not an entry.
- For a model/strategy/portfolio subject, include the full contracts, registry,
  evidence reports, relevant source, tests, and workflow gates. For a CS or
  security subject, include architecture, services, ADRs, source, tests,
  configs, and open findings.
- The snapshot commit is recorded. Included repository files are read from
  `git show <snapshot_commit>:<path>` at build time so later edits cannot
  silently change a historical dossier.
- Exclude secrets, credentials, private keys, raw candle sources, local scratch,
  `target/`, `node_modules/`, and machine-specific files. Exclusions are listed
  with reasons.
- The dossier and diagnosis are always saved in `.md` and `.pdf`. The `.md` is
  the authoritative text; the PDF is generated from it.

### Inclusion profiles

| Audience | Required manifest parts |
|---|---|
| `quant` | Product/architecture context, model/strategy/portfolio contract and identities, registry and claims, full evidence reports (including negative results), workflow gates, and relevant implementation/tests |
| `cs-architecture` | Architecture, module map, service/deployment contracts, ADRs, relevant source and tests, configs, and open findings |
| `security` | Trust boundaries, auth/account contracts, deployment and secret-handling docs, relevant source/tests, and security audits/reviews |
| `full` | The union of the applicable profiles; split into ordered parts when the whole dossier is too large |

A profile never omits an evidence report that contradicts the subject; negative
results and exclusions are part of the dossier, not an appendix to hide.

## 7. Human gates

| Gate | Human action |
|---|---|
| Scope | Approve subject, audience, snapshot, questions, and exclusions |
| Briefing | Approve the expert-facing briefing before build |
| Send | Review the complete dossier and send it |
| Diagnosis | Supply the answer; approve the metadata header and transcription |
| Triage | Decide which existing workflows receive each recommendation |

## 8. Green criteria

A workflow run is green when:

- the manifest validates; every included file is read from the recorded snapshot
  and hashed; exclusions are listed;
- the briefing contains an Evidence section and the dossier has a dedicated
  evidence part with the full reports;
- the merged Markdown and PDF both exist, are non-empty, and contain a file
  marker for every included file;
- the dossier Markdown and PDF carry the same evidence and briefing content;
- no secret, raw data, generated directory, or untracked file is included;
- the checker passes and a human reviews the dossier before it is sent;
- a diagnosis has both `.md` and `.pdf`, named with the same assessment ID, and
  preserves the expert's technical content.

## 9. Artifacts and records

| Artifact | Path | Owner | Status vocabulary |
|---|---|---|---|
| Assessment index | `docs/assessments/README.md` | Orchestrator | Current |
| Dossier briefing | `docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-<id>.briefing.md` | Technical Writer | append-only snapshot |
| Manifest | `docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-<id>.manifest.json` | Orchestrator | draft, sent, answered, closed, superseded |
| Dossier | `docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-<id>.md`, `.pdf` | Builder | snapshot |
| Diagnosis | `docs/assessments/<YYYY-MM-DD>/diagnosis/ASSESS-<id>.md`, `.pdf` | Technical Writer / Builder | received |

Assessment ID: `ASSESS-YYYY-MM-DD-NN`; assigned once, never reused. The date
folder is the UTC date in the assessment ID; `dossier/` and `diagnosis/` are
siblings under that folder.

## 10. Commands

```text
qr-governance assessment build --manifest docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-<id>.manifest.json
qr-governance assessment render --md docs/assessments/<YYYY-MM-DD>/diagnosis/ASSESS-<id>.md --pdf docs/assessments/<YYYY-MM-DD>/diagnosis/ASSESS-<id>.pdf
qr-governance check --checker assessments
```

`build` reads included files from the recorded snapshot commit, verifies the
briefing, refuses excluded/secret/raw paths, and writes the Markdown and PDF.
`render` converts a diagnosis Markdown to PDF with the same renderer; it refuses
an output outside a dated `docs/assessments/<YYYY-MM-DD>/diagnosis` folder unless
`--allow-outside` is passed.

## 11. Stop conditions

Stop and record the reason when:

- a needed file is missing from the snapshot, binary/unsupported, or would
  require including a secret or raw data source;
- the manifest and the brief disagree on scope or evidence;
- the PDF converter is unavailable and the final dossier cannot be produced;
- a diagnosis has no authoritative Markdown source or the expert's content
  would need technical editing;
- a request asks to change the system, run a new experiment, or accept a baseline
  inside this workflow.

## 12. Handoff

The expert's diagnosis is triaged into the owning workflow: Audit for defects,
Refactor for structure, Requirements & Design for a new capability, Model or
Strategy or Portfolio Research for hypotheses, Data Lifecycle for data, or an
ADR for a structural decision. The assessment workflow itself creates no
findings and changes no code.

## 13. Related documents

- [`docs/assessments/README.md`](../assessments/README.md)
- [`docs/workflows/recordkeeping.md`](recordkeeping.md)
- [`docs/workflows/README.md`](README.md)
- [`AGENTS.md`](../../AGENTS.md)
