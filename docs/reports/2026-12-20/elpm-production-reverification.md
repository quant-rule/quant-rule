# ELPM Production Integration — Re-verification Record

- Date: 2026-12-20 (UTC)
- Status: Verification record; sequential same-agent pass (not independent review)
- Plan: [`elpm-production-integration.md`](../../execution-plans/2026-12-20/elpm-production-integration.md), [`elpm-verification-and-ten-premises.md`](../../execution-plans/2026-12-20/elpm-verification-and-ten-premises.md)
- Prior validation: [`elpm-production-validation.md`](elpm-production-validation.md)
- Claim type: Behaviour Claim; verification only, no claim or baseline acceptance

## 1. Boundary

Re-verify the approved ELPM production integration from the merged `main`
commit `90084c93`: registry and typed sparse output, v5 model configuration,
scoped computation, fixed 80-field readings and separate `distribution.ndjson`,
provenance/cache/canonical digest, model-service bundle and flat report, shared
`/model/elpm/report` route, shell/browser parity, and strategy exclusion. This
record does not accept `CLM-0448`, accept a baseline, open `ELPM-CPR-001`
Record B, access validation/confirmation data, or modify approved ELPM
mathematics. The review is a sequential same-agent pass, not independent
review.

## 2. Commands and observed results

| Check | Command | Observed |
|---|---|---|
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Focused registry tests | `cargo test -q -p quantrule-governance registry` | passed (0 failed) |
| Focused model/app/service/gateway/shell tests | `cargo test -q -p quantrule-model -p quantrule-app -p quantrule-model-service -p quantrule-gateway -p quantrule-shell` | passed; 0 failed (database/benchmark tests ignored by design) |
| Web checks | `cd apps/web && bun run check && bun test && bun run build` | `svelte-check` 0 errors/0 warnings; 336 tests passed across 54 files; build succeeded |
| Browser E2E | `cd apps/web && bunx playwright test --project=chromium e2e/programme.e2e.ts` | 4 passed, including rendered ELPM report/unavailable bars |
| Full gate | `tools/gate.sh` | `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--elpm-production-verification/target/gate`; fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance, bun check/test/build passed |

## 3. Source review

- `docs/registry/indicators.json`: version `2026-12-20.1`; 87 indicators and 178
  event definitions; `anchored_price_activity` is active diagnostic code 87
  with typed sparse output contract, and `CLM-0448` is registered
  `not_accepted` with `not_applicable` predictive status.
- `quantrule.model/v5` parses optional `elpm` and leaves v4 readable with ELPM
  disabled; selecting `liquidation-pressure` without an ELPM block is an
  explicit configuration error; `selection.rs`/strategy v12 reject
  `liquidation-pressure` while `has_eligible_claim_for_model` is false.
- Scoped computation checks `ComputeScope::needs_elpm`; the ELPM artifact
  publication remains atomic through `distribution.ndjson`; bundle provenance
  records grid hash/scales/lookback/config/computation identity; canonical
  digest and cache sensitivity are covered by the existing regression tests.
- No new defect requiring a code change was found in this pass.

## 4. Real-data ELPM artifact verification

To exercise the production path on actual `model_dev` data, five v5 model
reports were generated locally for `model:liquidation-pressure@2026-12-20`
with grid `k_min=-100`, `k_max=4400`, anchor `1.0`, multiplier `1.0025`,
price scale `10000`, mass scale `100`, and 60-bar lookbacks. Grid hash:
`sha256:454e055ddc0b22ac3099bb8755cd0ce46f9c5625054465b7eac81e18529bdf62`
(4,501 boundaries / 4,500 bins).

| Instrument-year | Rows | Available | Unavailable | Complete / partial | Readings SHA-256 |
|---|---:|---:|---:|---|---|
| BTCUSDT-2018 | 8,690 | 8,631 | 59 | 8,631 / 0 | `1c8b37638dfbd070cb2911a9999b268baad0e193f8806399584ce1bf4c9c6f87` |
| BTCUSDT-2019 | 8,728 | 8,669 | 59 | 8,669 / 0 | `e78fe18e2616429d8053301dbf6daf060c7418f6b10f9fc725f1e7a5d489e23d` |
| BTCUSDT-2020 | 8,760 | 8,701 | 59 | 8,701 / 0 | `8d56b37894c438e917e733bd5be07b85223287e8e13403f8e307a6b877952245` |
| EURUSD-2018 | 6,142 | 6,083 | 59 | 6,083 / 0 | `2589420b9c7eea419a826315a23e3392e536e07932e527ffc143475576733bd2` |
| EURUSD-2019 | 6,074 | 6,015 | 59 | 6,015 / 0 | `bcaf7e3420ee0ac9744e97c62b9c9e6697100f78e8eb8c0af4e2ca7cd07f0dbe` |

- Readings header has 95 columns: 8 base identity + 6 availability/coverage/
  reference/window metadata + 70 pressure band fields + 10 out-of-range fields
  + `available_at`; `distribution.ndjson` is a separate canonical stream.
- A second BTCUSDT-2018 run over the same configuration produced byte-identical
  `readings.csv`, `events.csv`, `provenance.json`, and `distribution.ndjson`
  (all four SHA-256 matched).
- Source CSV SHA-256: BTCUSDT
  `46af1a54a82a809cc4eb8e14ddda9dfbe04c0670ad143faaaad1c2bf7fb7c1b1`;
  EURUSD-2018 `675ae5723d9fc9dca979117edaeaf293c6eaf322aaae8afa47ff42cc42cc35d8`;
  EURUSD-2019 `deddd34016f37f92ae52b2dad1721b811bb21023cb1ed8188c7d7629f5590525`.
- Raw artifacts remain local under
  `/home/zantgo/quant-rule-data/tmp/elpm-premise-2026-12-20/` and are not
  committed evidence.

## 5. Final gate and residual limitations

- `cd apps/web && bun run check && bun test && bun run build`: `svelte-check`
  0 errors and 0 warnings; 336 tests passed across 54 files; Vite production
  build succeeded.
- `cd apps/web && bunx playwright test --project=chromium e2e/programme.e2e.ts`:
  4 passed, including rendered shared ELPM report/unavailable bars.
- `tools/gate.sh`: `gate passed: full` with local worktree
  `target/gate`; `cargo fmt`, `cargo clippy --workspace --all-targets -- -D
  warnings`, workspace tests, rustdoc `-D warnings`, governance checkers, and
  browser checks/tests/build all passed.
- PR `#1758` CI `web-e2e` exposed stale Playwright visual baselines from the
  prior merged ELPM integration: Programme and Help pages had grown by the ELPM
  report panel and command entry, failing `visual.e2e.ts` wide screenshots.
  The four affected snapshots (`programme-wide`, `programme-narrow`,
  `help-wide`, `help-narrow`) were regenerated; `bunx playwright test
  --project=chromium e2e/visual.e2e.ts` then passed 18 tests, and the full gate
  was rerun.
- ELPM production code, model outputs, and accepted baseline remain unchanged;
  the worktree also carries the four visual snapshot updates and research
  evidence/charter/plan/AI log/programme-index/changelog documentation changes.

Residual limitations are unchanged from the prior record: no independent
review was available; Record B remains incomplete; and no live stack/network run
was performed. Existing model outputs and accepted baseline were not changed.
