# Data Authority and Cache Freshness

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`data-plane.md`](data-plane.md), [`control-plane.md`](control-plane.md), [`security.md`](security.md)
- Claim type: Behaviour Claim

## 1. Source of truth

| Record | Authority | Copies / read models | Rule when copies disagree |
|---|---|---|---|
| Candle bytes and `data_version` | `data` service catalog + content-addressed object store | browser/CLI listing, cached ladder | Re-read catalog/object bytes; digest wins |
| Config/pack/signal definitions | `data`/strategy metadata + content bytes | client view, run provenance references | Content hash wins; never trust a browser copy |
| Run record, stage status, provenance | `evidence` service `runs`/`stage` tables | gateway/list views, Operations screen, client caches | Run record is authority; refresh on reconnect |
| Canonical digest | `evidence` service over verified artifact hashes | bundle/report display | Evidence re-verifies manifest; a displayed digest is a copy |
| Profile/user ownership | `gateway` accounts/profile database | browser session/UI state | Gateway ownership check wins |
| Simulation windows/marks | `simulation` service database | chart UI client state | Server record wins; UI reloads on scope change |
| Operational metrics/logs | runtime observability | Prometheus/log store | Operational metadata, never evidence or signal input |

## 2. Cache and freshness contract

- A cache is an optional read model; the authority remains the source table or
  content-addressed object. On miss or uncertainty, read the authority.
- Cache entries carry a scope (user/profile) and a version/key derived from the
  source identity; a stale copy must never be served after a mutation or
  profile switch.
- Invalidation happens after the authoritative write commits; if invalidation
  fails, treat the cache as disabled until it is safely rebuilt.
- TTL alone is not correctness for data with explicit mutations; use explicit
  invalidation or version comparison where available.
- Browser/shell/list views never create a second truth; they present server
  state and show stale/loading/error states rather than inventing values.

## 3. Timeout, retry and partial results

- A timeout is unknown, not a zero/empty result; retry only idempotent reads
  or documented idempotency keys, and show pending/unknown status.
- Accepted is not completed: a `202` submission shows queued/running until the
  evidence record reaches a terminal state.
- A partial read or absent artifact is labelled unavailable with a reason;
  never fabricate an empty/missing dataset or artifact.
- The authority map answers Q2 (which system decides truth) and Q3 (what makes
  retry safe) of the architecture review checklist; changes to a boundary must
  update this table and its tests.

## 4. Authority-to-test evidence

| Rule | Test / checker |
|---|---|
| Ladder cache manifest/content hash and corrupt cache recompute | `crates/quantrule-data-service/tests/ladder.rs` |
| Dataset erase removes ladder cache; recreated/shared cache preserved | `data-service/tests/history.rs::erase_removes_the_derived_ladder_cache`, `retention_objects.rs` |
| Browser run report cache hit/miss/stale/reset | `apps/web/src/lib/runsPanel.test.ts` |
| Promoted model artifact bytes and canonical digest match full run | `backtest-service/tests/worker/promotion.rs` |
| Canonical digest order/shard invariance | `evidence-service/tests/performance_model.rs::canonical_digest_is_order_and_shard_invariant` |
| Run record authority and manifest re-verification | `RunManifest::from_bytes` digest tests; evidence run tests; backup/restore drill |
