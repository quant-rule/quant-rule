# End-to-End Verification Record — 2026-12-24

- Date: 2026-12-24 (UTC)
- Status: Recorded (human acceptance pending)
- Workflow: [End-to-End Verification](../../workflows/end-to-end-verification.md)
- Baseline: `5c082a7bb838676515d8593281e435704426d530`
- Audit: [whole-project-audit.md](../../audits/2026-12-24/whole-project-audit.md)
- Plan: [whole-project-audit-2026-12-24.md](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md)
- Operator: OpenCode audit agent (AI-assisted; sequential Release / Operations pass, not independent human acceptance)

## Procedure and observed results

The default single-host stack was built from the baseline in an isolated
Compose project `quantrule-audit-2026-12-24` because the host's existing
default-project Postgres volume had an old password volume state. Commands were
run from the clean main checkout (stack singleton rule) with external PKI under
`/tmp/opencode/pki`; the shell used for verification was built from the audit
worktree at `target/verify-shell/debug/quantrule`.

| Check | Command | Observed |
|---|---|---|
| Compose config | `make compose-check` | `compose config ok` |
| Fresh start | `make up COMPOSE="docker compose -p quantrule-audit-2026-12-24" PKI_DIR=/tmp/opencode/pki` | First attempt failed on the pre-existing default project's password volume (removed from this audit), then an isolated-project attempt failed once on RabbitMQ `.erlang.cookie: eacces`; a container restart followed by a retry printed `QuantRule v2.5.2 ready → http://localhost:8080` |
| Health/readiness | `curl /health`, `curl /ready` | `/health` 200 local liveness; `/ready` 200 healthy with postgres, data, model, evidence, simulation, strategy healthy; 10 long-running containers healthy |
| Progress/version | `curl /version` | product `2.5.2`, API `quantrule.api/v1`, image digest `sha256:0be2f788e4a7d508d830166639258086b93384bf42138318e9e118461e30beb6`, client contract `sha256:46133bd7465f3c1adc278420eb67dac2d5e74a28bc7dcf7df00f2aaf18dc8c41` |
| Audit stack discovery | `tools/verify.sh --expected sha256:b2a814…` (tutorial reference) | **Failed**: observed `sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6`; this confirmed AUD-06 stale tutorial reference |
| v4 parity | `tools/verify.sh --expected sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6` | `verified sha256:91a7…`; 13 canonical artifacts, 3,857,897 bytes per run; both runs matched |
| v5 parity | `tools/verify.sh --config config/examples/verify-v5/run.json --replica config/examples/verify-v5-replica/run.json --data config/examples/verify-v5/candles.csv --expected sha256:adfe547a4ae418c640cf20821c4b3afb784f868ee8ed6f60a6be45e2dbc643a1` | `verified sha256:adfe547a…`; 13 canonical artifacts, 3,538,189 bytes per run; both runs matched |
| Manual shell flow | `quantrule profile create "Verification" --id verification`, `profile use verification`, `dataset upload`, `dataset list`, `inspect candles`, `inspect timeframes`, `config show`, `run submit`, `run status`, `run fetch`, `verify` | Dataset `sha256:83640c89…` created with 1,440 candles; 5 timeframes complete; configs `cfg_f627b6cc1726`/`cfg_b4c7f0321269` valid; run `sha256:8ce93c05…` succeeded with 4 stages done, 29 artifacts fetched and hashes matched, recorded digest `sha256:91a7…` |
| Queue isolation | `COMPOSE_PROJECT_NAME=quantrule-audit-2026-12-24 … tools/check_queue_isolation.sh` | Passed: generation 2, one run and one stage consumer on separate channels, quorum queues/notification/DLQ verified, 2 publisher channels confirm |
| Health outage probe | Stop `data` container, read `/health`, `/ready`, `quantrule health`, restore | `/health` remained 200 healthy (only postgres listed); `/ready` 503 down naming data/model/evidence/strategy; shell health printed healthy; confirmed AUD-05 |
| Full gate | `CARGO_BUILD_JOBS=2 ./tools/gate.sh` in audit worktree | `gate passed: full`; 5,061 Rust tests passed, 63 ignored, 0 failed; `qr-governance check --all` → `governance check ok`; rustdoc clean; Svelte check 0 errors/0 warnings; 369 Bun tests passed; Vite build succeeded |
| Compose/queue checks | `make compose-check`; `tools/check_queue_isolation.sh` | `compose config ok`; queue isolation passed (above) |

