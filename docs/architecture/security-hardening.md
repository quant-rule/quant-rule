# Security Hardening and Supply-Chain Record

- Status: Current
- Part of: [`README.md`](README.md), [`security.md`](security.md), [`threat-model.md`](threat-model.md)
- Claim type: Behaviour Claim

This record applies the System Security course's defensive, monitoring,
supply-chain and trusted-system lessons to QuantRule. It states controls and
gaps without claiming a hosted production environment.

## 1. Resource exhaustion and defensive inputs

| Risk | Control | Documented limit / operator action |
|---|---|---|
| Slowloris / partial HTTP request | HTTP/1.1 header-read uses Hyper's documented upstream 30 s default (not independently timed in the fast gate); proxied request/response streaming and forwarded bodies are bounded by the route transfer deadline (`LONG_REQUEST_TIMEOUT` 15 min for uploads/computes/documents, `REQUEST_TIMEOUT` 30 s otherwise); `serve.rs` partial-header test proves non-blocking behavior; `runtime/src/client/http/tests.rs::a_stalled_body_hits_the_request_deadline` and `::a_forwarded_body_hits_the_request_deadline` prove body deadlines | Upstream header-read timeout is a documented limit; the gate proves non-blocking behavior and body-deadline enforcement, not exact inbound timeout expiry; treat an anomalous wedged listener as a host/operator incident |
| Queue backpressure | Each consumer owns its channel and a single prefetch slot (`basic_qos(1)`), so a slow handler holds at most one unacked delivery per consumer; broker queues use the quorum delivery limit and dead-letter routing; `quantrule_queue_depth` and `quantrule_workers` expose backlog/capacity | Backpressure is broker-mediated, not an unbounded in-memory queue; operator watches `/ready`, queue depth, worker count, and DLQ; fast gate checks the prefetch/delivery-limit contract statically, the opt-in RabbitMQ quorum test proves delivery-limit/DLQ topology; no hosted traffic timing claim |
| Concurrent request admission | `QR_MAX_INFLIGHT_REQUESTS` (default 256, range 1–100000) bounds concurrent gateway requests with a Tokio semaphore; excess requests return `503 service.unavailable`; `server::tests::admission_limit_returns_service_unavailable_and_recovers_when_a_permit_frees` | Operator raises the limit only with capacity review; a refused request is retried by the client after reading the stable error |
| Oversized upload / config | `QR_UPLOAD_LIMIT_BYTES` (default 512 MiB) with streamed spool; data config body cap 4 MiB; schema/header validation | Operator changes `QR_UPLOAD_LIMIT_BYTES` only with capacity review; data caps are fixed |
| Login/code/email abuse | Single-use time-limited codes; peppered code hash; per-email/global sign-in limits; per-token attempt cap; report/document email limits | Inspect `/operations`/logs, wait for window expiry, rotate pepper only via deployment |
| Compute/memory pressure | `QR_BACKTEST_CONCURRENCY`, queue depth/worker gauges, bounded artifact/document readers, retention sweeps | Watch `/ready`, `quantrule_queue_depth`, `quantrule_workers`; lower concurrency or resubmit after diagnosis |
| Injection / traversal / malformed input | Typed parsing, identifier grammar, parameterized SQL, client rendering through escaped Svelte interpolation/`textContent` (no raw `{@html}` or `innerHTML` injection), no path from client | Reject with stable code; never interpolate client text into paths/SQL; a raw-HTML escape hatch is refused by static test |
| CSRF / origin / host | Host/origin gate, SameSite/HttpOnly session cookie, Origin mutation check | Public URL must match configured origin; missing/wrong Origin is refused |
| Secret exposure | File secrets mode 600, mode-700 directories, redaction, no token in URL/log, private-key checker | Inspect logs for `<redacted>`; rotate compromised secrets; never commit |

