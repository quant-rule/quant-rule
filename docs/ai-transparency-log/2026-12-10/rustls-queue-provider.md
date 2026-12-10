# AI Transparency Log — Rustls Queue Provider — 2026-12-10

- Date: 2026-12-10 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1017)
- Work item: Rustls queue provider hotfix
- Execution plan: [`docs/execution-plans/2026-12-10/rustls-queue-provider.md`](../../execution-plans/2026-12-10/rustls-queue-provider.md)
- Baseline: `9a18992a` (`main`)

## Intent and boundary

A fresh `make up` built `quantrule-server:local` and the `evidence` service
panicked while creating its TLS queue connection. The human approved a separate
hotfix after the worktree-stack guard. The boundary is the rustls provider
selection for the queue path: one feature on `amq-protocol-tcp`, the full gate,
a fresh image start, and the supporting record. The S3 provider, the database
provider, the queue protocol, and every model/strategy behavior stay unchanged.

## Work performed

- Traced the panic to `rustls-connector`'s `crypto_provider()` fallback: with
  `rustls-common` but no provider feature on `amq-protocol-tcp`, it calls
  `ClientConfig::builder()`, which panics when ring and aws-lc are both compiled.
- Confirmed the `rustls--ring` feature exists on the pinned
  `amq-protocol-tcp 10.7.0` and maps to `tcp-stream/rustls--ring` and
  `rustls-connector/rustls--ring`.
- Added the feature to `crates/quantrule-runtime/Cargo.toml`.
- Ran the runtime tests, the full gate, built the image, started the stack from
  the main checkout with the fresh image, and verified health and run parity.
- Wrote the execution plan and this log; committed the change and opened
  [#1605](https://github.com/quant-rule/quant-rule/pull/1605), where every
  required check passed.

## Verification and evidence

- `cargo test -p quantrule-runtime`: 171 library tests and 35 integration tests
  passed; 2 tests were ignored because they need a disposable Postgres or
  RabbitMQ.
- `tools/gate.sh`: `gate passed: full` (formatting, clippy, workspace tests,
  rustdoc, and `check --all`).
- Fresh image build from this worktree: `quantrule-server:local` at
  `sha256:82514515af5e8211ec8dbf18e3b9ad34eccd82c7b82711fe3693906b7ef7bfc8`.
- Stack start from the main checkout with the fresh image: all ten services
  healthy, including `evidence`; no CryptoProvider panic.
- `/health` reported `state: healthy`; `/version` reported product `1.9.7` and
  the fresh image digest.
- `make verify` printed
  `canonical digest sha256:8eabb2f69e7c2fe1e7238f58ced2a3df49077f021c2a3ab646138c522c17d075`
  with 13 artifacts per equivalent run. The digest differs from the pre-hotfix
  release-image digest because the rebuilt image includes the current `main`
  audit changes, not because of the provider feature.

## Learning

- The unit test already installed ring, so it could not catch the production
  provider gap. The end-to-end fresh-image start is the real regression guard.
- `rustls-connector` installs the process default only when its own provider
  feature is enabled; `rustls-common` is not enough.
- The S3 adapter names `CryptoMode::AwsLc` explicitly, so selecting ring as the
  process default does not silently change object-store TLS.
