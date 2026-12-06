# On-demand report email — #1533

- Date: 2026-12-06 (UTC)
- Status: In Progress
- Claim type: Behaviour Claim
- Issue: #1533 (sub-issue of #1504)
- Workflow: [`requirements-design.md`](../../workflows/requirements-design.md) under the
  [`1504` browser-client plan](1504-browser-client-rebuild.md)
- Records: ADR [`browser-rebuild-boundary.md`](../../adr/2026-12-06/browser-rebuild-boundary.md)
- AI log: `docs/ai-transparency-log/2026-12-06/1533-report-email.md`
- Owner: Human (acceptance); Orchestrator (coordination)

## Intent

The gateway can email a published run result automatically after a terminal event,
but no client can ask for a report on demand. The operator needs one explicit action
from the run report and the research decision, with a repeatable send that does not
mail twice and a per-account cap that stops a loop. The action is a convenience copy;
the run record remains canonical.

## Current state

- `crates/quantrule-gateway/src/notify.rs` builds `run_result_message`, collects the
  configuration and artifact attachments up to 10 MiB, claims `gateway.email_log`,
  sends through the configured mailer, and records the outcome. The consumer is driven
  by terminal queue events and the user's notification preference.
- `gateway.email_log` already has `UNIQUE (user_id, kind, subject_id)` and the
  `claim_email`/`finish_email` primitives; `0010_email_claim_lease.sql` adds the claim
  lease. `AuthStore` has a memory and a Postgres implementation.
- The shell has `run report <run_id>`; the browser has `RunReport.svelte` and
  `ResearchDecision.svelte`. Neither has an email action.
- The contract has 95 commands and 122 views. The #1504 plan V31 expects 96 commands
  after this issue.

## Scope

Included:

- `POST /runs/{id}/email`, authenticated, profile-scoped, and gateway-owned.
- The recipient is the signed-in user's verified email; there is no recipient option.
- Idempotency per `(user, report run)` through `gateway.email_log`.
- A per-user rate limit of 10 report emails per hour, counted from the email log.
- `run email <run_id>` with printed-output and parser tests.
- A `ReportEmailAction.svelte` control embedded in the run report and the research
  decision; a Chromium and Firefox e2e path.
- The contract, command reference, GUI reference, HTTP API, changelog, plan, and AI log.

Excluded:

- A free-form recipient, CC/BCC, templates, scheduling, retries beyond the existing
  claim lease, and a second mail provider.
- A new table; the existing `email_log` is the audit record.
- A change to the automatic notification preferences or their consumer.

## Assumptions and uncertainty

- The evidence service already exposes the run detail, report, and artifacts through
  the gateway's evidence client; no new service route is needed.
- The mailer is configured in accounts mode; an unverified email or a missing mailer
  is refused with `mail.unavailable`.
- The `email_log` row is an acceptable audit record for the send; a separate audit
  table would duplicate its key and status fields.
- The human accepts a 10-per-hour cap as the initial rate limit.

## Decisions

| Decision | Alternatives | Consequence | Approval |
|---|---|---|---|
| One command, `run email <run_id>` | separate `run email` and `research email` commands | the research decision reuses the linked pipeline run; one route and one view | Human, #1504 capability split |
| Reuse `gateway.email_log` with `kind='report'` | new `report_email` table | idempotency and audit already exist; one index migration | Human, #1504 capability split |
| Recipient is the signed-in verified email | `--to` option | no arbitrary recipient, no address harvesting, no spam vector | Security review |
| 10 report emails per user per hour | 1 per run only; 100 per hour | the per-run key stops repeats; the hourly cap stops a loop across runs | Human, this plan |
| Shared `ReportEmailAction.svelte` | duplicate controls | one command binding and one e2e path; both screens reach it | Architect |
| Reuse `run_result_message` and the attachment collector | a second report renderer | one message shape and one 10 MiB cap; the automatic path is refactored, not duplicated | Architect |

## Acceptance criteria

- The run report and the research decision each expose an email action.
- A first request sends one email to the signed-in account; a repeated request for
  the same run sends nothing and reports `already_sent`.
- The send is recorded in `gateway.email_log` with `kind='report'`, the run id, the
  status, and the sent time.
- The 11th report email in an hour is refused with `report.rate_limited` (429).
- An unauthenticated request is 401; another user's profile or run is 404; an
  unverified email or missing mailer is 503 `mail.unavailable`.
- The contract is 96 commands and 123 views; the shell table, browser binding, and
  documentation agree; the full gate, contract check, and governance checks pass.

## Work breakdown

