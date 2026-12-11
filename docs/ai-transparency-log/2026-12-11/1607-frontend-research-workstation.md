# AI Transparency Log — Front-End Research Workstation

- Date: 2026-12-11 (UTC)
- Work item: `frontend-research-workstation`
- Plan: [`docs/execution-plans/2026-12-11/1607-frontend-research-workstation.md`](../../execution-plans/2026-12-11/1607-frontend-research-workstation.md)
- Tool: OpenCode, DeepSeek V4.1 Flash
- Claim type: Behaviour Claim

## Intent and boundary

Turn the browser and the command shell into one research workstation. The work
adds a derived run analysis read model, deterministic chart export, rich shell
output, one generated documentation surface, a global navigation rail, a profile
hub, and a brutalist semantic visual system. It does not change model or strategy
behaviour, the signal path, the canonical digest, or any evidence rule.

## Implemented work

- Created the task worktree and branch from `origin/main`.
- Added the approved execution plan and this log.
- Implemented the contract, research analysis, evidence routes, shell output and
  commands, browser shell and panels, documentation, tests, release note, and
  verification evidence recorded in the plan table.

## Verification and evidence

The observed commands and results are recorded in the plan's verification table
and in the completion report. This log distinguishes proposed work from verified
work; a row marked `Pending` is not evidence.

## Verified outcome

- PR #1608 merged as `25f71025`; tag `v2.0.0` is on the merge commit.
- `tools/gate.sh` passed on the merge tree.
- `bun test` passed 307 tests; `bun run e2e` passed 173 tests with one configured skip.
- The dashboard fixture screenshot and the regenerated wide/narrow visual snapshots were reviewed.
- The shell analysis and chart commands were exercised against a local fixture gateway.

## Completion addendum

- v2.0.1 completes the theme toggle, guide drawer/search, Profile hub, monthly
  heatmap, fifteenth chart, weekly metrics, drawdown bars, `--section`,
  `help --json`, error remedies, and manual chapters 20–22.
- The browser e2e suite and visual snapshots were rerun after the addendum.

## Gap-closure addendum (v2.0.2)

- The v2.0.2 patch (issue #1612) moves the panel, metric, chart, colour, layout, and navigation
  tables into the client contract and adds the `help-surface` checker. The shell
  `help` topics and the browser Help tabs now read the generated tables.
- It adds the presentation-only run-chart entry, the tabbed Help surface, a Guide
  button in every panel header, the four-tab Profile hub with old-route
  redirects, the Dashboard distribution and benchmark charts, dedicated route
  tests, ASCII `--plain`, panel/metric palette search, and the brutalist guard.
- The release benchmark was run on the gap-closure tree; the observed value is
  recorded in the v2.0.2 release note and the plan addendum.
- Verification evidence is the commands and observed results recorded in the
  plan addendum and the release note; no claim is made for an unrun command.

## Learning

- The existing run artifacts already carry trades, equity, fills, orders, candles,
  and provenance, so the evaluation view can be a read model rather than a new
  run stage and does not change the canonical digest.
- The existing simulation SVG is the precedent for a presentation-only chart
  export; server rendering keeps the browser and shell downloads byte-identical.
- Metrics that the artifacts cannot support are reported as `unavailable` with a
  stable reason instead of zero.
