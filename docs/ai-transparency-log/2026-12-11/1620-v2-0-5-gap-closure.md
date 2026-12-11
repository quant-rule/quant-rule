# AI Transparency Log — v2.0.5 Gap Closure

- Date: 2026-12-11 (UTC)
- Tool: OpenCode agent
- Work item: issue #1620, release `v2.0.5`
- Intent and boundary: close every written-plan gap in the research workstation
  and verify the full checklist before tagging. The human instructed
  "proceed with the full implementation". The work stayed on the analysis,
  presentation, contract, test, documentation, and release surfaces; it did not
  change the model signal path.
- Verification and evidence: `cargo fmt --all -- --check`,
  `cargo clippy --all-targets`, `cargo test --workspace`, `tools/gate.sh`
  (`gate passed: full`), `bun run check`, `bun test` (319 pass),
  `bun run e2e` (179 pass, 1 skipped), and `qr-governance check --all` all ran
  in this worktree. The detailed evidence is in the execution plan, the release
  note, the Quant Validator record, the performance record, and the security
  review under `docs/reports/2026-12-11/`. No claim is made for a command that
  was not run.
- Learning: the v2.0.4 review found gaps in the metric dictionary, help checker,
  CLI rich output, browser composition, visual rules, and performance/security
  evidence; this patch closes them. Two agent proposals were rejected or
  corrected:
  - A dispatcher-wide header/footer printed before every command broke 40
    historical printed-output contracts. It was replaced with breadcrumbs inside
    the rich analysis, charts, and user views, which preserves the command
    contracts while still giving the rich layout a shared header.
  - The first metric-contract update had shifted `direction`, `source`, and
    `reason` values. The emitted analysis rows were dumped from a test fixture
    and the contract was corrected to `higher/lower/neutral` and
    `published/derived`.
  The help-surface scanner also needed a correction: a `regime_not_observed`
  reason was briefly read as a metric id, and section names were read as metrics
  in dynamic calls. Both are now covered by mutation tests.
