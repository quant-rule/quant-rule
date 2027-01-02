# Data Inventory, PII, Lineage, and Retention

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`data-authority.md`](data-authority.md), [`history-retention.md`](history-retention.md), [`security.md`](security.md), [`schema-evolution.md`](schema-evolution.md)
- Claim type: Behaviour Claim

This map names the data QuantRule handles, where it lives, its lineage, whether
it carries PII, and its retention/erasure owner. It complements the authority
and cache contract in [`data-authority.md`](data-authority.md).

## 1. Inventory and retention map

| Data | Authority / storage | Lineage / copies | PII? | Retention / erasure | Evidence tests |
|---|---|---|---|---|---|
| User account email, normalized email, status | Gateway `gateway.users` | Backups; session response carries email only to owner | Yes | Never-verified accounts 30 days; active account persists until operator removes it under backup/retention policy — no self-service account deletion or email change exists (recorded residual); backups follow backup retention | `auth/store/tests.rs`, `auth/retention.rs`, `account_cases/*` |
| Login links/codes and requests | Gateway `login_tokens`, `login_requests` | No external copy | Email address in login request | One day past use/expiry; sweeps delete expired rows; raw credentials never stored | `store/tests.rs`, `auth/retention.rs`, `token.rs` |
| Sessions/agent tokens | Gateway `sessions` | Hashed token only | User id linkage | One day past expiry or revocation; revoke sets `revoked_at` | `account_cases/sessions.rs`, `tokens.rs`, `auth_rotation.rs` |
| Email log/preferences | Gateway `email_log`, `email_preferences` | Delivery receipts | User id + subject id | Bounded by retention sweep; unique `(user,kind,subject)` | `email_claim.rs`, `report_email.rs`, `document_email.rs` |
| Candle datasets and data versions | Data catalog + content-addressed object store | Dataset metadata, browser/CLI listing, derived ladder cache | No personal data | Archive/erase after references release; ladder cache removed or swept with tombstone | `data-service/tests/history.rs`, `ladder.rs`, `retention_objects.rs` |
| Configs, packs, signals | Data/strategy metadata + object bytes | Content hashes in provenance/lineage; no payload in lineage | No | Content-addressed; archived when unreferenced after retention window | `packs.rs`, `artifact_conformance.rs`, `history.rs` |
| Runs, stages, provenance, digests | Evidence `runs`/`stage` schemas + object store | Evidence is authority; gateway/Operations views are read models | Profile/owner id, no candle payload in lineage | Permanent evidence until archive/erasure policy; erasure writes tombstone/citation check | `evidence` run/stage tests, retention tests |
| Research records / improvement runs | Evidence `research` schema | Committed registries/baseline indexes | Profile/owner id | Append-only; decisions/baselines immutable; retention applies to blobs/tombstones | `research_*` evidence tests, `research_readiness` |
| Simulation marks/windows | Simulation schema | Client read model only | Profile/owner id | Erase/retention with tombstone; never feeds runs | simulation concurrency/retention tests |
| Operational logs/metrics | Process logs, Prometheus/Loki | Operators may export | Request id/route/status only; secrets/emails redacted | Host/operator log rotation; never evidence or signal input | `runtime/src/logging.rs` |
| Backups | pgBackRest repository + Compose archive | Encrypted off-host/offline copy | Contains account PII and market data | Operator retention; restore must verify hashes; data-loss window recorded | `tools/backup.sh`, `restore.sh`, backup tests |
| AI logs/course docs | Repository Markdown/PDF | Git history | No secrets/private data permitted | Versioned repository history; no runtime deletion | governance `private-keys`/`secret-scan`, AI policy |

## 2. Governance controls

- Profiles are user-owned scopes; every record carries `profile_id`; a user is
  the security boundary, never a tenant. Cross-profile access is refused by the
  gateway ownership gate and tested by the exhaustive route matrix.
- No service reads another service's schema; lineage stores content references,
  never payload copies. Erasure requires explicit confirmation and leaves a
  retention event/tombstone so the audit history stays explicable.
- PII is limited to account identity/contact email, email delivery logs, and
  backups; logs and responses redact secrets and request logs omit email. The
  absence of self-service account deletion/email change is an explicit residual
  risk, not an unstated erasure capability; unverified-account and row-retention
  sweeps are the tested automated retention paths.
- Retention sweeps are deterministic and fail-safe (a failed sweep leaves the
  event pending for retry); operators own backup retention and restore drills.
- A new data field or source updates this map and the authority map in the same
  change; schema compatibility follows [`schema-evolution.md`](schema-evolution.md).

## 3. Integration levels, source interfaces, and lifecycle

| Level | Interface / authority | Rule | Lifecycle link |
|---|---|---|---|
| Source | `data` service ingest adapters normalize source bytes into catalogued candles; upstream modules never read a vendor format | Source access belongs to the data service; only identifiers and content references cross the boundary | [`data-lifecycle.md`](../workflows/data-lifecycle.md) |
| Service exchange | `quantrule.internal/v1` manifests, bundles, and content-addressed references | Services exchange references, never payloads; no service reads another service's schema | [`schema-evolution.md`](schema-evolution.md), [`migrations.md`](migrations.md) |
| Client exchange | `quantrule.api/v1` through the gateway | Both clients render the same contract; additive versions and parity checks apply | [`client-conformance.md`](client-conformance.md) |
| Research / simulation | Separate research-plane storage and records | No run artifact, queue message, or signal path; human marks remain judgment | [`data-lifecycle.md`](../workflows/data-lifecycle.md) |

Deprecation and dual-read: prefer expand/contract (add a new field or reader,
dual-read only during a bounded migration window, then remove the old reader);
never silently reinterpret stored data. A retired source, model event, or
command follows [`deprecation-retirement.md`](../workflows/deprecation-retirement.md)
and the data lifecycle workflow above.
