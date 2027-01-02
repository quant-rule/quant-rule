# QuantRule Living Threat Model

- Status: Current
- Part of: [`README.md`](README.md), [`security.md`](security.md)
- Claim type: Behaviour Claim

This is the living threat model behind `docs/architecture/security.md`. Every
boundary and data flow on the architecture diagram has an asset, threat,
control/response, verifying test, residual risk and owner. Abuse cases live
beside requirements; the security review gate is triggered by the conditions in
`security.md` §9.

## 1. Assets and trust boundaries

| Zone / flow | Assets | Threat | Control / response | Evidence / test | Residual / owner |
|---|---|---|---|---|---|
| Public gateway port | sessions, tokens, API | unauthenticated, internet exposure, request flood | loopback local bind; accounts+HTTPS or private network/token gate; bearer seam; host/origin gate; body/deadline limits | `gateway.rs`, `auth_conformance`, `auth_rotation`, `proxy.rs`, `session_usage.rs`; operator config | no public CA/hosted production; release owner |
| Gateway → internal services | service surface, profile ownership | direct internal access, cross-profile read, header smuggling | only gateway publishes port; `QR_INTERNAL_ONLY`; allowlisted headers/routes; ownership before proxy; schema boundary | `service_boundary.rs`, `accounts.rs`, `profile_conformance.rs`, `policy` | internal network trusted; low service auth residual |
| Client → gateway input | datasets, configs, identifiers | path traversal, malformed CSV/JSON, injection, oversized upload | identifier grammar, schema/cross-config validation, streamed upload cap, stable codes, no path interpolation | data/config/config_guard tests; `proxy.rs` | semantically bad but valid input remains operator risk |
| Gateway → user/profile | accounts, sessions, profiles | impersonation, session fixation, replay, privilege escalation | single-use time-limited code/link, hashed/peppered code, HttpOnly session, revocation, ownership central gate | `account_cases/{limits,sessions,tokens}.rs`, `auth_conformance.rs`, `authz_matrix.rs` | email possession is sole factor; passkeys/TOTP deferred |
| Secrets / PKI / backups | password files, CA keys, SMTP/db credentials | leakage in repo/env/log/prompt, symlink overwrite, backup theft | secret files mode 600 under `/run/secrets`, PKI gitignored, redaction, atomic exclusive writes, private key checks, offline backup guidance | `private-keys` checker, `tools/secrets.sh`/`token.sh`, `runtime` log tests, `backup` tests | host compromise reads mounted secrets; operator owns host |
| Internal stores | DB rows, object bytes, queue metadata | network sniffing, impersonation, cross-schema access | internal TLS/private CA, per-service DB roles, TLS-only AMQP, MinIO policy, schema boundary | deploy/stateful/observability checks; `service_boundary.rs` | v2 shares store credential scope; host trusted; residual documented |
| Evidence / artifacts | run records, provenance, canonical digest | tampering, partial publish, lost artifact | content-addressed exchange, manifest re-verification, immutable runs, append-only records, backup/PITR | evidence/app tests, backup/restore drill, canonical digest tests | no hosted production; restore data-loss window recorded |
| Control plane / retries | queue messages, outbox | duplicate/lost work, stale lease, dead letter replay | outbox in transaction, stable run id, lease/term fence, bounded retries/DLQ, idempotent recompute, no replay | queue/outbox/lease tests; failure matrix in `control-plane.md` | SMTP duplicate bounded by email log; accepted residual |
| Supply chain / release | image, actions, lockfiles, SBOM/CVE assets | poisoned dependency, mutable action, CVE | lockfiles, pinned actions/images, Cargo audit/Grype gate, SBOM/CVE hashes, no-Python guard | release workflow checks, `release_audit`, `test_release_contract.sh` | unsigned image by ADR-PC-001; human accepts residual |
| Research / simulation plane | hindsight marks, research records | leakage into signal path, cross-profile data | separate service, boundary guard, no run artifact/queue/id, profile scoping | `service_boundary.rs`, simulation retention/concurrency tests | historical marks remain human judgment |
| AI / agent workflow | prompts, code, dependencies, tool access | secret/data leakage, invented package, over-permission | AI transparency logs, no secrets in prompts, dependency approval, scoped worktree, human review, independent tests | AGENTS policy, governance checks, review record | AI output still requires human review/oral defense |

## 2. Abuse cases and security acceptance criteria

Every feature plan states its abuse cases alongside the happy path: wrong user,
revoked session, replayed link/code, malformed/oversized upload, missing secret,
untrusted dependency, failed audit/backup, and unauthorized admin operation.
Acceptance criteria must include at least one denied-path test where a boundary
exists and a recorded reason where it does not.

## 3. OWASP Top 10:2025 / ASVS mapping

| OWASP theme | QuantRule evidence / gap |
|---|---|
| A01 access control | central profile ownership, `authz_matrix.rs` route classification; exhaustive route families remains an explicit test obligation |
| A02 misconfiguration | `QR_INTERNAL_ONLY`, host/origin gate, security headers, release/deploy checks, no default secrets |
| A03 supply chain | lockfiles, pinned actions/images, SBOM/CVE gate, dependency approval, release evidence |
| A04 cryptography | TLS internal/external contract, SHA-256 digests, salted/peppered code hash, no weak legacy keystore patterns |
| A05 injection | Rust typed parsing, identifier grammar, parameterized SQL, HTML escaping; regression tests in data/config/gateway tests |
| A06 insecure design | this threat model, four-question review, ADR/plan review, complete-mediation gate |
| A07 authentication | passwordless single-use code/link, session/token revocation, rate limiting, auth protocol model; no second factor (tracked residual) |
| A08 integrity | signed-unsigned boundary, manifest verification, audit trail, immutable run/evidence records; hard hash chain migration deferred |
| A09 logging gaps | structured logs/request ids/audit rows; log redaction; monitoring/alert ownership |
| A10 error handling | stable error codes, bounded failures, no secret in response, cleanup temp/spool files |

## 4. Ten security principles check

Economy of mechanism (small routes/parsers); fail-safe default (deny by default,
`QR_INTERNAL_ONLY`); complete mediation (gateway ownership gate + route matrix);
open design (documented, no obscurity); separation of privilege (gateway/worker/
data roles); least privilege (per-service DB roles, mode-600 files, no root);
layering (network, auth, input, storage, release); psychological acceptability
(single command, clear errors); isolation (profiles, services, schemas); and
modularity (cohesive service boundaries).

## 5. Review and residual-risk record

Security and Privacy Reviewer reviews changes that add a port, token/CA,
multi-tenancy, secret storage, or data leaving the network. Residual risk is
owned by the human release owner; passkeys/TOTP, hash-chained audit storage,
service-to-service HTTP authentication, and hardware-backed key storage remain
tracked decisions, not silent claims.
