# AI Transparency Log — Trader-First Front End Campaign

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1386 (parent)
- Plan: [`docs/execution-plans/2026-12-01/1386-trader-ux.md`](../../execution-plans/2026-12-01/1386-trader-ux.md)
- Claim type: Behaviour Claim

## Intent and boundary

Make the browser and shell a trader-first research workstation. The campaign
adds result read models, config inspection, safe research pre-registration,
overview/navigation, progress, charts, table scale, export, and CLI comfort. It
does not change model, strategy, execution, portfolio, or analytics behaviour,
and it does not add live trading.

## Work completed at intake

- Created parent #1386 and leaves #1387–#1399.
- Added the parent and leaves as GitHub sub-issues and project-board items; set
  Claim Type Behaviour; parent In Progress; Start date 2026-12-01.
- Wrote the campaign execution plan and this log.

## Verification

- GitHub sub-issue query returns 13 children under #1386.
- Project board carries the 14 items; claim types and statuses are set.
- No code, tests, docs, or release artefacts changed at intake.

## Learning and corrections

- The project board mutation with 29 aliases returned HTTP 502; the fields were
  written in small per-item mutations instead.
- The first parent/leaf query omitted the `repository` wrapper; it was corrected
  before any board write.
- The campaign is too large for one PR; it is split into independently verifiable
  leaves, one contract-changing leaf at a time.
