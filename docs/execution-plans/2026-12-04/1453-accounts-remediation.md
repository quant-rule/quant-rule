# Execution Plan — Accounts Remediation

- Date: 2026-12-04 (UTC)
- Status: In Progress
- Owner: Human
- Claim type: `Behaviour Claim`
- Workflow: Audit Workflow → Execution Plan → Security Review
- Issue: [#1453](https://github.com/quant-rule/quant-rule/issues/1453)
- AI transparency log: `docs/ai-transparency-log/2026-12-04/1453-accounts-remediation.md`

## 1. Intent

Close the gaps found when #1438 was checked against its plan: a clean
`make accounts` start, the result-email payload, durable terminal delivery,
the five-attempt code limit, and the security and real-stack evidence that was
still pending. The merged account model is unchanged; this plan repairs the
delivery, test, and operational edges.

## 2. Scope

Included:

- `make accounts` creates the gateway container before reading its image id.
- A terminal run notification is written in the same transaction as the
  terminal run state; the publisher retries it. The gateway retries a failed
  send through its email log without sending a second copy.
- Result email carries the run configuration files and artifacts (10 MiB cap),
  or a manifest when the cap is reached.
- A wrong sign-in code counts against a five-attempt budget; expiry,
  enumeration, and closed registration are tested.
- `Referrer-Policy: no-referrer`, CSRF/Origin and cookie tests, mail readiness,
  open-mode non-loopback refusal, and a configuration-validation matrix.
- Legacy preservation, full route-matrix, mutation, digest, two-browser
  isolation, and delegated-agent tests.
- Harness README and fixtures; module-map, migration, ADR, and security records.

Excluded, because they remain human gates: the `v1.9.0` tag, the release note
date, and final acceptance of residual risk. Teams, sharing, tenancy, account
deletion, and per-profile tokens remain out of scope.

## 3. Decisions

- `runs.outbox` gains `run.finalized`; the terminal write inserts it in the
  same transaction and no longer deletes the outbox. A terminal row is inserted
  once, so a restart cannot re-email history.
- The gateway keeps `email_log`; a failed row may be re-claimed up to five
  sends. The queue is nacked on send failure, which supplies the retry.
- `VerifyLoginRequest` carries the email for a code attempt. The link token is
  high entropy and does not need it. Browser and shell pass the address they
  already used for the request.
- Attachments are built by one mail-message constructor, so SMTP and the file
  sink produce the same MIME body.

## 4. Acceptance criteria

- A clean `make accounts`, `make accounts-seed`, and `make accounts-smoke` pass.
- One terminal run produces one email with the config and result artifacts;
  opt-out, duplicate, retry, cap, and cross-user tests pass.
- A sixth wrong code cannot succeed; the first five are counted.
- Security and real-stack test rows in the #1438 plan move from `Pending`.
- No Critical security finding is open. The full gate passes.

## 5. Work breakdown

1. Fix the accounts target; add the remediation plan, AI log, and changelog.
2. Enforce the code-attempt limit in the memory and Postgres stores; pass the
   email from both clients; add expiry/enumeration/registration tests.
3. Add `run.finalized` to the evidence outbox and migration 30; insert it in
   both finalizers; remove the direct publish; test duplicate and retry.
4. Add mail attachments and the 10 MiB cap; fetch the config and artifacts;
   add retry and dedupe semantics to `email_log`.
5. Add security headers, CSRF/Origin tests, mail readiness, open-bind validation,
   and the configuration matrix.
6. Add the remaining integration tests and the real-stack browser check.
7. Write the security record and reconcile the architecture, migration, harness,
   and release documents.
8. Run the full gate and the accounts smoke; record evidence below.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Clean accounts start | `make accounts` starts from empty volumes | `make accounts-reset && make accounts` | healthy on :8081 | healthy on :8081 | Pass | Test | 2026-12-04 | — |
| R-02 | Seed/smoke | seed is idempotent and smoke passes | `make accounts-seed` twice; `make accounts-smoke` | 17/17, no duplicate agent token | 17/17; token count stable | Pass | Test | 2026-12-04 | — |
| R-03 | Code attempts | sixth attempt refused | gateway auth tests | fifth consumes the row | 12/12 passed | Pass | Test | 2026-12-04 | — |
| R-04 | Terminal outbox | one durable finalized row | evidence outbox tests | one row, no worker intent | 101+ conformance tests pass | Pass | Test | 2026-12-04 | — |
| R-05 | Email retry | failed send retried, sent once | gateway store tests | failed row re-claimed; sent row not | passed | Pass | Test | 2026-12-04 | — |
| R-06 | Attachments | config + results, cap honored | live Mailpit message | config/artifact attachments; manifest | 35 attachments, manifest | Pass | Test | 2026-12-04 | — |
| R-07 | Security tests | CSRF, cookie, header, bind | gateway tests | all pass | 12/12 accounts + unit tests | Pass | Security | 2026-12-04 | Sequential pass |
| R-08 | Real browser isolation | Alice/Bob contexts isolated | live `make accounts-e2e` | each context sees own profile | 1 live two-context test passed; 124 fixture tests passed | Pass | Test | 2026-12-04 | — |
| R-09 | Digest | open vs accounts run | verify pair on :8080 and :8081 | same canonical digest | both `sha256:d15bc64f…` | Pass | Release | 2026-12-04 | — |
| R-10 | Full gate | gate passes | `tools/gate.sh` | pass | full gate passed, exit 0 | Pass | Release | 2026-12-04 | — |
| R-11 | Security record | no Critical finding | review document | Fixed/accepted | review recorded | Pass | Security | 2026-12-04 | Not independent |
| R-12 | Docs | governance passes | `qr-governance check --all` | pass | governance ok | Pass | Human | 2026-12-04 | — |

## 7. Risks and recovery

- The outbox migration changes a check constraint; it is additive and the old
  rows remain valid. A rollback changes the image, not the schema.
- An email retry can duplicate a send if the relay accepted the message but the
  process died before `finish_email`; the unique log and at-most-five claims
  bound the impact. Residual risk is recorded.
- The 10 MiB cap limits the mailbox copy, not the canonical run record; a large
  run falls back to the manifest and link.

## 8. Stop conditions

Stop and escalate on a cross-user read, a token or code in logs, a changed
canonical digest, a Critical security finding, an unapproved dependency, or a
migration that cannot be applied to an existing database.
