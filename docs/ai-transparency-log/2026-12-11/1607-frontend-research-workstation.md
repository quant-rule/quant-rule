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

## v2.0.5 verification addendum

- The full proposed checklist was re-audited against the shipped `v2.0.5` tree.
  Gaps found: missing cross-client navigation test, missing API analysis
  round-trip test, missing gateway analysis/chart proxy assertions, a “Summary”
  label and `--section summary` mismatch, group badges that showed profile counts
  instead of running/pending/unhealthy work, a benchmark chart that drew only the
  benchmark, accordion state that was not persisted, and a keyboard `?` that used
  the screen instead of the active record tab.
- These were fixed and verified with `bun test` (323 pass), `bun run e2e`
  (180 pass, 1 skipped), the scoped Rust tests, and the 10k/5k release benchmark
  (`elapsed_ms=475 metrics=131`).
- D8 is recorded as a three-PR delivery deviation from the seven-slice plan; D9
  is resolved as the human-authorized `v2.0.5` patch release, not v2.0.0. The
  follow-up fixes ship in `v2.0.6` because the `v2.0.5` tag is immutable; the
  tag is `cba59d8f` and the release workflow published the image, SBOM, and CVE
  report. A further checklist pass found the shared CLI header, report
  sparkline, per-row definition, KPI focus, legend focus trap, and one-trade
  percentile rule still incomplete; those shipped in `v2.0.7` (tag `70f00f28`,
  image `sha256:256fe1eb…`). The release workflow needed retries because Docker
  Hub returned 504/500 on image pulls and the composed suite hit a RabbitMQ
  quorum delivery flake; the retried workflow completed successfully.

## Learning

- The existing run artifacts already carry trades, equity, fills, orders, candles,
  and provenance, so the evaluation view can be a read model rather than a new
  run stage and does not change the canonical digest.
- The existing simulation SVG is the precedent for a presentation-only chart
  export; server rendering keeps the browser and shell downloads byte-identical.
- Metrics that the artifacts cannot support are reported as `unavailable` with a
  stable reason instead of zero.
