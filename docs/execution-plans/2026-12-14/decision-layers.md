# Decision Layers and Autonomous Research Campaign

- Date: 2026-12-14 (UTC)
- Status: In Progress
- Owner: Human
- Coordinator: agent session
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md), [Execution Plan](../../workflows/execution-plan.md)
- Claim type: Behaviour Claim
- Approval: the human approved the full documentation implementation and the
  bounded autonomous campaign on 2026-12-14.

## 1. Intent

Make the model/strategy/execution/portfolio/analytics boundary, the EV and
model-information definitions, the Phase 0 diagnosis, and the autonomous
research campaign explicit in one place, so a human or an agent operator knows
what each layer produces, what it must not produce, and which document owns the
rule.

Replace the absolute "no automatic selection loop, no try-until-pass" rule with
a bounded autonomous campaign: agents may generate, run, rank, and propose
exploratory cells; automatic promotion to validation and automatic baseline
acceptance remain forbidden.

## 2. Current state

The one-way decision stack and the numeric model-output rule are in `AGENTS.md`
§2 and §3. The stage contracts are in `docs/config/2026-11-06/engine-artifacts.md`.
The research tiers are in the Improvement Workflow, Model Research, Strategy
Research, Portfolio Research, the Research Mandate, and the charter template.
The exact layer table, the EV-versus-information definition, the Phase 0
diagnosis, and the autonomous-campaign rule are not stated in one place.

## 3. Scope

Included:

- A new living architecture document, `docs/architecture/decision-layers.md`.
- Phase 0 diagnosis and the autonomous campaign in the Improvement Workflow.
- Intake diagnosis and candidate premises in Model Research.
- Net EV and the no-model-rescue rule in Strategy Research; account EV in
  Portfolio Research.
- The bounded autonomous campaign in `AGENTS.md`, the Research Mandate, and the
  charter template.
- A proposed model-amplification charter with the candidate premises.
- The EV-versus-expectancy note in the metric dictionary and the product/agent
  clarification in the improvement manual.
- Index, changelog, AI log, and governance checks.

Excluded:

- No code, schema, migration, model, strategy, execution, or portfolio behavior
  change.
- No model baseline, strategy baseline, portfolio baseline, or edge claim.
- No approval of the proposed model-amplification cells; the charter remains
  `Proposed` until the human approves exact cells and configs.
- No change to the product command path: nothing auto-submits, auto-compares, or
  auto-accepts.

## 4. Decisions

| Decision | Chosen | Consequence |
|---|---|---|
| Layer table authority | New `decision-layers.md` | One canonical table; stage contracts stay linked, not duplicated |
| Autonomous loop | Bounded campaign | Agents may loop inside a pre-registered budget and correction |
| Promotion | Human only | Validation and baseline acceptance are never automatic |
| Diagnosis | Phase 0, read-only on `model_dev` | Route to model, strategy, execution, portfolio, or stop before a program |
| Candidate premises | Proposed charter | No run until the human approves exact cells and configs |
| Multi-timeframe alignment | Strategy context unless a new per-timeframe measurement is approved | The model stays per-timeframe |

## 5. Acceptance criteria

- The layer table and the EV/model-information definitions exist in one current
  architecture document.
- The Improvement Workflow contains Phase 0 and the bounded autonomous campaign.
- `AGENTS.md` no longer contains the absolute no-loop rule and points to the new
  document.
- Model Research lists the amplification candidates as premises, not an approved
  program.
- Strategy Research defines net EV and states that a failed strategy does not
  trigger a model change.
- The charter template records the diagnosis, campaign budget, selection rule,
  correction scope, and human promotion gate.
- The proposed model-amplification charter exists and is `Proposed`.
- Governance and docs checks pass.

## 6. Work breakdown

| Phase | Work | Paths |
|---|---|---|
| D1 | Write the layer, EV, diagnosis, and authority document | `docs/architecture/decision-layers.md` |
| D2 | Add Phase 0 and the autonomous campaign | `docs/workflows/improvement-workflow.md` |
| D3 | Add intake diagnosis and candidate premises | `docs/workflows/model-research.md` |
| D4 | Add net EV and no-model-rescue | `docs/workflows/strategy-research.md` |
| D5 | Add account EV and holdout boundary | `docs/workflows/portfolio-research.md` |
| D6 | Replace the absolute no-loop rule and add the layer link | `AGENTS.md` |
| D7 | Add the diagnosis and campaign fields | `docs/governance/2026-11-04/research-mandate.md`, `program-charter-template.md` |
| D8 | Add the proposed amplification charter | `docs/governance/2026-12-14/model-amplification.md` |
| D9 | Add EV versus expectancy and the product/agent clarification | `docs/manual/21-metric-dictionary.md`, `docs/manual/07-improvement.md` |
| D10 | Add the architecture index and role expectations | `docs/architecture/README.md`, `docs/roles/2026-10-30/improvement-workflow-roles.md` |
| D11 | Changelog and AI log | `CHANGELOG.md`, `docs/ai-transparency-log/2026-12-14/decision-layers.md` |
| D12 | Governance and docs gate | `qr-governance check --all`, `tools/gate.sh --changed main` |

