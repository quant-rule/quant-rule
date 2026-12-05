# Execution Plan — Accounts Residual Hardening and v1.9.0 Release

- Date: 2026-12-05 (UTC)
- Status: Verified
- Owner: Human
- Claim type: `Behaviour Claim`
- Workflow: Audit Workflow → Execution Plan → Verification → Release
- Issue: [#1457](https://github.com/quant-rule/quant-rule/issues/1457)
- AI transparency log: `docs/ai-transparency-log/2026-12-05/1457-accounts-release.md`

## 1. Intent

Close the residual account findings that were not part of the #1455 closure and
finish the release record: the unpeppered short-code hash, the per-email rate
limit with no global ceiling, the automatic magic-link sign-in, and the cache and
logout-cookie hardening. The first `v1.9.0` tag has no image or GitHub release
because the CVE gate refused fixable High OpenSSL packages in the pinned base
image; the first recovery changed only the local `Dockerfile`, so `v1.9.1`
failed the same gate, and a published tag is never moved. `v1.9.2` applies the
refresh to the release image and supersedes both. The account model, the profile
boundary, and the canonical run digest are unchanged.

## 2. Scope

Included:

- a required `QR_CODE_PEPPER_FILE` and a peppered short-code hash;
- a one-minute global sign-in request cap with an index for the window query;
- an explicit browser confirmation before a magic link is consumed;
- `Cache-Control: no-store` on every API response and a `Secure` logout deletion
  cookie on an HTTPS origin;
- regression tests, the accounts config and manual updates, the changelog entry,
  the audit addendum, and the v1.9.0 release record.

Excluded: `__Host-` cookie renaming, per-IP limits, account deletion, email
change, second factors, a cloud mail provider, and a change to the 40-bit code
space. The tag, residual-risk acceptance, and final release acceptance are human
gates.

## 3. Decisions

- The pepper is a separate secret file, not an environment value, so a database
  reader still needs two stores to attack the code. Accounts mode refuses to
  start without it.
- The global cap counts requests across all addresses. It protects the mail
  transport and the unverified-row growth path at the cost that a burst can
  delay every address for up to one minute.
- The magic link is consumed only after the reader presses **Continue with link**.
  A mailbox prefetch or an accidental page load cannot create a session.
- The logout cookie repeats the session cookie's `Path`, `HttpOnly`, `SameSite`,
  `Max-Age=0`, and HTTPS-only `Secure` attributes.
- The `v1.9.0` and `v1.9.1` tags are never moved. The release image
  (`Dockerfile.release`) applies Debian security updates in the runtime stage
  and ships as `v1.9.2`, with a note that supersedes both.

## 4. Work breakdown

1. Pepper config, hashing, compose secret, and tests.
2. Global cap, store seam, Postgres index migration, and tests.
3. Confirmation step and browser e2e coverage.
4. No-store middleware, logout cookie, and gateway tests.
5. Config/manual/changelog/audit/plan updates.
6. Full gate, CI, composed tier, accounts smoke, fixture and live browser e2e.
7. Merge, tag, release note evidence, and issue closure.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| H-01 | Code pepper | Accounts mode requires the pepper; a code hashed under another pepper is refused | `cargo test -p quantrule-gateway --test accounts` | wrong-pepper 401, configured pepper 200 | 17 accounts tests pass; wrong-pepper 401, configured 200 | Pass | Test | 2026-12-05 | — |
| H-02 | Global cap | The next address is refused after the configured global limit | gateway accounts test | third request 429 | third address 429 | Pass | Test | 2026-12-05 | — |
| H-03 | Link confirmation | A token in the fragment does not sign in until confirmed | `bun run test:e2e:accounts` | confirm visible, nav after click | 2/2 auth e2e; no nav before confirm | Pass | Test | 2026-12-05 | — |
| H-04 | No-store | Auth and API responses carry `Cache-Control: no-store` | gateway accounts test + live `curl` | header present | header present on verify and `/auth/status` | Pass | Security | 2026-12-05 | — |
| H-05 | Logout cookie | HTTPS logout deletion carries `Secure`, `HttpOnly`, `Max-Age=0` | gateway accounts test | attributes present | attributes present | Pass | Security | 2026-12-05 | — |
| H-06 | Docs | Config, manual, changelog, audit addendum, and plan status are current | `qr-governance check --all` | no stale claim | governance check ok | Pass | Human | 2026-12-05 | — |
| H-07 | Full gate | The workspace gate passes | `tools/gate.sh` | exit 0 | v1.9.2 full gate passed, exit 0 | Pass | Release | 2026-12-05 | — |
| H-08 | CI | Every required check is green | GitHub checks | all green | PR #1460 green; main CI run 47511669925 success; release run 47513537256 success | Pass | Release | 2026-12-05 | — |
| H-09 | Composed tier | The composed stack passes | `tools/test_tiers.sh composed` | pass | product 1.9.2; queue isolation, 15 Postgres targets, v4/v5 parity; digests `d15bc64f…`, `312e5ab0…` | Pass | Release | 2026-12-05 | — |
| H-10 | Accounts smoke | The accounts stack passes | `make accounts-smoke` | 17/17 | 17/17; stale agent token is refreshed by the seed | Pass | Test | 2026-12-05 | — |
| H-11 | Browser e2e | Fixture and live accounts journeys pass | Playwright suites | pass | 274 unit, 124 fixture e2e, 2 auth, 1 live | Pass | Test | 2026-12-05 | — |
| H-12 | Closure | #1455 and #1457 plans are Verified; audit residuals are classified | plan and audit review | no unexplained open item | #1455 Verified; audit addendum added; v1.9.0 and v1.9.1 superseded; v1.9.2 released | Pass | Human | 2026-12-05 | cleanup follows the evidence merge |
| H-13 | Release | `v1.9.2` note carries tag, image, SBOM, and CVE evidence; `v1.9.0` and `v1.9.1` are superseded | release review | complete record | tag `v1.9.2`; image `sha256:0ab6adf5…`; SBOM `d0aa3791…`; CVE 0 Critical, 0 fixable High | Pass | Release | 2026-12-05 | never move a published tag |

## Risks and recovery

- A deployment in accounts mode without the pepper fails to start. This is
  intentional; the secret is generated by `tools/secrets.sh` and mounted by the
  accounts overlay.
- The global cap is an availability trade-off. An operator can raise
  `QR_LOGIN_GLOBAL_PER_MINUTE` without a code change.
- A migration adds one index; a rollback leaves an unused index and no data
  change.
- No-store is additive and does not alter the response body or the canonical
  run digest.

## Stop conditions

Stop on a cross-user read, a code that verifies under the wrong pepper, a
magic-link session before confirmation, a missing `Secure` attribute on HTTPS,
a failed migration, a changed canonical digest, a failed gate, a Critical
security finding, or an unauthorized tag.
