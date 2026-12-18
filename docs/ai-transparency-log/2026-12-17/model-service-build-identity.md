# AI Transparency Log — Model-Service Catalog and Build Identity

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `model-service-build-identity`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/model-service-build-identity.md`
- Branch: `feat/model-service-build-identity`

## Intent and boundary

Propagate the exact catalog data digest and execution image identity from the model service into model artifact computation provenance. No model readings, formulas, events, claims, baselines, or strategy behavior changed; no confirmation data accessed.

## Implemented

- Added `model_bundle_from_with_identity` and used explicit identity in domain/cross-asset computation identity and canonical input provenance.
- Model-service bundle build now supplies catalog digest, model-service/image code identity, and runtime/image identity.
- Added a provenance regression test and updated contract documentation/changelog.

## Verification

Observed 2026-12-17: app domain bundle tests passed (8) and model-service tests passed (39). `cargo test -q -p quantrule-app artifact::model_bundle::domain_tests` (8 passed), `cargo test -q -p quantrule-model-service` (39 passed), and `tools/gate.sh` passed full.
