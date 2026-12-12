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
- The two-run composed digest was run on the fresh stack image
  `sha256:7bdf293b1180661772601c92e11ac0899c6c6ae94d293f4e8c9c04ae44b60683`.
  Both runs produced
  `sha256:b2a814104f436762ba293a4d163b12f00a7c3652994a349806841f922ad8d343`
  over 13 artifacts and 3,875,377 bytes.

## Learning

The earlier assessment showed that passing targeted tests and governance
checkers is not enough when a verifier uses a hand-built fake that differs from
the real service contract. The remediation adds a real model-service identity
test and a v5 consumer test so the mismatch cannot return silently.
