# AI Transparency Log — Libc Allowlist Recovery

- Date: 2026-12-08 (UTC)
- Work item: `1578-libc-allowlist`
- Issue: [#1578](https://github.com/quant-rule/quant-rule/issues/1578)
- Tool: OpenCode (DeepSeek V4.1 Flash), one release-recovery session
- Claim type: Problem Claim

## Intent and boundary

The tag-triggered GHCR release for v1.9.4 failed because the base refresh moved
`libc6`/`libc-bin` from `2.41-12+deb13u5` to `2.41-12+deb13u6` and the allowlist
pinned `deb13u5`. The human asked to clean the board before the full run.

The AI added the `deb13u6` allowlist entries, cut the superseding v1.9.5 patch,
and left the model, strategy, execution, portfolio, and browser behavior
unchanged.

## What was done

- Added `CVE-2026-84243` allowlist entries for `libc-bin` and `libc6` at
  `2.41-12+deb13u6`, keeping the existing accepted-risk rationale and expiry.
- Bumped the workspace, contract, and browser package to 1.9.5; regenerated the
  client contract; updated the model-service version oracle.
- Added the v1.9.5 release note and changelog section.
- Ran the full gate.

## Verification and evidence

| Check | Result |
|---|---|
| Allowlist JSON | `jq empty` passed |
| Model-service version oracle | 8/8 passed |
| `qr-governance check --all` | `governance check ok` |
| Full gate | `gate passed: full` |
| Release workflow | [run 48179433129](https://github.com/quant-rule/quant-rule/actions/runs/48179433129): success |
| GHCR digest | `sha256:a5a59634e12b86e205e0d168db5ef9b88ca167f338fe580cd17b86f5015bca31` |
| Release | [v1.9.5](https://github.com/quant-rule/quant-rule/releases/tag/v1.9.5) |

## Learning and corrections

- The v1.9.4 local image passed because its cached base layer still carried
  `deb13u5`; the CI release image refreshed the base and exposed `deb13u6`.
- A published tag cannot be moved, so the recovery is a new tag and a superseding
  release note. The product behavior is unchanged.
