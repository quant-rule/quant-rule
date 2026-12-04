# AI Transparency Log — #1453 Accounts Remediation

- Date: 2026-12-04 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: #1453
- Execution plan: `docs/execution-plans/2026-12-04/1453-accounts-remediation.md`

## Intent and boundary

The human asked for a checklist against the #1438 plan, then approved the
remediation of its gaps. AI performed the read-only verification, then the
repair implementation, tests, and documentation. The human owns the release
tag, residual-risk acceptance, and final acceptance. The security pass is a
sequential role pass by the same agent; it is not an independent review and no
independent-agent claim is made.

## Verification and evidence

- The #1438 execution plan was read against the merged tree; the 50-row table
  was checked by command and source inspection.
- Confirmed gaps recorded before the fix: `make accounts` on a clean stack,
  absent config/artifact attachments, direct terminal publish and non-retried
  sends, a code limit that never incremented on a wrong hash, missing
  Referrer-Policy, no mail readiness, no open-bind refusal, and missing
  real-stack and security records.

## Learning and corrections

- A failed code hash never reached the stored attempt counter; the lookup must
  be by email, not by the wrong hash. The first proposed fix was rejected for
  that reason and the store API was changed.
- The existing `runs.outbox` already models run.requested/computed durably. The
  terminal event was added to that seam rather than creating a second outbox.
- The gateway consumer's claim is the dedupe boundary. Returning success after
  a send failure was the defect; a bounded re-claim plus a nacked message is
  the smallest correct retry.

## Observed after the repair

- `make accounts-reset` then `make accounts`: clean start on `:8081`; Mailpit on
  `:8025`.
- `make accounts-seed` twice: the same five identities, no duplicate agent
  token; `make accounts-smoke`: 17 passed, 0 failed.
- A live Alice run pair completed after migration 31; the evidence outbox
  published `run.finalized`, and Mailpit received one result email per run.
  The email carried 35 attachments, including `config/model.json`,
  `config/strategy.json`, `config/portfolio.json`, `portfolio/metrics.json`,
  the result artifacts, and a `manifest.json` for the 10 MiB cap.
- Gateway accounts tests: 12 passed, including code attempts, expiry, closed
  registration, cookie/CSRF, and the 19-path cross-user matrix.
- `tools/gate.sh`: full gate passed, exit 0. `cargo clippy` clean;
  `qr-governance check --all` passed.
- Browser: `bun run check` 0 errors/0 warnings, `bun test` 274 passed,
  `bun run e2e` 124 passed with the live test skipped; `make accounts-e2e`
  ran the fixture suite and one live two-context Alice/Bob isolation test.
- Open versus accounts: the same verify-mini pair produced
  `sha256:d15bc64f2c36ad324a7ab861b67ded2e38aaa4e7edb9ddfd4415f50c55486697`
  on both the open `:8080` stack and the accounts `:8081` stack.
- The first migration attempt only widened a second check constraint; Postgres
  kept the original `outbox_routing_key_check`. Migration 31 drops it. This was
  found by the live run, not by the unit tests, and is recorded as a correction.

## Follow-up

Release tagging, the release note, independent security acceptance, and the
final human acceptance remain human gates.
