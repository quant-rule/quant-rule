# AI Transparency Log — #1581 Preview Rename and Full-Run Workflow

- Date: 2026-12-09 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: [#1581](https://github.com/quant-rule/quant-rule/issues/1581)
- Branch: `refactor/1581-preview-rename`
- Related plan: [`docs/execution-plans/2026-12-09/1581-preview-rename.md`](../../execution-plans/2026-12-09/1581-preview-rename.md)

## Intent and boundary

The human asked to remove the tooling flag `--plan` because it collides with the
development Execution Plan, and to define what a full run means in a workflow
document. The approved term is `--preview`; `--confirm` remains the execution
gate.

The AI implemented the rename in the current HA, deploy, release, stateful,
observability, queue, archive, soak, backup, accounts, and Patroni image tools,
their tests, the Makefile, and the living docs. It did not rewrite development
Execution Plan documents, historical audits, reports, AI logs, or released
notes, and it left the product `history archive/erase --dry-run` contract alone.

The AI also prepared the `v1.9.6` release metadata and the full-run workflow.
The human remains the decision owner for the release and the final acceptance.

## Verification and evidence

| Check | Result |
|---|---|
| `cargo test -p quantrule-deploy --test preview_flag` | 2 passed |
| `cargo test -p quantrule-governance --test soak_tool` | 3 passed |
| Deploy suite (targeted preview, HA, chaos, stateful, observability, DR, queue, archive, release, backup) | passed |
| Current-tree `--plan` scan | only historical records and Execution Plan text |
| `--preview` Docker-free check | all 15 tools passed with a marker Docker shim |
| `--plan` refusal check | all 15 tools exited non-zero and named `--preview` |
| Full gate | `gate passed: full` (exit 0) |
| Governance checkers | `governance check ok` |
| Release workflow | [v1.9.6 run 48191941366](https://github.com/quant-rule/quant-rule/actions/runs/48191941366): success |
| GHCR image | `sha256:75686be7716792567387e62546d9f7318ee03fb9a61bf719af241154e49cfa7c` |

The AI did not invent a passing gate or a published image. The release note now
records the actual digest, SBOM hash, and CVE summary from the release workflow.

## Learning

- The user corrected the first proposal: “plan-only” was still confusing, so the
  term was replaced everywhere rather than documented as an alias.
- Keeping the old `--plan` as a hidden alias was rejected because it would leave
  the ambiguous word in the interface.
- The product `history --dry-run` is a different contract and stays unchanged;
  conflating it with tooling preview would be a defect.
- A preview is configuration proof, not HA execution. The DIND lab is the
  single-machine execution path, and a failed preflight is `UNVERIFIED`, never a
  pass.
- The model oracle hash moves with the product version string even though the
  bytes and readings do not; the test baseline is updated deliberately and the
  reason is recorded in the test comment.
