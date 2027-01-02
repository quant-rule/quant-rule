# Key Management and Credential Storage

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`security.md`](security.md), [`threat-model.md`](threat-model.md), [`security-audit-events.md`](security-audit-events.md)
- Claim type: Behaviour Claim

QuantRule issues opaque random credentials and one-time email codes; it does
not store user passwords. This contract records what is hashed, where the
secret material lives, and which tests enforce the boundary.

## 1. Credential storage contract

| Credential | Generation | At rest | Verification | Rotation/revocation |
|---|---|---|---|---|
| Email link token | 256-bit random URL-safe | SHA-256 hash (`link_hash`) with unique index; single-use and expiry columns | constant hash lookup, expiry and consumption checks | expiry; consumed link is terminal |
| Short email code | 8 chars from 32-symbol alphabet | SHA-256 of `pepper || 0x1f || normalized_code`; never plaintext | normalized code hash comparison with per-token five-attempt cap (`MAX_LOGIN_ATTEMPTS = 5`) | expiry; fifth wrong attempt consumes/expires |
| Session/agent token | 256-bit random (`qrs_`/`qra_` prefix) | SHA-256 hash (`token_hash`); raw token only in cookie/client file | opaque lookup; expiry, `revoked_at`, `last_used_at` | logout/revoke route or rotation overlap; revocation is terminal |
| Code pepper | operator-generated secret file | mode 600 under `/run/secrets`; never in database/log | read at startup into memory | rotate with deployment; old codes expire |
| Service/shared bearer token | `tools/token.sh` 256-bit | mode 600 file mounted at `/run/secrets/bearer_token` | constant-time comparison in gateway middleware | SIGHUP reload with short two-replica overlap |

There is no password database, so no password KDF/salt/iteration schedule is
claimed. Tokens have full entropy and are hashed with SHA-256 for lookup
privacy; short codes are low entropy and therefore require the separate
server-side pepper plus bounded attempts/rate limits. A future password or
passkey flow (D6 deferred) must specify a memory-hard KDF and parameters before
implementation.

## 2. Storage and file safety

- Secret files are mode 600 inside mode-700 directories; runtime rejects
  group/other-readable secret files (`crates/quantrule-runtime/src/config/secret.rs`
  and `config/tests.rs`).
- Private temporary files use exclusive creation and refuse pre-created
  symlinks (`crates/quantrule-runtime/src/temp.rs`).
- Sessions/tokens are written by the shell under `QUANTRULE_HOME` mode 600 on
  Unix; a corrupt session file never overrides an explicit token.
- Logs and responses redact URL credentials, bearer values, and password
  markers (`crates/quantrule-runtime/src/logging.rs`); no raw token, code, or
  email address is logged by the gateway request log.
- Keys, PKI material, and secrets are Git-ignored and checked by
  `private-keys` governance; `tools/secrets.sh` writes generated files at mode
  600.

## 3. Legacy-key-store lessons (JKS case)

- Do not use legacy weak password hashes or password-derived encryption with
  static salts; QuantRule has no password hashing path to migrate.
- Do not deserialize untrusted serialized object graphs as a credential store;
  the gateway reads typed JSON/typed rows and never imports Java/JKS tooling.
- Bound parameter abuse: PBKDF/KDF parameters, retry counters, and token sizes
  are fixed or checked; requests cannot choose iteration counts or hash costs.
- Keep key parsing and unlocking in a typed, bounded Rust path; no external
  key-store interpreter enters the image or gate.

## 4. Evidence tests

`crates/quantrule-gateway/src/auth/token.rs` proves stability, pepper
dependence, and no raw secret in hash; `account_cases/{limits,sessions,tokens}.rs`
and `auth_rotation.rs` cover single-use, expiry, replay, rate limits,
revocation/rotation; `runtime/src/logging.rs`, `config/tests.rs`, and `temp.rs`
cover redaction, mode 600, and symlink/atomic safety; `security_audit_events.md`
maps the persisted event evidence and the deferred hash-chain residual risk.