Any new route, upload, or long-running operation adds a denied/limit test and
states its resource bound. Tests: `config_guard.rs`, `proxy.rs`
(`an_over_limit_upload_keeps_the_413_envelope`, `an_explicit_deadline_allows_a_slow_forward`,
`a_short_deadline_times_out`), `account_cases/limits.rs`, `session_usage.rs`,
runtime `logging.rs`/`config` tests, runtime `client/http/tests.rs` body-deadline
cases, gateway admission tests, `analysis_routes.rs::an_oversized_inline_artifact_is_refused_without_reading_the_blob`,
`documents.rs::sampling_keeps_ends_and_stays_bounded`, and `report_email.rs`
encoded-message-cap cases. `security_hardening.rs` statically checks the broker
prefetch/delivery-limit contract and the absence of raw HTML injection paths.
`tools/test_release_contract.sh` exercises the CVE allowlist validator with
valid, expired, missing-owner, and malformed fixtures through
`tools/release.sh allowlist-check` and the SBOM diff command; the release
workflow requires the operator to compare the prior SBOM and record dependency
changes as described in `docs/workflows/release-operations.md`.

## 2. Malware, intrusion detection and audit coverage

Auth attempts, code/link consumption, token/session revocations, email delivery
and operator security actions are recorded in gateway account rows (the exact
event-to-row map and tests are in [`security-audit-events.md`](security-audit-events.md)).
There is no dedicated tamper-evident audit table; D5 defers that migration and
records the residual risk and owner. Operational logs carry request id, method,
route and status and redact credentials; `/metrics` stays on the internal
network. Detection is **observable unusual behaviour** (failed attempts/rate
limits, `/ready` dependency failure, queue depth/DLQ, backup age), not claimed
automated intrusion prevention. An operator owns alert review and incident
response.

## 3. Supply chain and release security

- Dependencies are locked (`Cargo.lock`, Bun lockfile) and new dependencies
  require approval; actions and base images are pinned; the slopsquatting rule
  forbids accepting AI-invented package names without lockfile verification.
- Release workflow generates SPDX SBOM from the exact staging digest, runs
  Grype plus `cargo audit`, and records digest, SBOM, CVE report and the
  unsigned boundary (ADR-PC-001). `tools/release.sh sbom-diff` reports added,
  removed, and version-changed packages between two SBOMs; release notes record
  the scan counts and any dependency change.
- The CVE allowlist is validated for package, version, severity, reason, owner
  and expiry; an expired entry fails the release gate.
- Repository secret scanning is enforced by `qr-governance` (`private-keys`
  and `secret-scan` checkers) and the release/tooling checks; no external
  scanner dependency is added.
- Incident response: contain/replace the artifact, publish a new tag/note
  (never move a tag), record the postmortem, add a regression test/checklist.
  Treat dependencies as shipped code and inspect maintainer/build changes.

## 4. Host/container hardening checklist

- Run the application image as non-root **UID 10001** (verified against
  `Dockerfile`, `Dockerfile.release`, `compose.yaml`, and `operations.md`),
  minimal runtime packages, no Python/Bun/R runtime; secret files mode 600;
  PKI and keys excluded from Git.
- Bind internal HTTP/stores to private networks or loopback; keep
  `QR_INTERNAL_ONLY=1`; never publish metrics/DB/queue/object-store ports.
- Enable TLS for Postgres/MinIO/RabbitMQ and ingress/VPN; rotate secrets
  deliberately; keep offline/isolated backup copies; verify restore hashes.
- Patch cadence: review CVEs and rebuild on a schedule; keep the last verified
  image digest for rollback; practice restore before relying on backup.
- **Trusted-computing boundary:** TPM/TEE/secure-boot/measured-boot and
  hardware-backed key stores are optional future hardening, not a deployment
  requirement; no hardware dependency or production claim.

## 5. AI/security interaction

AI-authored code and tests are untrusted until reviewed and independently
oracle-checked. Never put secrets/private data in prompts; isolate agent
permissions to the task worktree; verify package names and lockfile changes;
record contributions/rejections in the AI transparency log. Security changes
are reviewed by the Security/Privacy Reviewer (or disclosed sequential
equivalent in a one-agent session); residual risk is accepted only by the
human release owner.
