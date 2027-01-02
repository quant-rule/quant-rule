# Security Self-Check

This is the repository evidence behind L23 slide 30. Security is a property of
the whole lifecycle; a scanner badge alone is not evidence. The trust boundary
and the detailed residual risks are in
[`docs/architecture/security.md`](../../../architecture/security.md).

## 1. Threats on the architecture diagram

The diagram is [`../../architecture/src/diagrams/system-architecture.png`](../../architecture/src/diagrams/system-architecture.png).
Each boundary or data flow has a threat and a response.

| # | Boundary / asset | Threat | Response / evidence | Residual / owner |
|---|---|---|---|---|
| T1 | Public gateway port | Unauthenticated or internet-exposed API access | Local `make up` binds `127.0.0.1:8080`; remote requires accounts + HTTPS over a private network/ingress or token + TLS in lab/reference; gateway returns `401 auth.unauthorized` without a token in token mode; `make remote` refuses defaults and checks 401/401/200; `QR_INTERNAL_ONLY=1` refuses public internal binds | No public CA/public deployment; human release owner accepts |
| T2 | Gateway → user/profile ownership | One user reads or mutates another user's profile/records | Every profile carries `owner_user_id`; gateway proves ownership before proxy; every route literal is classified in `crates/quantrule-gateway/tests/authz_matrix.rs` (public set checked against middleware `OPEN_PATHS`, fail-closed on new routes); exhaustive cross-user+method test `crates/quantrule-gateway/tests/account_cases/signin.rs::every_profile_scoped_route_family_refuses_another_users_profile` covers every profile-scoped route pattern/method family | SEC-08 closed by exhaustive route/method matrix; central ownership gate and authz checker remain; verified in `docs/architecture/threat-model.md` |
| T3 | Client → gateway input | Path traversal, malformed upload, injection | Clients send identifiers, never filesystem paths; CSV header/size/monotonicity validation; config schema/cross-config rules; identifier grammar; stable rejection codes; no SQL string interpolation | Uploaded data can still be semantically bad (valid config, bad hypothesis); operator responsibility |
| T4 | Gateway → internal services | Internal service bypass or direct exposure | Only gateway publishes a port; internal services on bridge/private overlay; `QR_INTERNAL_ONLY=1` + `qr-deploy validate` refuse unsafe bind; gateway forwards an allowlisted header/route set; boundary test `service_boundary.rs` forbids gateway engine/app links and cross-schema reads | Internal HTTP has no service authentication; trusted host/network is the boundary; accepted residual |
| T5 | Secrets and PKI | Secret leakage in repo, env, logs, or prompts | Secrets are files under `/run/secrets` (mode 600, UID 10001); PKI is Git-ignored; no secret committed or logged; `qr-governance` and `tools/secrets.sh` guards; AI logs contain no credentials | A host compromise can read mounted secrets; operator/host security is the boundary |
| T6 | Data stores in transit/at rest | Sniffing or impersonation of Postgres/RabbitMQ/MinIO | Internal TLS with private CA; `verify-full` / `amqps` / `https`; queue adapter trusts only the private CA; etcd mTLS; certificates staged by `pki-init`; v3 ingress TLS 1.2+, HSTS, port 80 closed | v2 shares one Postgres password and MinIO/queue credentials; a compromised host can read four databases/bucket; accepted residual in security.md |
| T7 | Supply chain | Compromised dependency, action, base or release image | Lockfiles, pinned actions and images, SBOM generated from staging digest, CVE gate with allowlist, release evidence hashes, no Python in image, `qr-governance` checks; release workflow gates run before version push | Image is unsigned by design (`ADR-PC-001`); CVE scan is not independent review; human accepts residual |
| T8 | Control plane/retries | Duplicate or lost work after timeout/crash | Run row + outbox in one transaction; stable run identity, lease/term fence, queue redelivery, idempotent recompute, evidence re-verifies manifest; no partial publish; dead-letter inspected not replayed; unique email log bounds duplicate result email | A retry after SMTP acceptance can duplicate one email; accepted residual |
| T9 | Accounts/session | Account takeover, brute force, session theft | Single-use time-limited link/code; code hash peppered; HttpOnly `SameSite=Lax` cookie, Secure on HTTPS; session/token expiry, rotation and revocation; rate limits; persistent account rows mapped as audit-event evidence in `docs/architecture/security-audit-events.md`; tests in `account_cases/{limits,sessions,tokens}.rs`, `auth_rotation.rs`, `auth_conformance.rs`, and `auth::store::tests` | Email possession is the only factor (D6 deferred); no account deletion/email change; hash-chain audit migration deferred (D5) with residual risk recorded; human-owned |
| T10 | Backup/restore and host loss | Data loss or corrupted restore | Backup archive with manifest and sidecar hashes; restore verifies sidecar/entry/payload hashes before writing; pgBackRest PITR contract; queue rebuild from rows; no HA/failover claimed | No Real HA; host outage is downtime until restart; operator restores and records data-loss window |
| T11 | AI/agent supply and prompts | Secret or proprietary data in prompts; invented package; over-permissioned agent | Repository AI rules: no secrets in prompts, verify packages, scoped tokens, human review, independent tests, AI logs record task/boundary/verification/limits; no AI in the signal path or runtime product | AI-authored code still requires human review and oral defense; sequential AI review is disclosed, not independent |