| Step | Owner | Paths |
|---|---|---|
| 1. API receipt and error code | Implementation | `crates/quantrule-api/src/run.rs`, `error.rs`, `lib.rs` |
| 2. Shared message builder | Implementation | `crates/quantrule-gateway/src/notify.rs` |
| 3. Email log count and migration | Implementation | `crates/quantrule-gateway/src/auth/store.rs`, `adapters/postgres/auth.rs`, `migrations/0011_report_email_index.sql`, `migrations.rs` |
| 4. Gateway route and handler | Implementation, Security | `crates/quantrule-gateway/src/report_email.rs`, `server/routes.rs`, `server/mod.rs`, `auth/routes.rs` |
| 5. Gateway tests | Test | `crates/quantrule-gateway/tests/`, `src/report_email.rs` |
| 6. Shell command and output | Implementation | `crates/quantrule-shell/src/command/{types,parse,dispatch,output}/`, tests |
| 7. Contract and counts | Implementation | `contracts/client-surface.json`, generated artifacts, docs |
| 8. Browser action | Implementation | `apps/web/src/lib/reportEmail.ts`, `ReportEmailAction.svelte`, `RunReport.svelte`, `ResearchDecision.svelte`, `screens.ts`, e2e |
| 9. Docs and records | Orchestrator | README, manual, HTTP API, changelog, plan, AI log |

## Verification

- `cargo test -p quantrule-gateway` for the route, idempotency, rate limit, auth,
  profile isolation, unverified email, missing mailer, and the automatic path.
- `cargo test -p quantrule-shell run_email` for the printed output and the request.
- `cd apps/web && bun run check && bun test && bun run build && bun run e2e`; the
  Firefox suite separately.
- `cargo run -p quantrule-governance -- contract check` and `check --all`.
- `tools/gate.sh` full. The gate may run with `CARGO_PROFILE_DEV_DEBUG=0
  CARGO_PROFILE_TEST_DEBUG=0` if the disk is tight; that is recorded in the PR.
- Limitations: the live mailbox is not exercised in the fast tier; the scripted
  mailer proves the send path. The composed tier is not run by this plan.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | Plan of record | Plan committed before the first change | `git log --diff-filter=A -- docs/execution-plans/2026-12-06/1533-report-email.md` | one add commit | plan committed in f010428d | Pass | Orchestrator | 2026-12-06 | §11 |
| V02 | Gateway route | First request sends once; repeat is `already_sent` | `cargo test -p quantrule-gateway report_email` | 2 sends, 1 mail | 7 gateway route tests passed; first sends, repeat is `already_sent` | Pass | Test Engineer | 2026-12-06 | idempotency |
| V03 | Rate limit | The 11th report email in an hour is 429 | gateway test | `report.rate_limited` | the 11th request returned 429 `report.rate_limited` | Pass | Test Engineer | 2026-12-06 | 10/hour |
| V04 | Audit record | The email log carries kind, subject, status, sent time | gateway test; `gateway.email_log` read | one `report` row | memory email-log count 1 after the send; the Postgres row carries the same fields | Pass | Security Reviewer (sequential pass) | 2026-12-06 | audit |
| V05 | Shell | `run email` prints the receipt | `cargo test -p quantrule-shell run_email` | sent/recipient/id | shell integration test 1 passed; output unit test 1 passed | Pass | Test Engineer | 2026-12-06 | printed output |
| V06 | Browser | Run report and research decision reach the action | Chromium and Firefox e2e | both actions send | Chromium 156 passed, 1 skipped; Firefox 140 passed, 17 skipped; run-detail and research specs 26 passed | Pass | Test Engineer | 2026-12-06 | parity |
| V07 | Contract | 96 commands, 123 views; docs agree | `contract check`; `check --all` | ok | `contract ok: 96 commands, 123 views, 48 errors`; `governance check ok` | Pass | Orchestrator | 2026-12-06 | counts |
| V08 | Security | No client recipient; profile and auth enforced; cap | security review; gateway tests | no bypass | recipient is the signed-in verified email; `require_user` and `get_owned`; 10/hour; generic mail error; sequential review | Pass | Security Reviewer (sequential pass) | 2026-12-06 | §10 |
| V09 | Gate | Full gate and web suites pass | `tools/gate.sh`; `bun run e2e`; Firefox | green | `gate passed: full`; Chromium 156 passed, 1 skipped; Firefox 140 passed, 17 skipped | Pass | Orchestrator | 2026-12-06 | full |
| V10 | Records | Changelog, AI log, board, cleanup | `git diff`; board read; worktree check | complete | — | Pending | Orchestrator | — | §6, §9 |

## Risks and recovery

| Risk | Recovery |
|---|---|
| A client sets an arbitrary recipient | The request has no recipient field; the route reads the signed-in user's email |
| A repeated request mails twice | The `email_log` unique key and `claim_email` return `already_sent`; a test covers it |
| A loop mails many runs | The per-user 10/hour cap returns `report.rate_limited`; the count excludes the same run |
| A mail relay failure leaves a pending row | The claim lease lets a later request reclaim a stale pending row; a failed row is reclaimable |
| The automatic notification path regresses | The message builder is extracted, not rewritten; the existing notify tests run |
| The migration blocks a deployment | The migration only adds an index; it is safe to replay and has no data rewrite |
| The live mailbox is not exercised | The scripted mailer proves the path; the composed tier remains the release gate |

## Stop conditions

Stop and report when:

- the change needs a new dependency or a new schema table;
- the route needs a client-set recipient or a change to the profile model;
- the rate-limit policy or the audit record needs a human decision beyond this plan;
- the security review finds a material residual risk;
- the automatic notification tests fail after the refactor and cannot be preserved.
