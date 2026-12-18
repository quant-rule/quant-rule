# AI Transparency Log — Model-Service Scoped Computation

- Date: 2026-12-18 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `model-service-scoped-compute`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-18/model-service-scoped-compute.md`
- Branch: `feat/wp2-model-service-scope`

## Intent and boundary

Ensure the model service's production computation paths use the WP2 bound computation closure. No formula, claim, baseline, or legacy behavior changed.

## Implemented

- Added scoped cancellation APIs in `quantrule-model` and `quantrule-app::pipeline`, plus model-id scope lookup.
- Routed model-service bundle and flat-report computation through the scope when the config names a domain model line.
- Added a domain-line compute test and updated the changelog.

## Verification

Observed 2026-12-18: model-service lib/integration tests passed including domain-line compute; `tools/gate.sh` passed full.
