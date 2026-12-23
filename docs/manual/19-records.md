# 19. Records, Results, Evidence, and Reports

- Status: Current in v2.5.0
- Audience: operator, reviewer, and human decision owner
- Related: [Backtest](06-backtest.md), [Improvement](07-improvement.md), [Operations](08-operations.md), [Glossary](11-glossary.md)

## Goal

Know which artifact is the result, which one is evidence, which one is a report,
and where each one is stored.

## Before you start

| Need | Value |
|---|---|
| Run | A coupled `run_id` with `status: succeeded` and a canonical digest |
| Profile | The profile that owns the run and its artifacts |
| Access | The shell or browser, plus the operations screen |

## Steps

| # | Shell | Browser | Expect |
|---:|---|---|---|
| 1 | `quantrule run status <run_id>` | Backtests → open the run | Four stage states, artifact hashes, and the canonical digest |
| 2 | `quantrule run report <run_id>` | Run report | Published metrics and monthly returns |
| 3 | `quantrule run export <run_id> --format pdf --out report.pdf` | Run report → Download PDF | The server PDF saved atomically; Markdown/CSV export and `research export`/`simulation export` follow the same presentation-only rule |
| 4 | `quantrule run email <run_id>` (or `run email preview <run_id>`) | Run report → Email report to me / Preview email | A read-only preview or a receipt for the signed-in account with message bytes and attachment audit; `research email`/`simulation email` send the comparison/review PDF only to the same verified account |
| 5 | `quantrule run lineage <run_id>` | Packs → Lineage | The recorded references and pack provenance |
| 6 | `quantrule operations` | Operations | Retention, permanent evidence, and the last cleanup |

## Record types

| Term | Meaning | Is it evidence? |
|---|---|---|
| Result | The published numbers and artifact bytes of one run | Not until the run succeeds and the hashes verify |
| Evidence | A succeeded coupled run with `run_id`, provenance, canonical digest, and verified artifact hashes | Yes |
| Governed evidence | Evidence with a pre-registration and a human decision | Yes, stronger |
| Report | A human-readable rendering of published numbers | No |
| Email | A delivery copy of a report and its attachments | No |
| Artifact | A file in the run or stage bundle | Only as part of a verified run |
| Lab | A retired local backtest bundle | No; historical |
| Run workspace | A local directory holding fetched artifacts and command output | No |
| Verification | Two equivalent runs with equal canonical digests | Operational proof, not research evidence |

A **result** is not evidence by itself. A **report** is not evidence. A
**PDF** (run report, research comparison, or simulation review) is a
server-generated presentation copy, not evidence, and leaves the canonical
record and digest unchanged. An **email** is not evidence. Evidence is the
succeeded run record plus its canonical digest and verified artifact set.

Preview output is configuration proof, not verification evidence: a
`--preview` run executes nothing and leaves every executed lab row `Unverified`.

## Where each record lives

| Layer | Where it lives | Permanent? | In Git? |
|---|---|---|---|
| Run and research records | Evidence service database | Yes | No |
| Artifact bytes | Object store, addressed by hash | Yes | No |
| Fetched artifacts and status | A run workspace under `$QUANTRULE_DATA_ROOT` | Operator-managed | No |
| Written verification record | `docs/reports/<date>/<file>.md` | Yes | Yes, when committed |
| Release and improvement records | `docs/releases/` and `docs/improvement/` | Yes | Yes |
| Report export | Generated on demand as Markdown/CSV text or a server-generated PDF, or a committed Markdown/CSV record | No | Optional |
| Email | Mailpit named volume on the accounts stack, or the operator's relay | Survives `make accounts-down`; `make accounts-reset` deletes it | No |
| Lab | `data/labs/` historical records | No | No |

The canonical copy of evidence is the run record and the object store. A written
report in the repository is a small, reviewable record of that evidence; it is
not a replacement for the canonical bytes. Raw artifacts are never committed.

## What "saved on the repo" means

A repository record contains the run id, data version, config hash, image
digest, canonical digest, artifact hashes, commands, and pass/fail result. It
does not contain the multi-gigabyte artifact bundle. When a reviewer needs the
bytes, they fetch them through the gateway by id and verify their hashes.

A lab is historical. The current output location is a run workspace; do not
create a new lab or cite one as current evidence.

## What it proves

**Verification.** The record proves which run was accepted, which inputs and
image produced it, and whether the artifacts and digest were intact. It does not
prove an edge, accept a baseline, or replace the canonical run record.

## Failure

| Symptom | Meaning | Next action |
|---|---|---|
| `digest: none` | The run did not succeed | Read `run status`; do not cite the result |
| Artifact hash mismatch | Storage or transfer defect | Re-fetch; do not use the bytes |
| Email receipt `sent: false` | Already sent, rate-limited, or mail unavailable | Read the reason; do not treat the email as evidence |
| Report `unavailable` | The run has no published metrics | Read the note; do not substitute a zero |
| Lab cited as current | A retired local bundle | Replace it with a `run_id` and canonical digest |

## Related

- [Backtest](06-backtest.md)
- [Improvement](07-improvement.md)
- [Operations](08-operations.md)
- [Glossary](11-glossary.md)
- [Run Contract](../workflows/run-contract.md)