## 7. Verification

- `qr-governance check --all` for links, doc length, workflow index, record map,
  and generated surfaces.
- `tools/gate.sh --changed main` for the docs/governance change scope.
- `rg` checks for the old absolute rule and for the new bounded-campaign text.
- Manual review of each new link and table.

Limitations: this is a documentation and methodology change. It does not prove
an edge or accept a baseline. The proposed model-amplification charter is not an
approved run.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | D1 | Layer doc exists and is indexed | `test -f docs/architecture/decision-layers.md`; `rg decision-layers docs/architecture/README.md` | present | present; indexed in docs/architecture/README.md | Pending |  |  |  |
| V2 | D1 | Layer, EV, and diagnosis definitions present | `rg -e 'Model information' -e 'Net EV' -e 'Phase 0' docs/architecture/decision-layers.md` | present | present; layer, EV, Phase 0, and does-not-publish sections | Pending |  |  |  |
| V3 | D2 | Phase 0 and autonomous campaign present | `rg -e 'Phase 0' -e 'Autonomous campaign' -e 'human promotes' docs/workflows/improvement-workflow.md` | present | present; Phase 0 and bounded campaign | Pending |  |  |  |
| V4 | D3 | Candidate premises and MTF boundary present | `rg -e 'Amplification candidates' -e 'Multi-timeframe alignment' docs/workflows/model-research.md` | present | present; candidates and MTF boundary | Pending |  |  |  |
| V5 | D4 | Net EV and no-model-rescue present | `rg -e 'Net EV' -e 'does not trigger a model change' docs/workflows/strategy-research.md` | present | present; net EV and no-model-rescue | Pending |  |  |  |
| V6 | D6 | Absolute no-loop rule removed and replaced | `rg -e 'try-until-pass' -e 'No automatic selection loop' AGENTS.md` | absent or replaced | absent; replaced by autonomous campaign | Pending |  |  |  |
| V7 | D7 | Charter fields present | `rg -e 'Diagnosis' -e 'campaign budget' -e 'selection rule' -e 'promotion' docs/governance/2026-11-04/program-charter-template.md` | present | present; diagnosis and campaign fields | Pending |  |  |  |
| V8 | D8 | Proposed charter present and not approved | `head -10 docs/governance/2026-12-14/model-amplification.md` | `Status: Proposed` | Proposed; no run authorized | Pending |  |  |  |
| V9 | D9 | EV versus expectancy present | `rg -e 'Expected value' -e 'expectancy' docs/manual/21-metric-dictionary.md` | present | present; EV and expectancy | Pending |  |  |  |
| V10 | D11 | Changelog and AI log present | file check | present | present | Pending |  |  |  |
| V11 | D12 | Governance check passes | `qr-governance check --all` | `governance check ok` | governance check ok | Pending |  |  |  |
| V12 | D12 | Docs gate passes | `tools/gate.sh --changed main` | pass or documented docs scope | gate passed: docs | Pending |  |  |  |

## 8. Risks and recovery

- The methodology change could be read as permission for post-hoc selection.
  The replacement text keeps the correction, recording, and human promotion
  gates explicit.
- The new architecture document could duplicate `engine-artifacts.md`. It links
  the stage contracts and owns only the cross-layer table and definitions.
- The proposed amplification charter could be mistaken for an approved program.
  It is `Proposed` and names no exact configs until human approval.
- Multi-timeframe alignment could be mistaken for a model output. The document
  classifies it as strategy context unless a new model measurement is approved.
- Recovery is a revert of the documentation commit; no runtime state changes.

## 9. Stop conditions

- The human does not accept the replacement of the absolute no-loop rule.
- A proposed candidate would require a model schema or architecture decision
  outside this documentation change.
- A governance check fails on a current document.
- The docs gate classifies the change as full and the full gate fails.
- The human rejects the proposed amplification charter.
