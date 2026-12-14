# Decision Layers and Autonomous Campaign — AI Transparency Log

- Date: 2026-12-14 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/execution-plans/2026-12-14/decision-layers.md`
- Claim type: Behaviour Claim

## Intent and boundary

The human approved a documentation and methodology change: make the five-layer
output boundary, the model-information versus strategy-EV definition, the Phase 0
diagnosis, and the autonomous campaign explicit, and replace the absolute
"no automatic selection loop, no try-until-pass" rule with a bounded campaign.

The change is documentation and governance only. It does not alter model,
strategy, execution, portfolio, or analytics behavior, and it does not approve a
model, strategy, or portfolio baseline. The proposed model-amplification charter
is `Proposed`; it authorizes no run and names no exact configs until the human
approves them.

## Verification and evidence

- `qr-governance check --all`: `governance check ok`.
- `tools/gate.sh --changed main`: `gate passed: docs`.
- The old absolute rule is checked with `rg` in `AGENTS.md`; the replacement
  text is checked in `AGENTS.md`, the Improvement Workflow, and the Research
  Mandate.
- The new architecture, workflow, governance, and manual links are reviewed by
  the documentation checker; implementation evidence is the gate result.
- No runtime, composed, multi-host, or HA test is applicable to a
  documentation-only change.

## Learning

- An autonomous loop is compatible with evidence integrity only if selection and
  promotion are separate. The agent may rank exploratory cells; it may not
  promote to validation or accept a baseline.
- The product command path and the agent operator path are different. The
  product still has no automatic submit/compare/accept loop; the operator agent
  may drive an approved campaign outside the product.
- Multi-timeframe alignment is not a model output. The model is per-timeframe;
  treating alignment as a model event would require an architecture decision and
  a Model Change.
- The candidate charter is intentionally `Proposed`. Listing candidate families
  is not the same as approving exact cells and configs.
