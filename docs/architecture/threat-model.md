# QuantRule Living Threat Model

- Status: Current
- Part of: [`README.md`](README.md), [`security.md`](security.md)
- Related: [`technical diagram`](../course/architecture/src/diagrams/system-architecture.png), [`key-management.md`](key-management.md), [`security-audit-events.md`](security-audit-events.md), [`security-hardening.md`](security-hardening.md)
- Claim type: Behaviour Claim

This is the living threat model behind `docs/architecture/security.md`. Every
boundary and data flow on the architecture diagram has an asset, threat,
attacker, control/response, verifying test, residual risk and owner. Abuse
cases live in the requirements/plan templates; the Security and Privacy Reviewer
gate is triggered by the conditions in `security.md` §9.

## 1. Assets, trust boundaries, and flows

| Zone / flow | Assets | Threat / attacker | Control / response | Evidence / test | Residual / owner |
|---|---|---|---|---|---|
| Public gateway port | sessions, tokens, API | Internet/network attacker: unauthenticated access, request flood | Loopback local bind; accounts+HTTPS or private network/token gate; host/origin gate; route classification; request limits | `gateway.rs`, `auth_conformance`, `auth_rotation`, `authz_matrix`, `proxy.rs`, `session_usage.rs` | No public CA/hosted production; release owner |
| Gateway → internal services | service surface, profile ownership | Network peer or buggy client: bypass, cross-profile read, header smuggling | Only gateway publishes port; `QR_INTERNAL_ONLY`; allowlisted headers/routes; ownership before proxy; schema boundary | `service_boundary.rs`, `accounts.rs`, `http.rs`, `every_profile_scoped_route_family_refuses_another_users_profile` | Internal network trusted, no service auth; low residual owner security reviewer |
| Client → gateway input | datasets, configs, identifiers | Malicious client: traversal, malformed CSV/JSON, injection, oversized upload | Identifier grammar, schema/cross-config validation, streamed upload cap, stable codes, no path interpolation | data/config tests, `config_guard.rs`, `proxy.rs` upload tests | Semantically bad valid input remains operator risk; release owner |
| Gateway auth/session/profile | accounts, sessions, profiles, codes | Credential thief/brute-force: impersonation, replay, fixation, escalation | Single-use time-limited code/link, peppered code hash, HttpOnly/SameSite cookie, revocation/rotation, ownership gate, rate limits | `account_cases/{limits,sessions,tokens}.rs`, `auth_conformance.rs`, `auth_protocol_model.rs`, `authz_matrix.rs` | Email possession is sole factor; passkeys/TOTP deferred (D6); human owner |
| Secrets / PKI / backups | password files, CA keys, SMTP/DB credentials | Host compromise or repo leak: credential theft, symlink overwrite | Mode-600 files under `/run/secrets`, PKI gitignored, redaction, atomic exclusive writes, private-key checker | `private-keys` checker, `tools/secrets.sh`, `token.sh`, runtime logging/config/temp tests | Host compromise reads mounted secrets; operator owns host |
| Internal stores | DB rows, object bytes, queue metadata | Network peer: sniffing, impersonation, cross-schema access | Internal TLS/private CA, per-service DB roles, TLS-only AMQP, MinIO policy, schema boundary | deploy/stateful/observability checks; `service_boundary.rs` | v2 shares store credential scope; host trusted; accepted residual |
| Evidence / artifacts | run records, provenance, digest | Tampering, partial publish, lost artifact | Content-addressed exchange, manifest re-verification, immutable runs, append-only records, backup/PITR | evidence/app tests, backup/restore drill, canonical digest tests | No hosted production; restore data-loss window recorded |
| Control plane / retries | queue messages, outbox | Duplicate/lost work, stale lease, dead-letter replay | Outbox in transaction, stable run id, lease/term fence, bounded retries/DLQ, idempotent recompute, no replay | queue/outbox/lease/stage model tests; failure matrix | SMTP duplicate bounded by email log; accepted residual |
| Supply chain / release | image, actions, lockfiles, SBOM/CVE | Dependency attacker: poisoned package, mutable action, CVE | Lockfiles, pinned actions/images, Cargo audit/Grype gate, SBOM/CVE hashes, no-Python/R guard, secret scan | release workflow checks, `release_audit`, `test_release_contract.sh` | Unsigned image by ADR-PC-001; human accepts residual |
| Research / simulation plane | hindsight marks, research records | Leakage into signal path, cross-profile data | Separate service, boundary guard, no run artifact/queue/id, profile scoping, evaluation-only diagnostics | `service_boundary.rs`, `evaluation_boundary.rs`, simulation retention/concurrency tests | Historical marks remain human judgment |
| AI / agent workflow | prompts, code, dependencies, tool access | Agent/data attacker: secret leakage, invented package, over-permission | AI transparency logs, no secrets in prompts, dependency approval, scoped worktree, human review, independent tests | AGENTS policy, governance checks, review record | AI output still requires human review/oral defense |

