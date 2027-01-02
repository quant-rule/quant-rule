# Security Self-Check

Repository evidence behind L23 slide 30: security is a whole-lifecycle property,
not a scanner badge. The trust boundary and residual risks are in
[`docs/architecture/security.md`](../../../architecture/security.md); the threats
map to the [architecture diagram](../../architecture/src/diagrams/system-architecture.png).

## 1. Threats on the architecture diagram

| # | Boundary / asset | Threat | Response / evidence | Residual / owner |
|---|---|---|---|---|
| T1 | Public gateway port | Unauthenticated or internet-exposed API | `make up` binds `127.0.0.1:8080`; remote needs accounts + HTTPS private network/ingress or token + TLS; token mode returns `401 auth.unauthorized` without a token; `make remote` checks 401/401/200; `QR_INTERNAL_ONLY=1` refuses public internal binds | No public CA/public deployment; human release owner accepts |
| T2 | Gateway → profile ownership | One user reads or mutates another user's profile | `owner_user_id` ownership gate before proxy; source-derived route/method matrix in `tests/common/route_matrix.rs` and `authz_matrix.rs`; exhaustive cross-user+method test `account_cases/signin.rs::every_profile_scoped_route_family_refuses_another_users_profile`; SEC-08 Verified 2027-01-02 | Central ownership gate remains; verified in `docs/architecture/threat-model.md` |
| T3 | Client → gateway input | Traversal, malformed upload, injection | Clients send identifiers, never paths; CSV header/size/monotonicity validation; config schema/cross-config rules; identifier grammar; stable codes; parameterized SQL/no interpolation | Semantically bad valid input remains operator risk |
| T4 | Gateway → internal services | Bypass or direct exposure | Only gateway publishes a port; internal services on private overlay; `QR_INTERNAL_ONLY=1`/`qr-deploy validate`; allowlisted headers/routes; `service_boundary.rs` forbids engine/app links and cross-schema reads | Internal HTTP has no service auth; trusted host/network boundary |
| T5 | Secrets and PKI | Secret leakage in repo, env, logs, prompts | Files under `/run/secrets` mode 600/UID 10001; PKI gitignored; no secret committed/logged; `qr-governance`/`tools/secrets.sh`; AI logs hold no credentials | Host compromise reads mounted secrets; operator owns host |
| T6 | Stores in transit/at rest | Sniffing or impersonation of Postgres/RabbitMQ/MinIO | Internal TLS/private CA, `verify-full`/`amqps`/`https`, queue trusts only private CA, etcd mTLS, ingress TLS 1.2+/HSTS/port 80 closed | v2 shares one Postgres password and MinIO/queue credentials; accepted residual |
| T7 | Supply chain | Compromised dependency, action, base or image | Lockfiles, pinned actions/images, SBOM from staging digest, CVE gate/allowlist, release evidence hashes, no Python in image, governance checks, release gates before push | Image unsigned by design (`ADR-PC-001`); CVE scan is not independent review |
| T8 | Control plane / retries | Duplicate or lost work after timeout/crash | Run row + outbox in one transaction; stable identity, lease/term fence, redelivery, idempotent recompute, evidence re-verifies manifest; no partial publish; DLQ inspected not replayed; unique email log | Duplicate result email after accepted SMTP send may occur; accepted residual |
| T9 | Accounts / session | Takeover, brute force, session theft | Single-use time-limited link/code; peppered code hash; HttpOnly SameSite=Lax cookie, Secure on HTTPS; expiry, rotation, revocation, rate limits; audit-event evidence map in `docs/architecture/security-audit-events.md`; tests in `account_cases/{limits,sessions,tokens}.rs`, `auth_rotation.rs`, `auth_conformance.rs`, `auth::store::tests` | Email is sole factor (D6 deferred); no account deletion/email change; D5 audit hash chain deferred, residual recorded |
| T10 | Backup / restore and host loss | Data loss or corrupted restore | Backup archive manifest/sidecar hashes; restore verifies sidecar/entry/payload before writing; pgBackRest PITR; queue rebuild from rows; no HA/failover claimed | No Real HA; host outage is downtime until restart; operator records data-loss window |
| T11 | AI / agent supply and prompts | Secret leakage, invented package, over-permissioned agent | Repository AI rules: no secrets in prompts, verify packages, scoped tokens, human review, independent tests, AI logs record task/boundary/verification/limits; no AI in signal path or runtime | AI output needs human review and oral defense; sequential review disclosed |

