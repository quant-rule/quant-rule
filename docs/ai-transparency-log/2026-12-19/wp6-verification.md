# AI Transparency Log — WP6 Verification Evidence

- Date: 2026-12-19 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `wp6-verification`; no issue assigned
- Plan: `docs/execution-plans/2026-12-19/wp6-verification.md`
- Branch: `feat/wp6-verification`

## Intent and boundary

Collect honest WP6 verification evidence: fresh-context independent code/security
review subagents, real Composed and local multi-host tiers, live migration/rollback
and frozen `price-core` compatibility checks, and updated records. No release tag,
production deployment, `price-core` change, claim acceptance, or baseline change
was performed. Human instruction `aprove proceed` is recorded as the approval basis
for the verification work; no external human audit is claimed.

## Implemented

- Created the worktree, plan, and this log.
- Spawned a fresh-context independent code/security review subagent. Its report
  `docs/reports/2026-12-19/independent-code-security-review.md` returned
  **Request changes** with Major F1 (accepted-baseline gate fail-open for
  single-model v12 and legacy multi-model configs) and F2 (panel session-calendar
  Debug comparison), plus Minor F3–F6.
- Remediated F1–F6:
  - Moved strategy selection parsing to `routes/strategy_selection.rs`; fail-closed
    missing/malformed/legacy strategy handling, exact baseline-map validation, and
    accepted-baseline checks for every v12 run/stage selection (single and multi),
    with negative tests.
  - Added canonical `TradingCalendar` tokens (`utc-24x7`, deterministic weekly) and
    used them in canonical metadata, panel validation, and provenance; added an
    end-to-end `load_panel_series` test.
  - Hardened legacy context state validation, evaluator state parsing, missing
    bounds/randomization controls, model-contracts scope/condition/symlink path
    checking; completed trend protocol closure fields and validator addendum.
- Follow-up fresh-context subagent re-review
  (`docs/reports/2026-12-19/independent-code-security-re-review.md`) returned
  **Approve**; no Critical/Major findings. Re-review notes M1–M3 are non-blocking:
  direct custom-claims CLI can still construct an event state filter with no
  condition (registry validation rejects it), non-event campaign verdict fails
  closed because no `random_p` is computed, and legacy domain provenance keeps the
  `Debug` session string to preserve frozen `price-core` bytes.
- Built the current branch image and ran verification. Found and fixed three real
  verification defects:
  - `Dockerfile` missing `COPY docs/registry/claim-relationships.json` (clean
    image build failed in `quantrule-backtest/build.rs`).
  - Postgres research ledger `baselines()` SELECT omitted `model_version`
    (Composed `research_ledger` failed decoding column 7).
  - Multi-host harness used nonexistent `curl` inside the product image and open
    auth mode on a non-loopback bind; switched probes to `qr-gateway --healthcheck`,
    configured token mode with a test bearer token file, and passed
    `QUANTRULE_TOKEN_FILE` to `tools/verify.sh`.
- A fresh-context subagent addendum
  (`docs/reports/2026-12-19/independent-code-security-re-review-addendum.md`)
  returned **Approve** for those three fixes and noted pre-existing Minor M4
  (`gate.rs` `BUILD_INPUTS` missing `validation.json`/`claim-relationships.json`);
  M4 was fixed with a regression test in `gate.rs`.
- Updated `docs/reports/2026-12-19/wp6-verification.md`, the superseded blocker
  record, master WP6-V1 row, plan, changelog, and this log.

## Verification

- `cargo fmt --all -- --check` — passed.
- `cargo test -q -p quantrule-governance` — 401 passed; `cargo run -q -p quantrule-governance -- check --all` — `governance check ok` after fixes.
- `cargo test -q -p quantrule-evidence-service` — all non-ignored tests passed, including new multi-model/selection negative tests.
- `cargo test -q -p quantrule-model calendar` — 5 passed; `cargo test -q -p quantrule-app --test report_spec_isolation` — 2 passed.
- `cargo test -q -p quantrule-runtime --test migration_contract` — 5 passed; `cargo test -q -p quantrule-evidence-service --lib migrations` — 20 passed; `cargo test -q -p quantrule-app --lib price_core` — 2 passed; `cargo test -q -p quantrule-model-service --test model` — 8 passed.
- Clean image build `docker build -t quantrule-server:local .` — exit 0; image `sha256:8b90c12124194a4bf7237e7238d818f7f13ba591c13a9f9232c3170fe7e7607a`.
- `COMPOSE_PROJECT_NAME=quantrule-wp6 ... tools/test_tiers.sh composed` — exit 0; queue isolation, 17 Postgres targets, RabbitMQ quorum, v4 digest `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5`, v5 digest `sha256:6fa5c2853df13e9b3aa6618868bffecebec020f2835db9b14612ffa695a9645c`.
- `tools/test_tiers.sh multi-host` — exit 0; all six service digests matched; one-worker and two-worker digest `sha256:553498…` matched Composed v4.
- Live migration/rollback: `runs.schema_migrations` version 39 checksum `4f34242c6b8a22b1`; `runs.runs.model_selection` nullable jsonb; previous image `sha256:917b…` one-off `qr-evidence` with `QR_MIGRATE=0` probed healthy against the migrated schema.
- `cargo fmt --all -- --check` and `cargo run -q -p quantrule-governance -- check --all` — passed.
- `tools/gate.sh` — passed full with worktree-local target after final plan/evidence updates (335 web tests, workspace tests, clippy, rustdoc, governance).
- Fresh-context subagent reviews: initial Request changes → remediated → re-review Approve → addendum Approve (not external human audits).

## Learning

- Independent review caught a real accepted-baseline bypass and a documented-token
  mismatch that sequential checks had missed; the evidence submission boundary is
  the correct fail-closed control and the internal app loader boundary assumption
  is now explicitly documented.
- Composed verification caught two defects the fast gate could not see (missing
  Docker build input and a Postgres-only column omission); the multi-host harness
  also required updating for the current no-curl image and token-mode gateway.
- The strict fail-closed verdict policy was retained even though it makes non-event
  campaign verdicts conservative; fixing `price-core` provenance bytes was
  rejected in favor of preserving frozen output bytes.
