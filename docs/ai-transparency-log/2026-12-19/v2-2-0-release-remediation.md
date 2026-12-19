# v2.2.0 Release Remediation — AI Transparency Log

- Date: 2026-12-19 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash)
- Work item: `chore/v2-2-0-release-remediation`
- Plan: [`docs/execution-plans/2026-12-19/v2-2-0-release-remediation.md`](../../execution-plans/2026-12-19/v2-2-0-release-remediation.md)

## Intent and boundary

The agent is implementing the remediation findings approved by the human instruction
`aprove proceed` and preparing the `v2.2.0` release records. Boundary: no production
migration, no claim/baseline acceptance, no confirmation partition access, and no
change to frozen `model:price-core@2026-12-13` / `MODEL-2026-12-15-01`.

## Verification and evidence

- `cargo test -p quantrule-model --test edge_cases --test per_row_extended_indicators`: 9 + 67 passed; includes the new mixed zero-volume/zero-range `price_impact_proxy` regression.
- `cargo test -p quantrule-app artifact::model_bundle::domain_tests --lib`: 11 passed, including the close-convention provenance test.
- `cargo test -p quantrule-app model_orchestration::tests --lib`: 6 passed, including the real 15-model identity orchestration test.
- `cargo test -p quantrule-governance --lib verification::tests::the_builder_reproduces_the_committed_artifacts`: passed after adding the edge test to the verification evidence map and regenerating `verification.json`.
- `cargo test -p quantrule-model-service --test model`: 8 passed after updating the version-string oracle hash to `sha256:f28ee6f0…`.
- `qr-governance check --all`: `governance check ok`.
- `tools/gate.sh`: gate passed full with worktree-local target (fmt, clippy, workspace tests, rustdoc, 335 web tests).

## Post-release note

PR #1742 merged at `ab99dc4b` and tag `v2.2.0` was pushed, but release workflow
run `50442057754` failed the strict CVE gate on false Debian package
attributions (`perl-base`/`libsqlite3-0`); the immutable tag is retained and
withdrawn, and superseding release `v2.2.1` closed the gate without weakening
it (see `v2-2-1-release-cve-gate.md`).

## Learning

The read-only re-review found real code/contract defects and stale living-document
statements that the prior closure audit did not catch. The first full gate exposed
that `docs/registry/verification.json` is a generated artifact: the new edge test was
added to the governance builder's evidence map and the manifest was regenerated
rather than hand-edited. The model-service regression oracle moved only because the
package version string is part of the object key/payload.
