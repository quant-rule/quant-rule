# AI Transparency — Post-Release Verification and Rollback

- Date: 2026-11-28 (UTC)
- Work item: `REM-REL-004` ([#1222](https://github.com/quant-rule/quant-rule/issues/1222))
- Tool: OpenCode coding agent; model identifier reported by the harness is
  `DeepSeek V4.1 Flash 1017`.
- Claim type: Behaviour Claim evidence record; no model, strategy, or edge claim.

## 1. Intent and boundary

Verify the tagged v1.6.1 candidate on the local Compose stack after the tag,
perform a rollback to v1.6.0 and a re-upgrade, and run the composed tier. The v3
Swarm rolling update, `Real HA`, and the second-machine client are not run.

## 2. Performed

- Recorded `/version` and the v4 digest on v1.6.1.
- Rolled the Compose stack back to v1.6.0, verified `/version` and the v4 digest,
  then upgraded to v1.6.1 and verified again.
- Ran `tools/test_tiers.sh composed`: v4 `a0372f02…`, v5 `761396c6…`.
- Added `docs/reports/2026-11-28/rel-004-post-release.md` and marked V-REL-04
  `Pass`.

## 3. Verification

- `/version` before: 1.6.1, `sha256:d14ba602…`; v4 `a0372f02…`.
- `/version` rollback: 1.6.0, `sha256:b76b2ec7…`; v4 `a0372f02…`.
- `/version` after: 1.6.1, `sha256:d14ba602…`; v4 `a0372f02…`.
- `tools/test_tiers.sh composed` → gateway healthy, queue isolation verified,
  v4 and v5 parity verified.
- `qr-governance check --all` and `tools/gate.sh --changed main` → recorded in
  the pull request.
- The stack ended on v1.6.1 with one model and one backtest worker.

## 4. Learning

- The Compose rollback is a measured image swap; it does not verify the v3
  Swarm rolling update, active-run continuity, or `tools/swarm.sh rollback`.
- The canonical digest is the release invariant: the version and image digest
  changed across the rollback, while the v4 digest did not.
- The local evidence is operator-host data, not a committed artifact; the report
  carries the observed values.