## Verification record fields

| Field | Value |
|---|---|
| UTC date | 2026-12-24 |
| Image digest | `sha256:0be2f788e4a7d508d830166639258086b93384bf42138318e9e118461e30beb6` |
| Data version (v4 and v5 fixture) | `sha256:83640c89e8098bafb4ce2b291bf4b06edb6149aed3ef585376869ad4e3846e8a` |
| v4 config ids / hashes | `cfg_f627b6cc1726` / `sha256:f627b6cc17264c021cd7134947c4b7dd734ea1dd82aefafa32bc260cd69ecb0f`; `cfg_b4c7f0321269` / `sha256:b4c7f0321269443ddfd8a13e7b2f46dc4a1e61b4e828625571d6de65a60004fa` |
| v4 run ids | `sha256:8ce93c05b510f55683f951dc93a7e499ecbfe9ebfc6a7f094153d19c1fe34a33`; `sha256:f4cba8528cea1d2a491f7933a3516123449ae437878199700e0da43d14160f64` |
| v4 canonical digest | `sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6` |
| v4 artifacts | 13 canonical artifacts, 3,857,897 bytes per run |
| v5 config ids / hashes | `cfg_75d02da24790` / `sha256:75d02da24790d86c5986cab2e56cdee9a4555275a9dc48523cbd30b5a41ec750`; `cfg_df9ccc75ff6d` / `sha256:df9ccc75ff6d1e58517be4a43c32ea26e93089c3db8d017c3c8b3eae5d6f726c` |
| v5 run ids | `sha256:6f80f4c944b38ecc43edb60ab3b3e93b802698614a91041a6340f6b65f76b9cc`; `sha256:bfbe4080f12d0de0a50310c3e45dd9b6f56318f71bbf90f8096f3766619ff386` |
| v5 canonical digest | `sha256:adfe547a4ae418c640cf20821c4b3afb784f868ee8ed6f60a6be45e2dbc643a1` |
| v5 artifacts | 13 canonical artifacts, 3,538,189 bytes per run |
| Observed product | 2.5.2 |
| Composed tier | Not run in this pass (queue isolation and v4/v5 parity were run separately); `tools/test_tiers.sh composed` remains pending for release |
| Accounts browser E2E | Not run in this pass; accounts smoke/e2e remains pending for release |

## Assessment and limitations

- Reproducibility verdict: **green against the current full-run reference**
  (`docs/workflows/full-run.md:141-142`) for v4 and v5: two equivalent
  submissions per version produced byte-identical canonical artifacts and the
  recorded full-run digests. The tutorial's recorded expected digest/size
  (`b2a814…`) is stale and fails; this is AUD-2026-12-24-06, not a
  nondeterminism in the runs (both v4 runs equaled each other and both v5 runs
  equaled each other).
- Deployment cleanliness: green after the environment exceptions above; the
  isolated project reached health and printed the URL. The host's pre-existing
  default-project volume and the one-time RabbitMQ cookie startup failure are
  recorded environment observations; volumes are left in place for human
  inspection (`make down` stops containers, keeps volumes; `make reset` is
  destructive and was not run).
- Health finding limitation: `/ready` returned all six dependencies healthy in
  the normal case, but the clients call `/health`; stopping data confirmed the
  client health/readiness mismatch (AUD-2026-12-24-05).
- No model hypothesis, baseline, or qualification claim is made by this record;
  it is operational verification only.
- Human acceptance of the deployment and of the updated full-run/tutorial
  reference remains required.
