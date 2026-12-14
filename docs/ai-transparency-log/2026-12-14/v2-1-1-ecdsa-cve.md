# v2.1.1 ECDSA CVE Closure — AI Transparency Log

- Date: 2026-12-14 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `docs/execution-plans/2026-12-14/v2-1-1-ecdsa-cve.md`
- Claim type: Behaviour Claim

## Intent and boundary

Close the release CVE gate failure for `v2.1.0` by updating the transitive
`ecdsa` lockfile entry to `0.17.1`, ship the fix as `v2.1.1`, and complete the
release workflow. The human instruction "aprove proceed until all is fix"
authorized this recovery. No model, strategy, execution, portfolio, data, or
runtime behavior changes; no allowlist weakening.

## Planned and implemented work

- Plan of record: `docs/execution-plans/2026-12-14/v2-1-1-ecdsa-cve.md`.
- Lockfile-only dependency update: `ecdsa 0.17.0` to `0.17.1`.
- Version markers, changelog, release note, release index, and `v2.1.0`
  supersession note.
- Full gate, main CI wait, annotated `v2.1.1` tag, release workflow evidence,
  and cleanup.

## Verification and evidence

Verified on 2026-12-14 in the task worktree:

- `cargo update -p ecdsa --precise 0.17.1` changed `Cargo.lock` from
  `ecdsa 0.17.0` to `0.17.1` and no other dependency; no allowlist entry was
  added.
- `cargo audit` scanned Cargo.lock and reported no vulnerabilities; only four
  yanked-package warnings remained.
- `tools/gate.sh` passed the full gate (fmt, workspace clippy, workspace tests,
  rustdoc, `qr-governance check --all`, Bun check/test/build).
- The model-service oracle hash moved from `sha256:96d91b91…` to
  `sha256:4e9fa155…` solely because the package version string became `2.1.1`;
  all 8 model-service tests pass.
- Main CI run `49416387314` passed before the annotated `v2.1.1` tag was pushed.
- Release workflow run `49417910841` passed: image digest
  `sha256:006cdd67…`, SBOM `sbom-v2.1.1.spdx.json`
  sha256:`0f3dd041…`, and CVE report `cve-report-v2.1.1.json`
  sha256:`82a13598…` (0 Critical, 57 High, 50 Medium, 11 Low); the release has no
  fixable High (57 allowlisted High).
- Post-release docs record the image digest, SBOM/CVE hashes, commit, release
  index row, plan verification, and this log. No independent agent review is
  claimed.

## Learning

- `RUSTSEC-2026-0675` was issued on 2026-12-14, after the v2.1.0 tag was
  prepared; the release workflow's CVE gate caught it on release day.
- The `v2.1.0` tag push raced the main CI run; the release gate requires a green
  main CI for the tag commit, so the replacement tag must wait for main CI.
