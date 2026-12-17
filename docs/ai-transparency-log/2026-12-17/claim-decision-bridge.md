# AI Transparency Log — Claim Decision Bridge

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `claim-decision-bridge`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/claim-decision-bridge.md`
- Branch: `feat/claim-decision-bridge`

## Intent and boundary

Add the deterministic CLI bridge from governance evidence/validator/human decisions to the append-only claim history consumed by strategy compilation. No claim was accepted, no baseline changed, no confirmation data was read, and no production service was modified.

## Implemented

- Added `qr-governance improvement claim-decision` with explicit event, date, actor, status, grade, note, evidence/validator reference, registry path, and `--write` inputs.
- It preserves the immutable definition/hash, appends the next sequence event, validates the whole registry with `ClaimRegistry::parse`, and rejects invalid transitions before writing.
- Added positive acceptance and negative acceptance tests and documented the bridge in the claim contract and improvement tooling README.

## Verification

Observed 2026-12-17: `cargo test -q -p quantrule-governance --lib claim_decision` (2 passed), `cargo run -q -p quantrule-governance -- check --all` (`governance check ok`). `tools/gate.sh` passed full.
