# Security Audit Events and Residual Gap

- Status: Current; hash-chain migration deferred under decision D5
- Part of: [`README.md`](README.md), [`threat-model.md`](threat-model.md), [`security-hardening.md`](security-hardening.md)
- Claim type: Behaviour Claim

QuantRule does not yet have a dedicated hash-chained audit table. This document
maps every current security event to the persistent row evidence that exists,
so the fallback obligation for deferred D5 is explicit and testable.

## 1. Event-to-evidence map

| Event | Persistent evidence | Verification |
|---|---|---|
| Sign-in request / rate limit | `gateway.login_requests` row (`email_normalized`, `requested_at`) | `account_cases/limits.rs`, `auth_conformance.rs`, `store/tests.rs` |
| Code/link issued | `gateway.login_tokens` row with `link_hash`, `code_hash`, `purpose`, `expires_at`, `attempts = 0`, `consumed_at = NULL`; raw code/link never stored | `token.rs` hash/pepper tests; `store/tests.rs::a_code_is_consumed_once_and_expires_after_five_attempts` |
| Verification success | `login_tokens.consumed_at` set once; session row created with `token_hash` only | `account_cases/limits.rs::a_link_or_code_is_single_use`, `signin.rs` |
| Verification failure | `login_tokens.attempts` incremented; the fifth failure consumes or expires the row (`MAX_LOGIN_ATTEMPTS = 5`) | `store/tests.rs::five_wrong_codes_consume_the_row`, `limits.rs` |
| Session created/last used | `gateway.sessions` row (`kind`, `label`, `created_at`, `last_used_at`, `expires_at`, `revoked_at`) | `account_cases/sessions.rs`, `store/tests.rs::a_session_refreshes_its_last_used_time` |
| Session/token revoked or rotated | `sessions.revoked_at` set; old token hash refuses lookup; rotation overlap is bounded | `auth_rotation.rs`, `account_cases/tokens.rs`, `store/tests.rs` |
| Profile ownership refusal | Gateway refuses before proxy; no record is created or mutated by a foreign profile request | `account_cases/signin.rs::every_profile_scoped_route_family_refuses_another_users_profile`, `authz_matrix.rs` |
| Result/document email attempt | `gateway.email_log` row (`kind`, `subject_id`, `status`, `attempts`, `last_error`, timestamps) | `email_claim.rs`, `report_email.rs`, `document_email.rs` |
| Account sweep/retention | `AuthSweep` counts and row deletion after retention; tokens/sessions one day past use/expiry, never-verified users 30 days | `auth/retention.rs`, `store/tests.rs` sweep cases |
| Operational logs | Structured request id/method/route/status; URL/bearer/password markers redacted; no email in request log | `runtime/src/logging.rs` redaction tests |

## 2. Residual gap (D5)

Existing rows are ordinary database rows. A database administrator or
compromised host can alter them without detection; operational logs are not
tamper-evident. The hash-chain migration was deferred (D5) to avoid an
unapproved schema change. Residual risk owner: human release owner. Next check:
a future approved forward-only migration design with append-only hash-chained
security audit rows and an export/verify tool/test. Until then, the event map
above and the cited tests are the evidence; no tamper-evidence claim is made.