## 2. Allowed and denied tests, gaps

- **Auth/authorization:** `auth_conformance.rs`, `auth_rotation.rs`, `account_cases/{limits,sessions,tokens}.rs`, `accounts.rs`.
- **Ownership/isolation:** `account_cases/signin.rs::every_profile_scoped_route_family_refuses_another_users_profile`; `tests/common/route_matrix.rs` and `authz_matrix.rs` derive routes/methods from the router source; `service_boundary.rs` and `boundary.rs`.
- **Input/rejection:** config guard, contract gate, upload/config/schema validation and stable error codes.
- **Secrets:** `qr-governance` private-key/secret-scan checks; no committed secret.

**Declared gaps:** SEC-08 is verified for current route literals and methods; a
new route, new public method, or new account method fails `authz_matrix.rs`
until classified, and a new profile-route method stays covered by the exhaustive
cross-user matrix; the central ownership gate remains. Remaining recorded
security gaps are D5
(hash-chained audit storage; current evidence map in
[`security-audit-events.md`](../../../architecture/security-audit-events.md))
and D6 (second factor/passkeys). Key/credential contracts are in
[`key-management.md`](../../../architecture/key-management.md); full review
history is [`multi-user-accounts-security-review.md`](../../../audits/2026-12-04/multi-user-accounts-security-review.md).
Tests do not prove production traffic because there is no hosted production.

## 3. Pipeline — CI and CD checks with owners

| Check | Where | Owner |
|---|---|---|
| Governance, links, terms, doc-length, tooling | `ci.yml` `plan-and-check`; `tools/gate.sh` | Implementer/CI; red gate blocks |
| Rust fmt, clippy `-D warnings`, tests, rustdoc | `ci.yml` `rust` (full/governance scope) | Implementer/CI; gate aggregator blocks |
| Browser check/test/build and e2e | `ci.yml` `web`, `web-e2e`, `web-cross-browser` | Implementer/CI |
| Tag/note/version/commit checks | `release.yml` tag gate | Release verifier + human release owner |
| CLI Linux/Windows, tooling, image contract/no-Python, composed tier, staging digest, SBOM, CVE gate, `/health` digest, GitHub release | `release.yml` | Release verifier prepares; human authorizes, pauses, rolls back |
| Dependency/pin/secret hygiene | lockfiles, pinned actions/images, governance, SBOM/CVE gate | Maintainer; human accepts residual |

There is no hosted production deployment step: CD ends at the verified image
digest and release assets; an operator deploys by `make up` on their host. This
matches Checkpoint E and `docs/workflows/release-operations.md`.

## 4. Residual risk — missing, why, who accepts

- **Accepted by the human release owner at the release gate:** no second factor,
  email compromise, open-registration abuse, `__Host-` cookie prefix, no account
  deletion/email change, trusted-network internal services/no service auth, v2
  shared store credentials, unsigned image, no hosted production, no Real
  HA/failover; reasons/mitigations in `docs/architecture/security.md` and the
  2026-12-04 review addenda.
- **Not a production claim:** cross-machine and second-day/second-machine
  determinism are reviewer-executed; `/ready` and run records are evidence, not
  an SLO on hosted traffic.
- **Owner:** Santiago Rojas (human) owns residual-risk decisions; AI reviewers do
  not accept risk. Next check: reviewer second-machine determinism run and the
  next release's full/composed gate.

## 5. Evidence sources and review limits

- Trust boundary, residual risks, and review triggers:
  [`docs/architecture/security.md`](../../../architecture/security.md) and
  [`docs/architecture/threat-model.md`](../../../architecture/threat-model.md).
- Concrete evidence: route/method classification and cross-user matrix in
  `crates/quantrule-gateway/tests/{authz_matrix.rs,common/route_matrix.rs}`;
  credential/key contract in
  [`docs/architecture/key-management.md`](../../../architecture/key-management.md);
  audit-event map in
  [`docs/architecture/security-audit-events.md`](../../../architecture/security-audit-events.md).
- Release and pipeline readiness: [`docs/architecture/release-readiness.md`](../../../architecture/release-readiness.md),
  [`docs/architecture/security-hardening.md`](../../../architecture/security-hardening.md),
  and the current release note linked from the [release index](../../../releases/README.md).
- **Review limit:** this self-check is sequential same-agent evidence, not an
  independent security audit; the human owns acceptance and every residual risk.
  It does not claim hosted production traffic, Real HA, a signed image, or a
  second-factor guarantee.
