# Multi-User Accounts Security Review

- Date: 2026-12-04 (UTC)
- Status: Verified 2026-12-05 for the closed findings; SEC-08 verified 2027-01-02 (see closure addendum)
- Scope: gateway accounts, sessions, mail, profile ownership, result email
- Baseline: `76b6b4a5` plus #1453
- Reviewer: Security and Privacy Reviewer (sequential role pass by the implementing agent)
- Claim type: Behaviour Claim

This is a read-only review recorded before the #1453 remediation. The reviewer
and the implementer are the same agent; this is not independent acceptance. The
human owns residual-risk acceptance and the release gate.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| SEC-01 | High | Mail content | Result email carried a text summary, not the config/result files | `notify.rs` built `RunEmail` with report only | User cannot archive the evidence the plan promised | Attach files; or link-only | Attach config and artifacts with a 10 MiB cap and a manifest fallback | Mailer and accounts smoke | Fixed | #1453 |
| SEC-02 | High | Delivery | Terminal events were published after the write, not with it; a send failure was recorded and dropped | `finalize.rs` direct publish; `notify.rs` returned `Ok` | Lost result email | Terminal outbox; or poll evidence | Add `run.finalized` to `runs.outbox`, insert in the terminal transaction, retry a failed send | Evidence outbox test, gateway retry test | Fixed | #1453 |
| SEC-03 | High | Auth | A wrong code never reached a stored attempt counter | `consume_login` matched only the exact hash | Short-code brute force | Count by email; or longer code | Require email with a code and count the latest live row | Five-wrong-code tests | Fixed | #1453 |
| SEC-04 | Medium | Browser | `/auth` did not set `Referrer-Policy: no-referrer` | Route table had no auth response header | Link token could leak in a referrer | Header; or token in POST body only | Set `no-referrer` on the sign-in page | Header test | Fixed | #1453 |
| SEC-05 | Medium | Mail | `/ready` did not report mail | `probe.rs` listed services only | A missing mailer looked healthy | Add a mail entry; or fail startup | Report `mail` and mark it down when absent | Accounts stack `/ready` | Fixed | #1453 |
| SEC-06 | Medium | Mode | Open mode could bind a non-loopback host | `AuthConfig` validated only the public URL | An unauthenticated gateway could be exposed | Refuse at startup; or document only | Refuse in `validate_auth_bind` | Config tests | Fixed | #1453 |
| SEC-07 | Medium | CSRF | A cookie mutation with no `Origin` was allowed | `origin_matches` returned true | A cross-site form could mutate an account | Require Origin; or double-submit token | Require Origin on a cookie mutation | Middleware test | Fixed | #1453 |
| SEC-08 | Low | Isolation | The cross-user matrix covered 19 representative paths, not every route | `accounts.rs` path list | A new route could miss the check | Enumerate the route table; or centralize the check | Keep the central check; add a route audit when a family is added | `authz_matrix.rs` route/method parser + cross-user matrix, 2027-01-02 | Verified | #1453 |
| SEC-09 | Low | Review | No independent security acceptance record existed | Plan V-47 | Release could overclaim | Independent reviewer; or record this pass | Record this pass and the limitation | This document | Fixed | #1453 |

No Critical finding is open. SEC-08 was verified on 2027-01-02 by the route/
method parser and cross-user test; the residual risks below remain accepted by
the human at the release gate, not by this record.

## Residual risks

- Email compromise is account takeover. There is no second factor in v1;
  passkeys or TOTP are a follow-up.
- SMTP provider trust and deliverability are operational; SPF, DKIM, and DMARC
  are deployment concerns.
- A retry after the relay accepted a message but before `finish_email` can send
  a duplicate. The unique log and five-attempt cap bound the window.
- A profile scope is organisational within a user. Teams, sharing, and tenancy
  remain out of scope and are not implied by this review.

## Verification

The rows above are checked by the commands recorded in
`docs/execution-plans/2026-12-04/1453-accounts-remediation.md`. A row marked
`Fixed` means the code and a regression test exist; `Verified` is reserved to
the Improvement Verifier after merge.

## 2026-12-05 status addendum

| ID | Severity | Status | Evidence | Links |
|---|---|---|---|---|
| SEC-01 | High | Verified | config/artifact attachments and manifest fallback tests | #1453 |
| SEC-02 | High | Verified | terminal outbox and retry tests | #1453 |
| SEC-03 | High | Verified | five-wrong-code tests | #1453 |
| SEC-04 | Medium | Verified | sign-in page header test | #1453 |
| SEC-05 | Medium | Verified | `/ready` mail probe | #1453 |
| SEC-06 | Medium | Verified | open-mode bind refusal tests | #1453 |
| SEC-07 | Medium | Verified | Origin mutation test | #1453 |
| SEC-08 | Low | Verified 2027-01-02 | `crates/quantrule-gateway/tests/common/route_matrix.rs` parses every route/method; `authz_matrix.rs` fails closed; `account_cases/signin.rs::every_profile_scoped_route_family_refuses_another_users_profile` drives every profile route/method, including PUT/HEAD/OPTIONS on `any` routes | #1453 |
| SEC-09 | Low | Verified | this review record and addendum | #1453 |

This addendum is the machine-readable closure table; it does not rewrite the
published review above. `Verified` means the recorded evidence is present; the
human still owns release acceptance and the residual risks. SEC-08 is Low and
was verified on 2027-01-02; it does not block the release gate.

## 2027-01-02 closure addendum

SEC-08 is closed by source-derived route and method classification rather than
a hand-maintained path list. The test-only parser in
`crates/quantrule-gateway/tests/common/route_matrix.rs` enumerates every
`.route` literal and every registered method, and the cross-user test exercises
every profile-scoped route/method pair. A new route, public method, or account
method fails the gate until it is classified; a new profile-route method stays
covered by the cross-user matrix; the central ownership gate remains unchanged.
