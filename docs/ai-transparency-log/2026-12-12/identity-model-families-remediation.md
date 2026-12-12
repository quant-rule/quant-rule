# AI Transparency Log — Identity and Model Families Remediation

- Date: 2026-12-12 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Plan: `docs/execution-plans/2026-12-12/identity-model-families-remediation.md`
- Claim type: Behaviour Claim

## Intent and boundary

The human approved a full remediation of the identity and model-families work
after a read-only assessment found residual contract, test, and record gaps. The
scope is the approved remediation plan: model bundle identity, context-event
filter enforcement, missing evidence, current documentation, purge history, and
plan closure. No new model family, strategy claim, dependency, history rewrite,
release, or deployment is in scope.

## Verification and evidence

Verification is recorded in the plan's table and the final report. The
implementation must not claim a check passed unless the command was actually
executed and its output observed. The original plan remains the acceptance
contract; this log records the remediation work, not a new edge claim.

Observed in this session:

- `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings`
  passed.
- `cargo test --workspace` passed, including the new property, edge, and
  family-event golden tests.
- `cargo doc --workspace --no-deps` passed without warnings.
- `tools/gate.sh` printed `gate passed: full`.
- `qr-governance check --all` printed `governance check ok`.
- The two-run composed digest was not run: the running Compose stack belongs to
  the main worktree and serves the pre-change image. The plan records this row
  as `Blocked`, not `Pass`.

## Learning

The earlier assessment showed that passing targeted tests and governance
checkers is not enough when a verifier uses a hand-built fake that differs from
the real service contract. The remediation adds a real model-service identity
test and a v5 consumer test so the mismatch cannot return silently.
