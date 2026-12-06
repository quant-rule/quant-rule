# AI transparency log — #1533 on-demand report email

- Date: 2026-12-06 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash
- Work item: #1533, sub-issue of #1504
- Plan: `docs/execution-plans/2026-12-06/1533-report-email.md`

## Intent and boundary

Expose an explicit report-email action from the run report and the research decision.
The change is a gateway control-plane capability: it reuses the existing mailer,
`run_result_message`, the attachment collector, and `gateway.email_log`; it adds no
dependency, no new table, no model or strategy change, and no client-set recipient.
The recipient is the signed-in account's verified email. The send is idempotent per
run and capped per user per hour. The run record remains the canonical copy.

## Proposed work

- Add `ReportEmailReceipt` and the `report.rate_limited` error code.
- Extract the run-message builder from `notify.rs` so the automatic and on-demand
  paths share one message and one attachment cap.
- Add `AuthStore::count_recent_emails`, the memory and Postgres implementations, and
  the `0011` rate-limit index.
- Add `POST /runs/{id}/email`, the `run email <run_id>` command, and
  `ReportEmailAction.svelte` in the run report and the research decision.
- Regenerate the contract to 96 commands and 123 views; update the command, GUI,
  HTTP, changelog, plan, and this log.
- Verify with gateway, shell, web, contract, governance, and full-gate runs.

## Verification and evidence

- `cargo test -p quantrule-api` — 117 passed, including the receipt round-trip.
- `cargo test -p quantrule-gateway` — all targets passed; the new route target has 7
  tests: first send, repeat `already_sent`, 10/hour rate limit, unverified email,
  missing mailer, another user's profile, unknown run, non-succeeded run,
  unauthenticated request, and a failed send reclaimed once.
- `cargo test -p quantrule-shell` — all targets passed; the `run email` integration
  test and the receipt renderer test cover the printed output and the POST path.
- `cd apps/web && bun run check` — 0 errors, 0 warnings; `bun test` — 295 passed;
  `bun run build` — built; Chromium e2e — 156 passed, 1 skipped (accounts live);
  Firefox e2e — 140 passed, 17 skipped (the visual baseline is Chromium-only).
- `qr-governance contract check` — `contract ok: 96 commands, 123 views, 48 errors`;
  `qr-governance check --all` — `governance check ok`; `tools/gate.sh` —
  `gate passed: full`.
- The help visual baseline was regenerated because the command table grew from 95
  to 96 rows.
- Security review (sequential pass by the same agent, not an independent reviewer):
  the recipient is the signed-in user's verified email and the request has no
  recipient field; `require_user` and `request_profile`/`get_owned` enforce the
  session and profile ownership; the run is resolved through the evidence client
  with the profile header and no client path; idempotency is the `email_log` unique
  key; the cap is per user; the attachment collector keeps its 10 MiB cap; the route
  returns a generic mail error and logs the transport error without the recipient;
  the route inherits the bearer seam and the cookie-origin mutation check. Residual
  risk: the fast tier uses a scripted mailer, not a live SMTP relay; the composed
  tier remains the release gate.

## Learning

- Rejected a second `report_email` table: `gateway.email_log` already has the unique
  `(user_id, kind, subject_id)` key, the claim lease, and the status/time fields that
  make it the audit record. The migration adds only the rate-limit index.
- Rejected a client-set recipient: the route reads the signed-in user's verified
  email, so an agent cannot use the product as a relay and no address is accepted
  from the request.
- Corrected the first rate-limit design: the count excludes the same run, so a
  repeated request is answered by the idempotency claim instead of consuming the
  hourly cap and returning 429.
- The automatic notification path was refactored to share `build_run_message`; the
  existing notify tests still pass, so the message shape and attachment cap did not
  drift.
- The shared parity fixture is float-sensitive; `view.json` was edited in place to
  add the command, not rewritten through `JSON.stringify`.
- The gateway migration is pinned in `deploy/postgres/migration-ledger.json`; adding
  `0011_report_email_index.sql` required the pinned checksum and count, enforced by
  `quantrule-runtime --test migration_contract`. The first gate run failed there and
  the manifest was updated with the FNV-1a checksum `45a2bc44f8299ddb`.