## 2. Tests — allowed and denied cases, gaps

Allowed/denied evidence is in the gateway and boundary tests:

- **Authentication/authorization:** `crates/quantrule-gateway/tests/auth_conformance.rs`,
  `auth_rotation.rs`, `account_cases/limits.rs`, `account_cases/sessions.rs`,
  `account_cases/tokens.rs`, `accounts.rs`.
- **Ownership/isolation:** `every_profile_scoped_route_family_refuses_another_users_profile`
  in `account_cases/signin.rs`; cross-user matrix in `accounts.rs`.
- **Service/schema boundary:** `crates/quantrule-gateway/tests/service_boundary.rs`
  (gateway links no app/engine/service crate; no cross-schema read; simulation
  cannot read strategy or write a run); `boundary.rs`; `signal_math.rs`.
- **Input/rejection:** config guard and contract gate tests; upload/config/schema
  validation and stable error codes in data/config tests.
- **Secrets:** `qr-governance` private-key and legacy/term checks; no secret is
  committed in the tree.

**Declared gaps:** the exhaustive route/method matrix closes SEC-08 for current
route literals; a new route fails `authz_matrix.rs` until its ownership class
is added, and the central ownership gate remains enforced. Remaining recorded
security gaps are deferred decisions D5 (hash-chained tamper-evident audit
storage; current event evidence is mapped in
[`docs/architecture/security-audit-events.md`](../../../architecture/security-audit-events.md))
and D6 (second factor/passkeys). Key storage and the passwordless credential
contract are in
[`docs/architecture/key-management.md`](../../../architecture/key-management.md).
The full route/surface risk history is recorded in
[`docs/audits/2026-12-04/multi-user-accounts-security-review.md`](../../../audits/2026-12-04/multi-user-accounts-security-review.md)
and the closure review. Tests do not prove production traffic because there is
no hosted production environment.

## 3. Pipeline — CI and CD checks with owners

| Check | Where | Owner / decision |
|---|---|---|
| Governance, links, terms, doc-length, tooling | `ci.yml` `plan-and-check`; local `tools/gate.sh` | Implementer/CI; failing gate blocks merge |
| Rust fmt, clippy `-D warnings`, tests, rustdoc | `ci.yml` `rust` (full/governance scope) | Implementer/CI; `gate` aggregator blocks |
| Browser check/test/build | `ci.yml` `web` | Implementer/CI |
| Chromium and Firefox e2e | `ci.yml` `web-e2e`, `web-cross-browser` | Implementer/CI |
| Release tag, note, version/commit checks | `release.yml` tag gate | Release / Operations Verifier + human release owner |
| CLI Linux/Windows, browser/tooling, image contract/no-Python, composed tier, staging digest, SBOM, CVE gate, `/health` digest, GitHub release | `release.yml` | Release / Operations Verifier prepares; human release owner authorizes, pauses, or rolls back |
| Dependency/pin/secret hygiene | lockfiles, pinned actions/images, `qr-governance`, SBOM/CVE gate | Maintainer; human accepts residual (unsigned image, allowlist) |

There is no hosted production deployment step: the product is self-hosted, so
CD ends at the verified image digest and release assets; an operator deploys by
`make up` on their host. This boundary is stated in Checkpoint E and
`docs/workflows/release-operations.md`.

## 4. Residual risk — what is missing, why, who accepts

- **Accepted by the human release owner at the release gate:** no second factor,
  email account compromise, open-registration abuse, `__Host-` cookie prefix,
  no account deletion/email change, trusted-network internal services/no
  service auth, v2 shared Postgres/MinIO/queue credentials, unsigned image, no
  hosted production environment, no Real HA/failover. Reasons and mitigations
  are in `docs/architecture/security.md` and the two 2026-12-04 security review
  addenda.
- **Not a production claim:** cross-machine determinism and second-day/second-
  machine reproducibility are reviewer-executed; the link is
  `/ready` and run-record evidence, not an SLO on hosted traffic.
- **Owner:** Santiago Rojas (human) is the decision owner for residual risk; AI
  reviewers do not accept risk. The next check is the reviewer second-machine
  determinism run and the next release's full/composed gate.
