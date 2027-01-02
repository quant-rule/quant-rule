# Security Hardening and Supply-Chain Record

- Status: Current
- Part of: [`README.md`](README.md), [`security.md`](security.md), [`threat-model.md`](threat-model.md)
- Claim type: Behaviour Claim

This record applies the System Security course's defensive, monitoring,
supply-chain and trusted-system lessons to QuantRule. It states controls and
gaps without claiming a hosted production environment.

## 1. Resource exhaustion and defensive inputs

| Risk | Existing control | Regression evidence / gap |
|---|---|---|
| Slowloris / partial HTTP request | bounded request/header/body handling and gateway deadlines | gateway timeout/proxy tests; document operator limits |
| Oversized upload / config | `QR_UPLOAD_LIMIT_BYTES`, streamed spool, schema/header validation | data/config upload tests; 4 MiB bundle cap |
| Login/code/email abuse | single-use time-limited codes, hashed/peppered code, per-email/global limits | `account_cases/limits.rs`, `tokens.rs`, `sessions.rs` |
| Compute/memory pressure | model/strategy compute admission variables, queue depth/worker limits, bounded artifact readers | runtime/config/proxy tests; `/ready` probes |
| Injection / traversal / malformed input | typed parsing, identifier grammar, parameterized SQL, HTML escaping, no path from client | data/config/gateway tests; `config_guard.rs`, `proxy.rs` |
| CSRF / origin / host | host/origin gate, SameSite/HttpOnly session cookie, Origin mutation check | `gateway.rs`, `account_cases/accounts.rs` |
| Secret exposure | file secrets mode 600, redaction, no token in URL/log, private-key checker | `private-keys` checker, `runtime` log tests, shell token writer tests |

Any new route, upload, or long-running operation must add a denied/limit test
and state its resource bound.

## 2. Malware, intrusion detection and audit coverage

Auth attempts, token/session revocations and operator security actions are
recorded in the gateway's account/audit records (profile-scoped). Operational
logs carry request id/route/status and redact credentials; `/metrics` stays on
the internal network. The IDS lesson is applied as **detectable unusual
behaviour** (failed attempts/rate limits, `/ready` dependency failure, queue
dead-letter/depth, backup-age alert), not as a claim of automated intrusion
prevention. An operator owns alert review and incident response.

**Audit integrity gap (decision D5):** the existing audit rows are ordinary
database rows and operational logs are not tamper-evident. A hash-chained audit
table requires a forward-only schema migration and was deferred in this pass;
the residual risk is: a database administrator or compromised host can alter
audit rows without detection. Owner: human release owner. Next check: a future
approved migration design with append-only hash chaining and export
verification.

## 3. Supply chain and release security

- Dependencies are locked (`Cargo.lock`, Bun lockfile) and new dependencies
  require approval; actions are pinned; a slopsquatting/invented-package rule
  applies to AI-suggested dependencies.
- Release workflow pins the image/toolchain, generates SBOM from the exact
  staging digest, runs Grype + `cargo audit`, and records digest, SBOM, CVE
  report and unsigned boundary (ADR-PC-001).
- The CVE allowlist is reviewable; an allowlist entry must name package,
  version, severity, reason, owner/expiry; release notes record the scan counts.
- Supply-chain incident response: contain/replace the artifact, publish a new
  tag/note (never move a tag), record the postmortem, and add a regression test
  or checklist item. The xz-utils lesson is to treat dependencies as shipped
  code and inspect maintainer/build changes, not only CVE feeds.

## 4. Host/container hardening checklist

- Run the application image as non-root (UID 65532), minimal runtime packages,
  no Python/Bun runtime in the image; secret files mounted mode 600; PKI and
  keys excluded from Git.
- Bind internal HTTP/stores to private networks or loopback; keep
  `QR_INTERNAL_ONLY=1`; never publish metrics/DB/queue/object-store ports.
- Enable TLS for Postgres/MinIO/RabbitMQ and ingress/VPN; rotate secrets
  deliberately; keep offline/isolated backup copies; verify restore hashes.
- Patch cadence: review CVEs and rebuild on a schedule; keep the last verified
  image digest for rollback; practice restore before relying on backup.
- **Trusted-computing boundary:** TPM/TEE/secure-boot/measured-boot and
  hardware-backed key stores are optional future hardening, not a deployment
  requirement; their cost, hardware dependency and lab-only nature are not
  claimed as currently implemented.

## 5. AI/security interaction

AI-authored code and tests are untrusted until reviewed and independently
oracle-checked. Never put secrets or private data in prompts; isolate agent
permissions to the task worktree; verify package names and lockfile changes;
record AI contributions/rejections in the AI transparency log. Security changes
are reviewed by the Security/Privacy Reviewer (or a disclosed sequential
equivalent in a one-agent session), and residual risk is accepted only by the
human release owner.
