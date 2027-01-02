# Evidence Spine — Claim to Delivery

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`characteristics.md`](characteristics.md), [`release-readiness.md`](release-readiness.md), [`threat-model.md`](threat-model.md), [`development-method.md`](development-method.md), [`../workflows/execution-plan.md`](../workflows/execution-plan.md), [`../workflows/release-operations.md`](../workflows/release-operations.md)
- Claim type: Behaviour Claim

This is the one-page bridge between the Software Architectures and Development
Methodologies teaching: every substantial change makes one coherent chain from
claim to evidence to release. It is a review map, not a new workflow; existing
workflows and human gates remain the authority.

## 1. The chain

```text
Claim (problem / behaviour / outcome / ADR)
  -> architecture characteristic + SMART target
  -> architecture style/boundary decision + ADR/limit
  -> methodology/lifecycle choice + feedback timing
  -> controls: tests, risk matrix, security threat model
  -> evidence: commands, observed results, limitations
  -> release: image/digest, SLI/release signal, recovery route, owner
  -> residual risk + review/next check
```

## 2. Checkpoint templates integrated into work

| Checkpoint | Question | Artifact in QuantRule |
|---|---|---|
| A — Context and first behaviour | Who is the user, what bounded behavior, what observation/limit? | Issue/plan claim + kata/change statement + first test/fixture |
| B — Operating model | What uncertainty, lifecycle, feedback, waits, change trigger? | Methodology decision record + execution plan work breakdown |
| C — Quality and risk | Top risks, strongest controls, effort, residual risk; one behaviour proven? | Risk control matrix + test/check evidence + review record |
| D — Architecture and changeability | One view, one flow, why this boundary, what breaks, authority, retry, contract change, discovery? | Architecture description + ADR + five questions + fitness checks |
| E — Delivery and recovery | Reproduce, integrate, release exposure/signal/owner, recovery state/contracts/effects, residual? | Release note readiness fields + gate evidence + rollback/recovery record |

At each checkpoint record: **Claim** (what improved), **Evidence** (artifact or
observation), **Limit** (what it does not prove), **Decision** (accept, revise,
narrow, stop; owner and revisit trigger).

## 3. Definition of done for a change

1. Claim is falsifiable and linked to the affected characteristic or defect.
2. Scope/non-goals are bounded; no unrelated change or hidden dependency.
3. The smallest end-to-end increment is implemented and demonstrated.
4. Tests use an independent oracle and include edges/negative/boundary cases
   where applicable; determinism/causality/boundary invariants hold.
5. Security abuse cases/threat-model impact are considered; secrets/ownership
   boundaries remain intact.
6. Documentation/types/contracts are updated and links/terms/doc-length pass.
7. Verification table records actual commands and observed results; failures
   and limits are visible, not hidden.
8. Review decision and AI/agent transparency are recorded; residual risk has an
   owner and next check.
9. Release/rollback path is understood when the change ships; cleanup completes.

## 4. Common failure modes to reject

Feature-list kata without a bounded problem; unfalsifiable claim; too many
characteristics; style chosen before characteristics; lifecycle chosen because
it is fashionable; checkpoints treated as theatre; tests sharing the code's
wrong assumption; documentation describing code but not decisions; hidden AI
use or unverified AI output; another person cannot run it; unstated residual
risk; no evidence or limit. The human remains the final acceptance authority.
