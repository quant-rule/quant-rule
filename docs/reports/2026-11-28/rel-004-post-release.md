# REL-004 — Post-Release Verification and Rollback

- Date: 2026-11-28 (UTC)
- Status: **Pass** for the Compose stack; the v3 rolling gate remains accepted risk.
- Work item: [#1222](https://github.com/quant-rule/quant-rule/issues/1222)
  (`REM-REL-004`, V-REL-04)
- Plan: [`rem-000-v1.6.1-remediation.md`](../../execution-plans/2026-11-26/rem-000-v1.6.1-remediation.md)
- Claim type: Behaviour Claim evidence record; no model, strategy, or edge claim.
- Boundary: source tag `v1.6.1`; local Compose image; no v3 rolling update, no
  `Real HA`, no GitHub release, no image push or signature.

## 1. Scope

Verify the tagged v1.6.1 candidate through the gateway, roll the Compose stack
back to v1.6.0, upgrade it to v1.6.1 again, and run the composed tier for the v4
and v5 canonical digests.

## 2. Evidence

| Stage | `/version` | Image digest | v4 canonical digest |
|---|---|---|---|
| Before rollback | `1.6.1` | `sha256:d14ba602…` | `sha256:a0372f02…` |
| Rollback | `1.6.0` | `sha256:b76b2ec7…` | `sha256:a0372f02…` |
| Upgrade back | `1.6.1` | `sha256:d14ba602…` | `sha256:a0372f02…` |
| Composed tier | `1.6.1` | `sha256:d14ba602…` | v4 `a0372f02…`; v5 `761396c6…` |

The image digests are the local Docker image IDs, not registry digests. The v4
digest is identical at every stage; the composed v5 digest is the recorded
`761396c6…` from REL-001.

## 3. Rollback drill

```text
QR_IMAGE=quantrule-server:v1.6.0 \
QR_IMAGE_DIGEST=sha256:b76b2ec7dc3f4dbc860a461399162d821772bc2b584ff0dc49d7278152f11423 \
  docker compose --env-file secrets/compose.env up -d --no-build --wait
curl /api/v1/version          # 1.6.0, b76b2ec7…
tools/verify.sh --expected sha256:a0372f02…   # pass

QR_IMAGE=quantrule-server:v1.6.1 \
QR_IMAGE_DIGEST=sha256:d14ba602e2da157c42d5780e8e908ef70bbd76ca1fa9823531a21c4c92cf4728 \
  docker compose --env-file secrets/compose.env up -d --no-build --wait
curl /api/v1/version          # 1.6.1, d14ba602…
tools/verify.sh --expected sha256:a0372f02…   # pass
```

The stack ended on v1.6.1 with one model and one backtest worker.

## 4. Composed tier

`tools/test_tiers.sh composed` → gateway healthy, product 1.6.1, queue isolation
verified, v4 parity `a0372f02…`, v5 parity `761396c6…`, 13 artifacts each.

## 5. Boundary

- The Compose image swap and rollback are `Measured`; the v3 Swarm rolling
  update, active-run continuity, no-partial-publish check, and
  `tools/swarm.sh rollback` remain `AR-V3-ROLLING-UPDATE` accepted risk.
- The release tag is source-only; the image is local and unsigned, and no GitHub
  release was created.
- `Real HA` and the second-machine client remain accepted risks.
- The local evidence is at `/home/zantgo/rel-004-evidence/` and is not committed.

## 6. Verdict

**Pass for the Compose release path.** The tagged candidate serves the same v4
and v5 digests, the v1.6.0 rollback and v1.6.1 re-upgrade keep the contract, and
the composed tier passes. V-REL-04 is `Pass` within the boundary above; the v3
rolling gate is not claimed.
