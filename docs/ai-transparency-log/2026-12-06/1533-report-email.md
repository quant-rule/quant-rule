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

No verification result is recorded here before it is observed. Results are appended
as the work lands.

## Learning

Append corrections and rejected alternatives as the work lands. The design correction
already recorded in the plan: reuse `email_log` rather than add a second audit table,
because its unique key and claim lease already encode idempotency and its status fields
are the audit record.
