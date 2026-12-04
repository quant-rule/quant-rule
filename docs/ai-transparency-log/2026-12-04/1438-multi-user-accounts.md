# AI Transparency Log — #1438 Multi-User Accounts

- Date: 2026-12-04 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: #1438 and sub-issues #1439..#1451
- Execution plan: `docs/execution-plans/2026-12-04/1438-multi-user-accounts.md`

## Intent and boundary

Human asked for email-only accounts, private per-user data, named agent access,
and opt-in result emails. The plan was approved with user-owned profiles, a
gateway ownership boundary, open/token/accounts modes, and a development
accounts stack. Tenancy, sharing, roles, and passwords remained out of scope.

AI performed the planning, documentation draft, gateway/CLI/browser
implementation, test harness, and verification commands. The human remained the
decision owner and approved the direction and test harness. No independent agent
review is claimed; the security and code-review passes are sequential role
passes by the same agent unless a separate reviewer is recorded.

## Verification and evidence

- `cargo check --workspace`: passed at the time of writing.
- `cargo test -p quantrule-gateway`: passed, including the new accounts tests.
- `cargo test -p quantrule-shell`: passed.
- `cd apps/web && bun test`: passed.
- `qr-governance contract check`: 92 commands, 118 views, 46 errors.
- Docker-based composed and Mailpit end-to-end checks were not run in this
  session; they remain Pending in the plan's verification table.

## Learning and corrections

- The data plane already scopes every record by `profile_id`; the missing
  boundary was the gateway ownership check. This kept the change out of the
  engines.
- The existing shell architecture test forbids a direct `serde` dependency, so
  the session file is parsed through `serde_json::Value` instead.
- The generated command contract validates against the shell registry; the
  bootstrap required moving the old generated table aside before regenerating.
- The token contract cannot express a local session side effect, so the
  `local` binding is empty and the shell documentation states the storage rule.
- Result email delivery is best-effort in this iteration: the terminal event
  carries ids, the gateway fetches the run, and the email log deduplicates. A
  send failure is logged and recorded but not retried.
- Docker/Mailpit verification remains outstanding; no result is claimed as
  observed without a command.
