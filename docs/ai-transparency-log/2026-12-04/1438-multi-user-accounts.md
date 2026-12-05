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

- `cargo check --workspace`: passed.
- `cargo test --workspace`: passed.
- `cargo fmt --check` and `cargo clippy --all-targets`: passed.
- `tools/gate.sh`: full gate passed.
- `qr-governance check --all`: passed; contract has 92 commands, 118 views, 46 errors.
- `cargo test -p quantrule-gateway --test accounts`: 6 passed, including the 19-path cross-user route matrix.
- `cargo test -p quantrule-shell --test auth`: passed; session file is mode 600 and logout removes it.
- `cd apps/web && bun run check && bun test`: 0 errors and 274 tests passed.
- `bun run e2e`: 124 passed.
- `make accounts`, `make accounts-seed`, and `make accounts-smoke`: stack healthy; 17/17 isolation, legacy, and agent checks passed.
- A real run through the accounts stack produced two Mailpit result emails to Alice with config hash, data version, digest, and published metrics; Bob's opted-out run produced no result email.
- A real browser-cookie curl flow returned `HttpOnly; SameSite=Lax`, and `/profiles` with only the cookie returned `200`.
- The composed tier against the open `make up` stack could not run because this worktree's existing Compose volume has a different Postgres credential; it remains Pending. The release tag and independent security acceptance also remain human gates.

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
- The accounts stack and Mailpit path were exercised end to end; the open-stack composed tier remains pending because the existing Compose volume uses a different credential.

## Correction (2026-12-05)

The closure, remediation, and release passes superseded the pending notes above:

- `cargo test -p quantrule-gateway --test accounts` now has 17 tests and the
  expanded cross-user route matrix.
- `tools/test_tiers.sh composed` passed on the open and accounts stacks; the
  v4 and v5 canonical digests were unchanged.
- A failed result email is re-claimed and retried, not recorded and dropped.
- `v1.9.2` was released on 2026-12-05 with image
  `sha256:0ab6adf5220e519561c06f0eda79bac15dd9ba3c548f79628b5c4dd88ac78dee`,
  SBOM and CVE assets, 0 Critical, and 0 fixable High findings.
- The earlier `v1.9.0` and `v1.9.1` tags remain published but are superseded;
  the reason is recorded in their release notes and #1457.
