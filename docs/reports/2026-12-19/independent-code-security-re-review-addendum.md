# Independent Code and Security Re-Review — Addendum

- Date: 2026-12-19 (UTC)
- Role: Fresh-context independent code/security review subagent addendum (not an external human security auditor)
- Worktree: `/home/zantgo/Proyectos/quant-rule--wp6-verification`
- Branch: `feat/wp6-verification`, uncommitted changes on top of `3b32595a`
- Scope: the three additional post-re-review fixes (`Dockerfile`, `crates/quantrule-evidence-service/src/research/ledger/postgres.rs`, `deploy/multi-host/test.sh`) and any other `git status` changes since `docs/reports/2026-12-19/independent-code-security-re-review.md`.
- Only file written: `docs/reports/2026-12-19/independent-code-security-re-review-addendum.md` (this report).

## 1. Independence and limitations

- This is a fresh-context subagent addendum, not an external human audit or independent external validation. No code, registry, protocol, existing documentation, or external service was modified by me.
- I did not rerun the composed or multi-host tiers, Docker builds, PostgreSQL conformance tests, or the authoring session's previous-image startup check; the authoring session is recording those execution logs. I inspected the exact diffs and supporting code paths, and ran only light syntax/whitespace checks.

## 2. Commands and evidence

| Check | Command / method | Observed result |
|---|---|---|
| Status and diff scope | `git status --short`, `git diff --stat`, `git diff -- Dockerfile crates/quantrule-evidence-service/src/research/ledger/postgres.rs deploy/multi-host/test.sh` | Only the three reported files changed since the re-review diff; no other source/config changes appeared. |
| Whitespace / shell syntax | `git diff --check`; `bash -n deploy/multi-host/test.sh` | No diff errors; shell syntax OK. |
| Docker build context | Inspect `Dockerfile:27-36`, `.dockerignore`, `crates/quantrule-backtest/build.rs:75-90`, `crates/quantrule-model/build.rs:41`, `crates/quantrule-evidence-service/src/model_catalog.rs:15-16`, `routes/programme.rs:17` | `Dockerfile` now copies `docs/registry/claim-relationships.json` alongside `indicators.json` and `validation.json`; `.dockerignore` allows `docs/registry`; these are the only registry files read by service build scripts/included sources. No remaining missing build-context input found. |
| Postgres baseline query | Inspect `crates/quantrule-evidence-service/src/research/ledger/postgres.rs:757-770`, `postgres_rows.rs:45-58,183-208` | `baselines()` now selects 10 columns in exact `BaselineRow` order: `baseline_id, tier, model_version, run_id, improvement_id, accepted_by, accepted_on, scope, supersedes, created_at`. `model_version` exists from migration 0038. The previous 9-vs-10 column decode defect is fixed. |
| Multi-host harness | Inspect `deploy/multi-host/test.sh:155-165,215-234,313-342`; `crates/quantrule-gateway/src/healthcheck.rs:53-105,145-171`; `auth/middleware.rs:16-80`; `gateway/config.rs:204-237`; `docker/entrypoint.sh`; `tools/verify.sh:239-247` | Harness now uses the product image's `qr-gateway --healthcheck` for `/health` and `/version`, configures token mode with `/run/secrets/bearer_token` (entrypoint stages the secret for UID 10001), uses a 45-char visible-ASCII test token valid under the 32-byte rule, and passes `QUANTRULE_TOKEN_FILE` to `tools/verify.sh` for both gateway curl and shell client. `/health`, `/ready`, and `/version` are open paths in token mode. No new auth or secret-handling issue found. |

## 3. Findings

### Critical / Major

None. The three fixes are correct and do not introduce a new security or correctness defect. The previous re-review's non-blocking Minor findings M1–M3 remain as recorded.

### Minor (pre-existing, non-blocking)

- **M4 (Minor, pre-existing) — Change-scope gate does not classify the new build input as full-gate.** `crates/quantrule-governance/src/gate.rs:224` still defines `BUILD_INPUTS` as only `["docs/registry/indicators.json"]`, while `crates/quantrule-backtest/build.rs` reads `docs/registry/validation.json` and `docs/registry/claim-relationships.json`. A change that touches only either registry file would be classified as `docs` scope and skip the full compile/test gate even though the engine build embeds those bytes. This predates the three fixes; adding both registry JSON files to `BUILD_INPUTS` would close the gap.

## 4. Verdict

**Approve.**

The Dockerfile copy, Postgres `baselines()` column fix, and multi-host harness health/auth updates are sound and consistent with the surrounding build, gateway, secret-entrypoint, and verification contracts. No new Critical or Major issue was found; M4 is a pre-existing minor gate-classification follow-up.
