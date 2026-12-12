# AI Transparency Log — Post-Merge Verification Fixes

- Date: 2026-12-12 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: [#1644](https://github.com/quant-rule/quant-rule/issues/1644)
- Claim type: Behaviour Claim

## Intent and boundary

Close the findings from the post-merge verification of #1633: two broken
relative links between the plan and the Quant validation record, the retired SR
qualification fixtures, and residual old model labels in the defaults README and
model-spec tests. No model or engine behavior changes.

## Verification and evidence

| Check | Command | Observed |
|---|---|---|
| Formatting | `cargo fmt --all --check` | Clean |
| Lints | `cargo clippy --all-targets -- -D warnings` | Clean |
| Workspace tests | `cargo test --workspace` | Pass |
| Governance | `qr-governance check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full` |

## Learning

- The link checker is repository-wide; relative links from `docs/execution-plans/`
  and `docs/reports/` need one more parent segment than the same link from a
  living document.
- Removing a fixture directory breaks documented path conventions. The
  qualification path keeps a boundary README so the workflow reference remains
  valid without retaining the retired SR files.
