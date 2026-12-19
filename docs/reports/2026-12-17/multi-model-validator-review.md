# Multi-Model Phase 0/1 Procedure Review (Sequential Same-Agent Record)

- Date: 2026-12-17 (UTC)
- Program: `PROGRAM-2026-12-17-01`
- Roles reviewed: Quant Validator procedure review for D1, D2, D5, D6, D7, D8
- Status: Recorded; sequential same-agent pass; not independent external review
- Claim type: ADR (Architecture Decision) / research validation record
- Related: [`model-research-governance.md`](../../governance/2026-12-17/model-research-governance.md), [`claim-contract.md`](../../model/2026-12-17/claim-contract.md), [`partition-allocation.md`](../../config/2026-12-17/partition-allocation.md)

## Decision reviewed

- D1: hierarchical family-wise error control (two-level equal Bonferroni) over
  the 15 ten-cell model families, 150 primary cells, alpha `0.05` programme
  budget, per-model `0.05/15`, per-premise `0.05/150`; immutable programme
  versions and append-only experiment ledger.
- D2: common grading rubric with metric- and construct-specific frozen
  thresholds; grade A/B eligibility gated by accepted status and passing
  predictive status; no claim acceptance by evaluator or by model identity.
- D5: canonical OHLCV input contract; explicit `bar_start`, `bar_end`,
  `available_at`, timestamp convention, denominations, adjustment policy,
  session calendar, source/version identity, and no-forward-fill panel policy.
- D6: two-level confirmation allocation, common chronological panel boundaries,
  purge/embargo rule, no confirmation access without human allocation approval.
- D7/D8: Model Portfolio Contract; distinct indicator/event/claim/evidence
  contracts; runtime artifacts carry no evidence or acceptance state.

## Verdict and limitations

The procedure is pre-registered before any confirmatory result access and is
eligible to govern future development-only work. No confirmation or validation
data has been opened, no claim has been accepted, and no baseline has changed.
This review is a sequential same-agent pass by the implementing agent; it is
not an independent Quant Validator or external review. The human remains the
approval authority for any wave protocol and for confirmation access.

## Evidence

- `docs/governance/2026-12-17/model-research-governance.md`
- `docs/model/2026-12-17/claim-contract.md`
- `docs/config/2026-12-17/canonical-ohlcv.md`
- `docs/config/2026-12-17/partition-allocation.md`
- `docs/architecture/model-portfolio.md`

## Addendum — 2026-12-19 full-search correction reconciliation

The reviewed D1 procedure recorded the original 150-cell two-level Bonferroni
alpha (`0.05/150`). Programme version 3 (migration
`0041_programme_search_space_v3`) recorded the 884-opportunity envelope at
`0.05/884 = 0.00005656108597285068`; programme version 4 (migration
`0042_programme_search_space_v4`) reconciles the complete recorded search
ledger to 887 opportunities and alpha `0.05/887 = 0.000056369785794813985`,
including all three prior `PROGRAM-2026-12-14-01` cells. All recorded
development outcomes remain fail/insufficient/stop, so the stricter correction
cannot create a pass. This review remains a sequential same-agent record, not
an independent Quant Validator review; no confirmation partition was accessed.
