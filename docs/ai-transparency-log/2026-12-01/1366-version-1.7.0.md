# AI Transparency Log — 1.7.0 Version and Model Oracle

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1366 (version, docs, deletion, release preparation)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)

## Intent and boundary

Bump the product to 1.7.0 across the workspace, the web package, and the client
contract; regenerate the model-object oracle for the embedded version string;
add a gate that fails on version drift. This slice does not create the release
tag, the release note, or the final changelog section; those are #1367.

## Verification and evidence

- `cargo check -p quantrule-api` compiled the workspace at 1.7.0 and updated
  `Cargo.lock`.
- `cargo test -p quantrule-model-service the_full_ladder_is_stored_and_reused`
  passes with the regenerated `BASELINE_SHA256`
  `sha256:fbc424102857e917d8c943a2d0133552ea0c55ee24e87b963e281d55bea7ba4a`;
  `BASELINE_BYTES` stays 66,022 and the object key's model-registry component
  stays `2026-11-10.2`.
- `cargo test -p quantrule-governance` — 179 unit tests plus integration tests.
- `cargo test -p quantrule-shell` — all binaries pass after updating the version
  literal in the version-render test.
- `qr-governance check --all` — `governance check ok`, including the new
  `version` checker.
- The web package was 1.5.2 and the workspace 1.6.3; both are 1.7.0 now, so the
  checker would have caught the existing drift.

## Model oracle review (sequential Quant Validator pass)

This pass was performed by the same agent, not an independent model judgment.
The source review found the model object's version field comes from the compiled
package version (`env!("CARGO_PKG_VERSION")`); no reading, event, progression,
or report calculation branches on it. The model-service oracle test asserts the
new hash, the unchanged 66,022-byte length, and the unchanged object key; the
other model-service tests pass. The verdict is metadata-only: the embedded
version string changed, and no reading, event, or report value changed. The
detailed record is in [`docs/reports/2026-12-01/v1.7.0-model-oracle.md`](../../reports/2026-12-01/v1.7.0-model-oracle.md).

## Learning, including rejected or corrected suggestions

- The pre-existing web/Cargo version drift (1.5.2 vs 1.6.3) was silent because
  no checker compared them. The new `version` checker compares Cargo, the web
  package, and the contract version; the release tag remains the H step.
- The model oracle is a version-string oracle, not a behavior oracle. Recording
  the unchanged key and byte length, plus the source search, is the evidence;
  the hash change alone would not prove metadata-only.
- The version bump is not a model or strategy change, so no edge or performance
  claim is made.
