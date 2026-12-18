# AI Transparency Log — Frozen Probe Evaluation Route

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `probe-evaluation-route`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/probe-evaluation-route.md`
- Branch: `feat/probe-evaluation-route`

## Intent and boundary

Expose an executable HTTP route for a frozen research probe's fixture evaluation, preserving the production boundary: no claim acceptance and no production strategy selectability. No claim/baseline was changed and no confirmation data was accessed.

## Implemented

- Added `POST /research/governance/probes/{probe_id}/evaluate` on the evidence service governance router.
- Loads the stored frozen manifest for the requested profile, decodes it as `ResearchProbe`, evaluates the synthetic fixture, and returns `ProbeResult`.
- Added Serialize/Deserialize to `ProbeResult`; route tests cover valid fixture, empty fixture, unknown probe, and no-acceptance flags.

## Verification

Observed 2026-12-17: `cargo test -q -p quantrule-evidence-service --test governance` (4 passed). `cargo test -q -p quantrule-research -p quantrule-api` (214 passed) and `tools/gate.sh` passed full.
