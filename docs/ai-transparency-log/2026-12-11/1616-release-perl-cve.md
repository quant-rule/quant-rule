# AI Transparency Log — Release Perl-Base CVE Closure

- Date: 2026-12-11 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash)
- Work item: issue #1616, release `v2.0.4`
- Intent and boundary: complete the v2.0.3 release by allowing the remaining
  unfixed Debian `perl-base` CVE in the release allowlist. The human instruction
  was "fix everything now".
- Verification and evidence: the allowlist has 79 valid entries; `cargo test`,
  `tools/gate.sh`, `bun run check`, `bun test`, and `bun run e2e` pass. Release
  workflow run `48779473358` succeeded and published the image
  `sha256:169bbd4c97fd08f2df35871656be6f501ca24b4c33180dd3af7884c6c54dd314`
  with the SBOM and CVE report. No claim is made for a command that was not run.
- Learning: the release CVE gate scans the exact image SBOM, so each unfixed
  base-package advisory must be named in the allowlist before the image can be
  published. The scan found the perl-base advisory only after the lettre and
  libc findings were cleared.
