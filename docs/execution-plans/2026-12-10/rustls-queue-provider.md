# Rustls Queue Provider — 2026-12-10

- Status: In Review; PR #1605 open; all required checks green
- Date: 2026-12-10
- Baseline: `9a18992a` (`main`)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 3 (defect remediation)
- Claim type: Behaviour Claim
- Issue: none; the work item uses the slug `rustls-queue-provider`
- PR: [#1605](https://github.com/quant-rule/quant-rule/pull/1605)
- Branch / worktree: `fix/rustls-queue-provider` in `../quant-rule--rustls-queue-provider`
- AI log: [`docs/ai-transparency-log/2026-12-10/rustls-queue-provider.md`](../../ai-transparency-log/2026-12-10/rustls-queue-provider.md)

## 1. Intent

A fresh local image build starts the `evidence` service, and its queue I/O task
panics:

```text
Could not automatically determine the process-level CryptoProvider from Rustls crate features.
```

The release image predates the queue-TLS hardening and works. The current tree
does not. A local `make up` therefore replaces a healthy stack with a broken
one. The intended outcome is a fresh image whose queue TLS path selects a rustls
provider and whose services stay healthy.

## 2. Current state

- `crates/quantrule-runtime/Cargo.toml` adds
  `amq-protocol-tcp = { version = "=10.7.0", default-features = false, features = ["rustls-common", "tokio"] }`.
- `rustls-common` enables the TLS transport but not a provider feature.
- `sqlx` enables `rustls/ring`; `aws-smithy-http-client` enables
  `rustls/aws_lc_rs`. Both providers are compiled.
- `rustls-connector`'s `crypto_provider()` installs a default only when its own
  `rustls--ring` or `rustls--aws_lc_rs` feature is enabled. With neither, it
  falls back to `ClientConfig::builder()`, which panics when both providers are
  compiled and no process default exists.
- The queue adapter test installs ring explicitly, so the test path masks the
  production gap.

## 3. Scope

Included:

- Enable `rustls--ring` on `amq-protocol-tcp`, which enables
  `tcp-stream/rustls--ring` and `rustls-connector/rustls--ring`.
- Add a regression test or a verified image start that proves the provider is
  installed without the test-only `install_default` call.
- `CHANGELOG.md` entry, execution plan, and AI log.

Deliberately excluded:

- Adding `rustls` as a direct dependency or installing a provider in service
  `main` functions.
- Changing the S3 adapter's explicit `CryptoMode::AwsLc`.
- Changing the database TLS provider, the queue protocol, or any model behavior.
- Rebuilding the release image or creating a release.

## 4. Assumptions and uncertainty

- The `rustls--ring` feature exists in `amq-protocol-tcp` 10.7.0 and maps to
  `tcp-stream/rustls--ring`; the local registry source confirms it.
- Enabling the feature does not change `Cargo.lock` dependencies; it changes the
  feature set only.
- The S3 path keeps its explicit aws-lc provider, so the process default ring
  provider does not change object-store TLS.
- A fresh image build is the end-to-end proof; the unit tests alone install a
  provider and cannot prove the production path.

## 5. Decisions

| ID | Decision | Options | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Provider selection | A `rustls--ring` feature; B direct `rustls` dependency and `install_default`; C change the S3 provider | A | Human approved the hotfix |
| D2 | Verification | A full gate plus a fresh image start; B unit tests only | A | Human approved the hotfix |
| D3 | Blast radius | Ring for the queue path; aws-lc stays explicit for S3 | A | Human approved the hotfix |

## 6. Work breakdown

1. Add `rustls--ring` to the `amq-protocol-tcp` features.
2. Run the runtime queue/TLS tests and the full gate.
3. Build `quantrule-server:local` from this worktree.
4. Start the stack from the main checkout with that image and the main
   secrets/PKI; check `/health`, `/version`, and `make verify`.
5. Record the evidence, update the changelog, and commit.

## 7. Acceptance criteria

- The `rustls--ring` feature is the only manifest change.
- `cargo test -p quantrule-runtime` passes.
- `tools/gate.sh` passes.
- The fresh image starts every service, including `evidence`, without the
  CryptoProvider panic.
- `/health` is healthy and `make verify` prints one canonical digest.
- The S3 adapter still builds with its explicit aws-lc provider.

## Verification table

Every row is the reviewer's checklist. `Observed`, `Reviewer`, and `Date` record
the actual command result; the plan is not `Verified` until every row is `Pass`
or the human records an accepted exception.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Manifest | Only the provider feature changes | `git diff -- crates/quantrule-runtime/Cargo.toml` | One added feature | `rustls--ring` added to `amq-protocol-tcp`; `Cargo.lock` unchanged | Pass | AI implementation | 2026-12-10 | No new crate |
| V2 | Runtime tests | Queue and TLS tests pass | `cargo test -p quantrule-runtime` | Pass | 171 library tests and 35 integration tests passed; 2 ignored for disposable Postgres/RabbitMQ | Pass | AI implementation | 2026-12-10 | The test still installs ring explicitly |
| V3 | Full gate | The workspace gate passes | `tools/gate.sh` | `gate passed: full` | `gate passed: full`; fmt, clippy, workspace tests, rustdoc, and `check --all` passed | Pass | AI implementation | 2026-12-10 | Manifest is a shared path |
| V4 | Fresh image | A rebuilt image starts `evidence` | `docker compose build`; start from main | `evidence` healthy | All ten services healthy, including `evidence`; no CryptoProvider panic | Pass | AI implementation | 2026-12-10 | Image `sha256:82514515…` |
| V5 | Health | The running stack reports healthy | `/health`, `/version`, `make ps` | Healthy, product 1.9.7 | `state: healthy`; product `1.9.7`; every service healthy | Pass | AI implementation | 2026-12-10 | Fresh image digest recorded |
| V6 | End-to-end | Two equivalent runs print one digest | `make verify` | One canonical digest | `canonical digest sha256:8eabb2f69e7c2fe1e7238f58ced2a3df49077f021c2a3ab646138c522c17d075`; 13 artifacts per run | Pass | AI implementation | 2026-12-10 | Both equivalent runs match |

Limitations: the fresh image start is a local Docker verification, not a release
or multi-host test. The S3 explicit provider is compiled but not exercised
against a live bucket in this change. The canonical digest differs from the
pre-hotfix release-image digest because the rebuilt image includes the current
`main` audit changes; the two equivalent runs in this image match each other.

## 9. Risks and recovery

- The process default becomes ring; the S3 client sets aws-lc explicitly, so it
  is unaffected. The queue and sqlx paths both use ring.
- A feature unification surprise could still leave no provider; the fresh image
  start is the guard.
- Rollback is the manifest revert; no data or schema changes.
- The running release-image stack is the fallback if the fresh image fails.

## 10. Stop conditions

- The feature is not available in the pinned `amq-protocol-tcp`.
- The change requires a new dependency, a service `main` change, or a provider
  refactor.
- The fresh image fails for a reason other than the provider selection.
- The human withdraws the hotfix.
