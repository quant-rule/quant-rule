# Accounts Closure Security Review

- Date: 2026-12-04 (UTC)
- Status: Verified 2026-12-05; residual risks remain human-owned
- Scope: gateway auth, profile ownership, sessions/tokens, result email, research outbox, dev harness
- Baseline: `fix/1455-accounts-closure` on `e3c4c78f` plus the closure diff
- Reviewer: independent subagent session (`ses_dbcbce93cffemJD3TCw23Tbl6F`), read-only
- Claim type: Behaviour Claim

The reviewer inspected the source and tests without modifying files. No build or
test was run in the review. This is an independent agent pass, not human
acceptance.

## Findings

| ID | Severity | Finding | Evidence | Disposition |
|---|---|---|---|---|
| D1 | Major | Retry kept the old `email_id`, so `finish_email` was a no-op after the first retry | `notify.rs`, `postgres/auth.rs`, `auth/store.rs` | Fixed: claim updates `email_id`; test uses distinct ids and two failures |
| D2 | Major | Any submitting profile could cancel a shared run | `postgres_runs.rs`, `runs/memory.rs` | Fixed: only the first submitter may cancel; memory test covers it |
| D3 | Minor | Accounts origin validation used string prefixes | `config.rs` | Fixed: exact URI host parse and bind cross-check; lookalike tests |
| D4 | Minor | A non-owner submitter saw the first submitter's profile id | `routes/runs.rs` | Fixed: detail masks `owner` for another submitter |
| D5 | Minor | Contract glossary and docs still claimed profiles were not a boundary | contract, manual, config, changelog | Fixed: contract regenerated; docs reconciled |
| D6 | Minor | Short code stored as unsalted SHA-256 of a 40-bit secret | `auth/token.rs` | Accepted residual: database-read brute force is bounded by the 15-minute TTL; a peppered hash is a follow-up |

## Residual risks for human acceptance

- Open registration and per-email-only rate limiting allow email bombing and
  unbounded unverified rows; cleanup and per-IP limits are follow-ups.
- A magic link signs the browser into the link owner's account; a confirmation
  step is a follow-up.
- Cookie hardening (`__Host-`, `Cache-Control: no-store`, Secure logout cookie)
  and `/ready` detail exposure remain.
- There is no second factor, account deletion, or email change.
- Internal services and the queue remain trusted-network and unauthenticated.
- The 40-bit code hash has no server-side pepper.

## Fixed in the closure

- Agent tokens can no longer mint another agent token.
- Plaintext SMTP off loopback requires the explicit development flag.
- The seed harness uses an unpredictable temporary directory and cleans it up.
- Research decisions are durable outbox rows; shared runs notify every submitter.

## Verdict

No Critical finding. D1 and D2 were fixed before the closure PR; D3–D5 were fixed
in the same change. D6 and the residual list require explicit human acceptance.
The reviewer does not approve the release; the human owns that decision.

## 2026-12-05 addendum

- D6 is fixed in [#1457](https://github.com/quant-rule/quant-rule/issues/1457):
  the short-code hash now includes the required server-side
  `QR_CODE_PEPPER_FILE`, and a code hashed under another pepper is refused.
- The magic-link confirmation, `Cache-Control: no-store`, and the `Secure`
  HTTPS logout deletion cookie are fixed in the same change.
- Still residual for human acceptance: open-registration abuse beyond the global
  minute cap, the `__Host-` cookie prefix, no second factor, no account deletion
  or email change, and trusted-network internal services.

## 2026-12-05 status addendum

| ID | Severity | Status | Evidence | Links |
|---|---|---|---|---|
| D1 | Major | Verified | `notify.rs` claim updates `email_id`; retry tests | #1453 |
| D2 | Major | Verified | owner-only cancel; memory and Postgres tests | #1453 |
| D3 | Minor | Verified | exact origin parse and lookalike tests | #1453 |
| D4 | Minor | Verified | owner masked on a shared detail | #1453 |
| D5 | Minor | Verified | contract regenerated; docs reconciled | #1453 |
| D6 | Minor | Verified | `QR_CODE_PEPPER_FILE` required; cross-pepper refusal test | #1457 |

This addendum is the machine-readable closure table; it does not rewrite the
published review above. `Verified` means the recorded evidence is present; the
human still owns release acceptance and the residual risks.
