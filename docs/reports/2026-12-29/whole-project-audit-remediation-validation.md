# Whole-Project Audit Remediation — Quant Validator Record

- Date: 2026-12-29 (UTC)
- Model: `model:price-core@2027-01-02` (current tree; see AUD-2026-12-29-03 residual date/identity decision)
- Registry: `2027-01-01.1`
- Audit: [`whole-project-audit.md`](../../audits/2026-12-29/whole-project-audit.md)
- Plan: [`whole-project-audit-remediation.md`](../../execution-plans/2026-12-29/whole-project-audit-remediation.md)
- Claim type: Behaviour Claim; audit remediation and deterministic contract corrections
- Verdict: Pass for the reproduced scope with declared limitations
- Disclosure: This was a sequential same-agent Quant Validator pass; no separate independent agent, model judgment, or human review was available. It is not an independent review.

## 1. Boundary and non-claims

The remediation corrects audited contract and implementation defects (published-POC
`balance_price_poc_relation`, scoped `level.wick_test` dependency closure, typed
reading projection, profile-event performance, signal-artifact limit
serialization, simulation exit/bundle validation, and backtest excursion
availability). It introduces no new strategy hypothesis, claim acceptance,
baseline acceptance, profitability claim, validation partition, or live-trading
claim. The future-dated edition/registry chronology remains open as
AUD-2026-12-29-03 and requires a human identity decision before release.

## 2. Reproduction and evidence

| Check | Command | Observed result |
|---|---|---|
| Golden fixture | `cargo test -p quantrule-model --test extended_readings_golden regenerate_extended_readings_fixture -- --ignored` | Passed; diff exactly 39 changed rows for `balance_price_poc_relation`; no unrelated column changes |
| Model tests | `cargo test -p quantrule-model --lib` and listed integration suites | 723 lib tests passed; event_validation 9, extended_readings_golden 5, per_row_extended_indicators 70, profile_fibonacci_extended 4, profile_session_golden 1, scoped_domain_artifacts 7, session_scope_events 2, volume_profile_fibonacci_contract 9, volume_profile_fibonacci_remediation 10 passed (deliberate ignored regenerators remain ignored) |
| Backtest tests | `cargo test -p quantrule-backtest --lib` | 266 passed; new no-ATR excursion and intent coverage passed |
| Simulation tests | `cargo test -p quantrule-simulation` and simulation-service bundle/check tests | 106 unit + 6 port-parity passed; bundle tests 7 passed; check-after-decision memory test and route test passed; Postgres-only tests remain ignored |
| App/evidence tests | `cargo test -p quantrule-app --lib` targeted + `cargo test -p quantrule-evidence-service --lib artifact_read` | Signal tests 26, provenance tests 6, panel provenance and cache tests passed; artifact_read 2 and close/open convention test passed |
| Governance/security targeted | `qr-governance check --all`, port-parity tests, deploy v2 tests, gateway account/auth/report tests, evidence outbox/baseline/programme/research tests, shell tests | All executed targeted suites passed; `cargo clippy -D warnings` clean for changed crates; Postgres-only tests ignored without a disposable database |
| Client checks | `bun test`, `bun run check`, `bun run build`, targeted Playwright suites | 387 Bun tests passed; svelte-check 0 errors/0 warnings; build passed; targeted Chromium suites 8 + 47 + 44 passed |
| Golden fixture lock | `qr-governance check --all` after updating `docs/registry/model-golden-lock.json` | `governance check ok`; lock digest matches current fixtures and model identity |
| v5 golden digest | `cargo test -p quantrule-app --test run_v5_e2e` | 3 passed with deliberately updated golden digest `sha256:727b0f31d2659307a8c4d89d847543c26c1459178de516ca46240391af565864` |
| Coupled baseline digest | `cargo test -p quantrule-backtest-service --test worker path::a_queued_run_matches_the_coupled_baseline` | Passed with deliberately updated digest `sha256:abafffa7bdee9cbc58ec5928d30e9cb7a0b8f7afc0d22a868531fddde892430f` |
| Tooling checks | `bash tools/tooling-checks.sh`, `bash tools/test_verify.sh`, `bash tools/test_secrets.sh`, `bash tools/test_release_contract.sh` | Project-sync, verify, secrets, release-contract, and Compose checks passed |
| Full gate | `tools/gate.sh` with worktree-local target directory | `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--audit-whole-project-2026-12-29/target/gate`; exit 0. The first run exposed only the two golden-digest expectations, which were updated deliberately before the final run. Includes fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance, svelte-check 0/0, Bun 387 pass/0 fail, Vite build, and tooling checks |

## 3. Review notes and limitations

- The two digest changes follow directly from AUD-2026-12-29-04 (published-POC
  relation) and AUD-2026-12-29-05 (scoped event 81 dependency closure); the
  model golden lock records the updated fixture bytes. They are intentional
  contract corrections, not retuning.
- The ignored 520k-bar `extended_bench` release benchmark was not run; output
  parity is covered by unchanged event/profile fixtures and profile tests.
- No Docker/Compose/Postgres/RabbitMQ/MinIO/Swarm/HA/live-account runtime tier
  was executed; Postgres-only concurrency/outbox/retention tests remain
  opt-in. No full-run regeneration was possible without a live stack, so
  current-edition full-run digests remain marked pending in the docs.
- AUD-2026-12-29-03 remains open: the edition/registry future-date decision and
  any re-freeze are human-owned.
