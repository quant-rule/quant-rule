# Security and Privacy Review — Whole-Project Audit Remediation

- Date: 2026-12-24 (UTC)
- Tool: OpenCode agent, sequential Security and Privacy Reviewer pass (not an independent agent or human reviewer)
- Audit: [whole-project-audit.md](../../audits/2026-12-24/whole-project-audit.md)
- Plan: [whole-project-audit-2026-12-24.md](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md)
- Implementation tree: `fix/whole-project-audit-remediation` working tree (uncommitted)
- Boundary: read-only review of the security-sensitive working-tree changes; no secrets were printed or committed.

## Reviewed controls and evidence

| Finding | Control reviewed | Evidence observed |
|---|---|---|
| AUD-17 | Gateway Host allowlist and same-origin check for non-GET mutations; loopback/IP literals/configured public origin/explicit allowlist only | `server/routes.rs` tests `local_and_ip_literal_hosts_are_allowed_but_rebinding_names_are_not`, `a_cross_site_origin_does_not_match_the_host`; full gate passed |
| AUD-18 | Open-mode public bind guard now requires explicit `QR_CONTAINER_PUBLISHED_BIND=1` and an unspecified container bind for a loopback override | `config.rs` test `a_public_bind_override_requires_the_container_shape`; full gate passed |
| AUD-19 | Login/verification limits check identifier policy before the shared bucket; verification uses per-email/per-token keys plus a 100× replica-global backstop | `auth/routes.rs`; gateway auth tests and full gate passed |
| AUD-21 | Identifier inputs validated/percent-encoded as path segments; client errors use stable `public_message()` without transport URLs or upstream bodies; readiness details sanitized | `quantrule-runtime/src/client.rs`, gateway `http.rs`/`probe.rs`/`notify.rs`/email routes; path-segment tests and full gate passed |
| AUD-31 | Mail directories tightened to 0700 and files created 0600 with chmod errors propagated; readiness probes cached/coalesced for 1s; Unix secret files reject permissive mode; secret paths validated | `auth/mailer.rs` tests including preexisting permissive directory and directory failure; `config/tests.rs` world-readable secret refusal; `server/probe.rs`; full gate passed |
| AUD-08 | URL userinfo percent-decoded before validation, bootstrap, and RabbitMQ role/vhost setup; malformed escapes rejected; control characters after decode rejected | `validate/secrets.rs` tests, `render/jobs.rs` test `cluster_bootstrap_percent_decodes_role_passwords_without_embedding_them`, shell decoder in `tools/stateful.sh`/`dr/scratch.sh`; full gate passed |
| AUD-09 | v3 `data` mounts the repository config tree as the read-only external config `quantrule_config_bundle` (`/run/quantrule/config-bundle.tar`); the root entrypoint verifies the file, rejects a missing/relative-root bundle, and unpacks it to `/srv/config` before dropping privileges | `render/swarm.rs` test `the_data_service_mounts_the_repository_config_bundle` and deterministic ustar test; `render/bootstrap.rs` creates the config; `entrypoint` extraction and missing-bundle failure tests; render/bootstrap golden fixtures updated; deployment docs corrected |

## Live readiness probe

On the rebuilt isolated stack with `data` stopped, `/health` returned HTTP 200
(only postgres healthy), `/ready` returned HTTP 503 with `state: down` naming
`data`, `model`, `evidence`, and `strategy`, and `quantrule health` rendered the
degraded report from `/ready` with `workers: 1`. The stack was stopped after
the probe.

## Residual risks and limitations

- No external penetration test, multi-host/v3 lab, or production deployment was
  executed. The v3 config bundle is covered by render fixtures, bootstrap tests,
  and entrypoint extraction tests, not by a live Swarm deploy; the config archive
  is built from the trusted repository tree and rejects symlinks.
- The Host allowlist accepts any IP literal because loopback/IP-literal access
  is part of the local contract; open mode still depends on the separate bind
  guard (AUD-18) to refuse non-loopback binding.
- Sequential AI review only; not an independent security attestation or a
  replacement for human acceptance.