## 2. Abuse cases and security acceptance criteria

Every feature plan/requirement states abuse cases alongside the happy path:
wrong user, revoked session, replayed link/code, malformed/oversized upload,
missing secret, untrusted dependency, failed audit/backup, and unauthorized
admin/owner operation. Acceptance criteria include at least one denied-path
test where a boundary exists and a recorded reason where it does not.

## 3. OWASP Top 10:2025 / ASVS mapping

| OWASP/ASVS theme | Control / evidence | Residual / owner |
|---|---|---|
| A01 access control / V4 | Central profile ownership gate; exhaustive per-route class table (`authz_matrix.rs`); cross-user matrix all profile routes/methods | Internal services trust overlay; security reviewer |
| A02 misconfiguration / V14 | `QR_INTERNAL_ONLY`, host/origin gate, security headers, deploy/release checks, no default secrets | Operator configuration; release owner |
| A03 supply chain / V12 | Lockfiles, pinned actions/images, SBOM/CVE gate, dependency approval, secret scan | Unsigned image; release owner |
| A04 cryptography / V6 | TLS internal/external, SHA-256 digests, high-entropy tokens, peppered short-code hash, key-management contract | No password KDF needed; host compromise; security reviewer |
| A05 injection / V5 | Typed parsing, identifier grammar, parameterized SQL, HTML escaping; regression tests | Operator-authored valid data can still be unsound |
| A06 insecure design / V1 | Threat model, abuse cases, ADR/plan review, complete-mediation gate | Human review required |
| A07 authentication / V2 | Passwordless single-use code/link, session/token revocation/rotation, rate limits, auth protocol model | No second factor; D6 deferred; human owner |
| A08 integrity / V8 | Manifest verification, immutable evidence rows, audit-event evidence; hash-chain migration deferred (D5) | Tamper-evident audit trail gap; human owner |
| A09 logging/monitoring / V7 | Structured logs/request ids, redaction, audit-event map, operator alerts | No automated IDS; security reviewer |
| A10 error handling / V7 | Stable codes, bounded failures, no secret in response, temp cleanup | None beyond host trust |

## 4. Ten security principles check

Economy of mechanism (small routes/parsers); fail-safe default (deny by default,
`QR_INTERNAL_ONLY`); complete mediation (gateway ownership gate + exhaustive
route matrix); open design (documented, no obscurity); separation of privilege
(gateway/worker/data roles); least privilege (per-service DB roles, mode-600
files, no root); layering (network, auth, input, storage, release);
psychological acceptability (single command, clear errors); isolation
(profiles, services, schemas); modularity (cohesive service boundaries).

## 5. Review and residual-risk record

Security and Privacy Reviewer reviews changes that add a port, token/CA,
multi-tenancy, secret storage, or data leaving the network. Residual risk is
owned by the human release owner: passkeys/TOTP (D6), hash-chained audit storage
(D5; current event coverage in `security-audit-events.md`), service-to-service
HTTP authentication, and hardware-backed key storage remain tracked decisions,
not silent claims.
