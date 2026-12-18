# AI Transparency Log — Dependency-Graph Cache Fingerprint

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `dependency-cache-fingerprint`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/dependency-cache-fingerprint.md`
- Branch: `feat/dependency-cache-fingerprint`

## Intent and boundary

Make model artifact cache identity dependency-graph-selective without changing model readings, indicator formulas, event thresholds, claims, baselines, or production artifacts. No data/confirmation partition access or migration was performed.

## Implemented

- Generated per-model dependency fingerprints from active registry indicator/event definitions in `quantrule-model/build.rs`.
- Added `dependency_fingerprint` to `ComputationIdentity`, manifest hash, identity hash, and selective `artifact_cache_key`; provenance retains the global registry version.
- Model-service bundle prefix now uses the per-model dependency token for domain configurations while legacy configs keep the registry version token.
- Added selectivity tests and updated contract documentation/changelog.

## Verification

Observed 2026-12-17: cache tests passed (6), model-service tests passed (39). `cargo test -q -p quantrule-app artifact::model_bundle` and `tools/gate.sh` passed full.
