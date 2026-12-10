# AI Transparency Log — Worktree Stack Guard — 2026-12-10

- Date: 2026-12-10 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1017)
- Work item: worktree stack guard
- Execution plan: [`docs/execution-plans/2026-12-10/worktree-stack-guard.md`](../../execution-plans/2026-12-10/worktree-stack-guard.md)
- Baseline: `9a18992a` (`main`)

## Intent and boundary

The human asked how to repair a stack whose containers were created from a
removed worktree and how to prevent a recurrence. The agent diagnosed the bind
mount and cleanup-gate gap, proposed P0–P4, and the human approved P0 + P1 + P2.
The work is limited to the stack repair, the container-aware worktree check, the
linked-worktree start guard, tests, and documentation. P3/P4 and the separate
Rustls provider regression are outside this boundary.

## Work performed

- Read-only inspection of `docker ps -a`, `docker inspect`, `qr-governance
  worktree`, `compose.yaml`, `Makefile`, and the relevant docs.
- P0 repair: the stale containers were already absent when the repair began;
  the agent started the stack with the last known-good v1.9.7 image because a
  fresh `make up` rebuilt `quantrule-server:local` and the `evidence` service
  panicked in the Rustls provider selection.
- Implemented the container probe, the blocker integration, the tests, and the
  linked-worktree `stack-check` target.
- Wrote the execution plan and this log.

## Verification and evidence

- `make verify` against the repaired stack printed
  `canonical digest sha256:7b52e4c91c12fac8a80c08bc7aa2ed89fc9de74ce02ed2ddcda62c2baafa45cd`.
- `/health` reported `state: healthy`; `/version` reported product `1.9.7`.
- `cargo test -p quantrule-governance`: 222 library tests, 4 composed-tier
  tests, 6 gate tests, 5 history tests, 16 release-workflow tests, 3 soak tests,
  and the 2 new `worktree_stack` CLI tests passed.
- `tools/gate.sh` passed: formatting, clippy, the full workspace test suite,
  rustdoc, and `qr-governance check --all`.
- Real-Docker replay: a created container with a bind mount into
  `/tmp/opencode/qr-guard-replay` was reported as
  `mount:/tmp/opencode/qr-guard-replay` with `status: blocker` and exit 2; after
  `docker rm`, the same check returned `status: clean`, `docker.status: clear`,
  and exit 0.
- `make stack-check` in this linked worktree exited 2; with
  `ALLOW_WORKTREE_STACK=1` it exited 0.
- Opened [#1606](https://github.com/quant-rule/quant-rule/pull/1606); every
  required check passed.
- The fresh `make up` failure is real and reproducible: `evidence` panicked with
  `Could not automatically determine the process-level CryptoProvider from
  Rustls crate features`. It is reported as a separate finding, not fixed here.

## Learning

- The prior cleanup guard covered ignored files but not Docker state; a worktree
  check must consider both the Git tree and the local container runtime.
- Docker recreates a missing bind source as an empty directory, so a missing
  config file can surface as "source is a directory, destination is a file".
- The `make up` image build exposed a latent Rustls provider regression that the
  release image did not have; the repair used the release image to avoid mixing
  an unrelated fix into this change. The `amq-protocol-tcp` dependency was added
  with `rustls-common` but no provider feature, so `rustls-connector` falls into
  the `ClientConfig::builder()` path and panics when both ring and aws-lc are
  compiled. Enabling `rustls--ring` on `amq-protocol-tcp` lets the connector
  install the process default; this is a one-line feature fix that needs a
  separate dependency/feature approval.
- The agent's earlier `docker compose --dry-run down` did not harm the volumes,
  and the stack was already down when the repair started. Volumes were verified
  present before startup.
