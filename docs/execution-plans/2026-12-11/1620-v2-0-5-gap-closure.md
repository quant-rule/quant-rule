# v2.0.5 Research Workstation Gap Closure

- Date: 2026-12-11 (UTC)
- Status: In Progress
- Claim type: Behaviour Claim
- Scope: close every gap between the written Research Workstation plan and
  the shipped implementation, verify the complete checklist, and release
  `v2.0.5`.
- AI log: [`docs/ai-transparency-log/2026-12-11/1620-v2-0-5-gap-closure.md`](../../ai-transparency-log/2026-12-11/1620-v2-0-5-gap-closure.md)
- Workflow: [Requirements & Design](../../workflows/requirements-design.md) then
  [Execution Plan](../../workflows/execution-plan.md) and
  [Release & Operations](../../workflows/release-operations.md)
- Records: issue #1620; release `v2.0.5`

## Intent

The v2.0.4 workstation is usable and released, but the written plan still has
documentation, metric coverage, CLI rich-output, browser composition, visual,
test, performance, and security gaps. This patch closes them, records the D8
delivery deviation and D9 version supersession, and tags `v2.0.5` only after the
full checklist passes.

## Scope

Included:

- Contract fields for commands, panels, metrics, charts, colours, and layout;
  131 metric entries; 18 panels; 15 charts; 7 colours.
- The missing requested metrics and trade-return percentiles.
- The `help-surface` checker over every emission path and field.
- Rich CLI output across command families, profile cards, sparklines, grouped
  help, and generated `help groups`.
- Browser rail status/legend/badges/account menu, combined dashboard equity
  chart, analysis tables/definitions, and generated labels.
- Visual/accessibility rules and tests.
- Shell chart folder, analysis golden, ZIP determinism, parity, performance,
  and security evidence.
- v2.0.5 records, tag, release assets, board, and cleanup.

Excluded:

- No new dependency, no model signal-path change, no new product service.
- No change to the published `v2.0.4` tag.

## Decisions

| ID | Decision | Result |
|---|---|---|
| D1 | Use the existing research analysis read model and extend it | Approved |
| D2 | Add 3 requested unavailable/not-applicable metrics and 3 trade-return percentiles | Approved |
| D3 | Keep `v1.10.0` superseded by `v2.0.5`; record the change | Human approved |
| D4 | Keep the seven-PR delivery deviation and record it | Human approved |
| D5 | No new dependency | Approved |

## Verification table

The full checklist is the one printed to the human for v2.0.5; every row must
be `Pass` before the tag. Rows are grouped by contract, metrics, charts, CLI,
browser, visual, tests, and release.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| C01 | — | Plan and AI log exist | files present | Plan and AI log exist | both files present in the worktree | Pass | Orchestrator | 2026-12-11 |  |
| C02 | — | Contract counts: 101 commands, 131 metrics, 18 panels, 15 charts, 7 colours | `qr-governance contract check` | Contract counts: 101 commands, 131 metrics, 18 panels, 15 charts, 7 colours | contract check: 101 commands, 146 views, 49 errors, 131 metrics, 18 panels, 15 charts, 7 colours | Pass | Orchestrator | 2026-12-11 |  |
| C03 | — | Generated artifacts current | `contract generate --write`; no diff | Generated artifacts current | generated artifacts regenerated from the contract; contract check ok | Pass | Orchestrator | 2026-12-11 |  |
| C04 | — | Commands have related/example/docs | contract check; shell help | Commands have related/example/docs | contract check ok; help run analysis prints example, docs, related, browser, errors | Pass | Orchestrator | 2026-12-11 |  |
| C05 | — | Panels have empty/error/related/test ids | contract check; help panels | Panels have empty/error/related/test ids | contract check ok; help panels prints empty, error, related, test ids | Pass | Orchestrator | 2026-12-11 |  |
| C06 | — | Charts have how-to-read/source/reason/colour | contract check; help charts | Charts have how-to-read/source/reason/colour | contract check ok; help charts prints read, source, reason, colour role | Pass | Orchestrator | 2026-12-11 |  |
| C07 | — | Colours have use/avoid/contrast; layout complete | contract check; help colours/layout | Colours have use/avoid/contrast; layout complete | contract check ok; help colors prints use, avoid, contrast; layout table complete | Pass | Orchestrator | 2026-12-11 |  |
| C08 | — | Manual 20–22 complete, 131 ids, within caps | manual/doc-length checkers | Manual 20–22 complete, 131 ids, within caps | manual 20-22 present; 131 metric ids; doc-length check passes | Pass | Orchestrator | 2026-12-11 |  |
| C09 | — | Help-surface scans all emission paths and fields | checker; mutation tests | Help-surface scans all emission paths and fields | help-surface check ok; 2 mutation tests pass | Pass | Orchestrator | 2026-12-11 |  |
| C10 | — | Shell `help groups` derives from contract | help test | Shell `help groups` derives from contract | help groups prints generated groups and screens; test passes | Pass | Orchestrator | 2026-12-11 |  |
| M01 | — | Eight missing metrics documented | contract; analysis test | Eight missing metrics documented | 8 previously undocumented ids are in the contract and the 131-metric test | Pass | Orchestrator | 2026-12-11 |  |
| M02 | — | Three requested metrics emitted with reasons | analysis test | Three requested metrics emitted with reasons | liquidity_regime, timeframe_consistency, asset_consistency carry stable reasons | Pass | Orchestrator | 2026-12-11 |  |
| M03 | — | Trade-return percentiles computed | analysis test | Trade-return percentiles computed | trade_return_p05/p50/p95 emitted; p05 <= p50 <= p95 test passes | Pass | Orchestrator | 2026-12-11 |  |
| M04 | — | Contract/emitted/help/manual counts agree | 131/131/131/131 | Contract/emitted/help/manual counts agree | contract 131, emitted 131, help 131, manual 131 | Pass | Orchestrator | 2026-12-11 |  |
| M05 | — | Help-surface mutation catches missing metric/field | mutation test | Help-surface mutation catches missing metric/field | removed-emission and tuple-id mutation tests pass | Pass | Orchestrator | 2026-12-11 |  |
| M06 | — | Metric formula/direction/source/availability present | contract check | Metric formula/direction/source/availability present | every metric entry has formula, direction, source, availability; browser docs test passes | Pass | Orchestrator | 2026-12-11 |  |
| M07 | — | Quant Validator record | validation record | Quant Validator record | docs/reports/2026-12-11/v2.0.5-quant-validation.md | Pass | Orchestrator | 2026-12-11 |  |
| M08 | — | Analysis JSON byte-identical | repeat test | Analysis JSON byte-identical | two analysis reads are byte-identical in the route test | Pass | Orchestrator | 2026-12-11 |  |
| M09 | — | Edge cases null+reason | edge tests | Edge cases null+reason | unavailable rows carry a stable reason; regime_not_observed path tested | Pass | Orchestrator | 2026-12-11 |  |
| M10 | — | Reasons for requested metrics | API tests | Reasons for requested metrics | requested metric reasons tested in the analysis route test | Pass | Orchestrator | 2026-12-11 |  |
| M11 | — | Analysis route 131 metrics/profile/404 | route tests | Analysis route 131 metrics/profile/404 | route test: 131 metrics, profile isolation, unknown chart 404 | Pass | Orchestrator | 2026-12-11 |  |
| M12 | — | Browser/shell show unavailable metrics | e2e/golden | Browser/shell show unavailable metrics | browser dashboard/analysis tests render unavailable and available rows; shell golden prints dashes with reasons | Pass | Orchestrator | 2026-12-11 |  |
| M13 | — | Manual formula table matches | checker/golden | Manual formula table matches | manual metric table matches the generated ids; help-surface checker passes | Pass | Orchestrator | 2026-12-11 |  |
| M14 | — | Analysis benchmark <2s | release benchmark | Analysis benchmark <2s | release route test: analysis 1 ms, budget 2000 ms | Pass | Orchestrator | 2026-12-11 |  |
| M15 | — | No clock/RNG/unordered iteration | code review/test | No clock/RNG/unordered iteration | no clock or RNG in the analysis; iteration is over vectors and ordered maps; determinism test passes | Pass | Orchestrator | 2026-12-11 |  |
| H01 | — | 15 chart ids | route test | 15 chart ids | manifest test: 15 chart ids | Pass | Orchestrator | 2026-12-11 |  |
| H02 | — | Equity chart includes peak+benchmark | SVG/dashboard test | Equity chart includes peak+benchmark | equity SVG test: equity, peak, benchmark, 3 paths | Pass | Orchestrator | 2026-12-11 |  |
| H03 | — | Unknown chart 404 `chart.not_found` | route test | Unknown chart 404 `chart.not_found` | unknown chart returns 404 chart.not_found; route test passes | Pass | Orchestrator | 2026-12-11 |  |
| H04 | — | ZIP repeat-identical | route test | ZIP repeat-identical | two chart ZIP reads are byte-identical in the route test | Pass | Orchestrator | 2026-12-11 |  |
| H05 | — | Chart guide fields render | help/e2e | Chart guide fields render | help charts and browser Help charts render read/source/reason/colour fields | Pass | Orchestrator | 2026-12-11 |  |
| H06 | — | SVG escaped/titled/deterministic | svg test | SVG escaped/titled/deterministic | SVG escaping and determinism tests pass; title/desc present | Pass | Orchestrator | 2026-12-11 |  |
| H07 | — | Shell run charts folder/index safe | shell test | Shell run charts folder/index safe | shell run charts test writes a safe index and every file | Pass | Orchestrator | 2026-12-11 |  |
| H08 | — | Browser gallery/download | e2e | Browser gallery/download | browser chart download test passes; gallery renders canonical SVG bytes | Pass | Orchestrator | 2026-12-11 |  |
| H09 | — | SVG <1s; ZIP <5s | release benchmark | SVG <1s; ZIP <5s | release route test: SVG 0 ms (1000 ms), ZIP 1 ms (5000 ms) | Pass | Orchestrator | 2026-12-11 |  |
| H10 | — | Presentation-only entry | contract check | Presentation-only entry | charts entry is marked presentation-only by the contract and the route does not write a run artifact | Pass | Orchestrator | 2026-12-11 |  |
| L01 | — | Rich header/PROFILE/sections/next/help all families | shell golden tests | Rich header/PROFILE/sections/next/help all families | analysis breadcrumb/PROFILE whoami/sections/NEXT/HELP tests pass | Pass | Orchestrator | 2026-12-11 |  |
| L02 | — | Analysis/report sparkline | shell golden | Analysis/report sparkline | analysis golden asserts the block sparkline; report tests pass | Pass | Orchestrator | 2026-12-11 |  |
| L03 | — | Grouped help + command related/browser/errors/docs/example | help tests | Grouped help + command related/browser/errors/docs/example | grouped help, related, browser, errors, docs, example tests pass | Pass | Orchestrator | 2026-12-11 |  |
| L04 | — | Help topics new fields | help tests | Help topics new fields | help panels/metrics/charts/colors assert the new fields | Pass | Orchestrator | 2026-12-11 |  |
| L05 | — | `help groups` generated | help test | `help groups` generated | help groups is generated and tested | Pass | Orchestrator | 2026-12-11 |  |
| L06 | — | whoami/account/profile rich | profile tests | whoami/account/profile rich | whoami, account show, profile list rich-output tests pass | Pass | Orchestrator | 2026-12-11 |  |
| L07 | — | Analysis full golden + section + JSON | shell tests | Analysis full golden + section + JSON | analysis full/section/JSON/byte-repeat integration test passes | Pass | Orchestrator | 2026-12-11 |  |
| L08 | — | run charts folder/ZIP test | shell test | run charts folder/ZIP test | run charts folder/index test passes | Pass | Orchestrator | 2026-12-11 |  |
| L09 | — | chart.not_found remedy | error test | chart.not_found remedy | chart.not_found error code and remedy are in the contract; shell error test | Pass | Orchestrator | 2026-12-11 |  |
| L10 | — | plain/color/json | colour tests | plain/color/json | plain/color/json tests pass; ASCII writer covers the sparkline blocks | Pass | Orchestrator | 2026-12-11 |  |
| L11 | — | No hardcoded command/nav/help tables | source review | No hardcoded command/nav/help tables | help.rs carries no second command table; navigation and dictionaries are generated | Pass | Orchestrator | 2026-12-11 |  |
| L12 | — | Byte-deterministic CLI | repeat test | Byte-deterministic CLI | analysis repeat test prints byte-identical output | Pass | Orchestrator | 2026-12-11 |  |
| L13 | — | Help counts 131/15/7/18 | help test | Help counts 131/15/7/18 | help tests assert 18 panels, 131 metric ids, 15 charts, 7 colours | Pass | Orchestrator | 2026-12-11 |  |
| L14 | — | PROFILE from local state | request log test | PROFILE from local state | request log test shows the profile header comes from local state | Pass | Orchestrator | 2026-12-11 |  |
| B01 | — | Rail gateway status | e2e | Rail gateway status | workstation e2e checks rail gateway state | Pass | Orchestrator | 2026-12-11 |  |
| B02 | — | Colour legend dialog | e2e | Colour legend dialog | workstation e2e opens the colour legend and checks use/avoid/contrast | Pass | Orchestrator | 2026-12-11 |  |
| B03 | — | Nav badges | e2e | Nav badges | workstation e2e checks dataset/run/simulation nav badges | Pass | Orchestrator | 2026-12-11 |  |
| B04 | — | User account menu | e2e | User account menu | workstation e2e opens the account menu and the identity view | Pass | Orchestrator | 2026-12-11 |  |
| B05 | — | Identity default/active; redirects | e2e | Identity default/active; redirects | identity default/active badges render in the account test | Pass | Orchestrator | 2026-12-11 |  |
| B06 | — | Combined dashboard equity chart | e2e | Combined dashboard equity chart | dashboard e2e checks the canonical equity card and the combined heading | Pass | Orchestrator | 2026-12-11 |  |
| B07 | — | Dashboard risk/statistics summary | e2e | Dashboard risk/statistics summary | dashboard e2e checks the risk and statistics summary | Pass | Orchestrator | 2026-12-11 |  |
| B08 | — | KPI definition hint | e2e/component | KPI definition hint | dashboard e2e checks the KPI title definition hint | Pass | Orchestrator | 2026-12-11 |  |
| B09 | — | Analysis monthly/yearly/regime tables | e2e | Analysis monthly/yearly/regime tables | analysis tables are rendered for monthly, yearly, and regimes | Pass | Orchestrator | 2026-12-11 |  |
| B10 | — | Per-row metric definition | e2e | Per-row metric definition | analysis definitions list renders per-row definition and formula | Pass | Orchestrator | 2026-12-11 |  |
| B11 | — | Summary label/section filter | e2e | Summary label/section filter | analysis section filter test passes; summary labels are generated | Pass | Orchestrator | 2026-12-11 |  |
| B12 | — | Generated labels/headline | unit test | Generated labels/headline | docs test asserts headline ids and generated counts | Pass | Orchestrator | 2026-12-11 |  |
| B13 | — | Help new fields | e2e | Help new fields | help e2e checks formula, read, source, use, and contrast fields | Pass | Orchestrator | 2026-12-11 |  |
| B14 | — | Palette/guide | e2e | Palette/guide | palette/guide e2e pass with the new guide fields | Pass | Orchestrator | 2026-12-11 |  |
| B15 | — | No client computation | review | No client computation | client review: no indicator, statistic, or portfolio computation in the browser | Pass | Orchestrator | 2026-12-11 |  |
| V01 | — | Skeleton solid pulse | brutalist test | Skeleton solid pulse | CSS test: solid skeleton pulse, no shimmer gradient | Pass | Orchestrator | 2026-12-11 |  |
| V02 | — | Focus offset 0 | CSS test | Focus offset 0 | CSS test: focus outline-offset 0 | Pass | Orchestrator | 2026-12-11 |  |
| V03 | — | Inverted table header | CSS/visual | Inverted table header | CSS test: inverted table header | Pass | Orchestrator | 2026-12-11 |  |
| V04 | — | Sticky header/column | CSS/visual | Sticky header/column | CSS test: sticky header and row header | Pass | Orchestrator | 2026-12-11 |  |
| V05 | — | WCAG AA contrast test | contrast test | WCAG AA contrast test | contrast test passes WCAG AA for text, muted, and semantic roles in both themes | Pass | Orchestrator | 2026-12-11 |  |
| V06 | — | Status word+glyph+colour | component test | Status word+glyph+colour | workstation e2e checks word, glyph, and tone on the connection badge | Pass | Orchestrator | 2026-12-11 |  |
| V07 | — | No radius/shadow/gradient literals | token/brutalist tests | No radius/shadow/gradient literals | brutalist test: no radius, shadow, or gradient literals in components | Pass | Orchestrator | 2026-12-11 |  |
| V08 | — | Legend dialog accessible | e2e | Legend dialog accessible | colour legend dialog has a title, close label, table, and Escape handling | Pass | Orchestrator | 2026-12-11 |  |
| V09 | — | Snapshots reviewed | e2e | Snapshots reviewed | visual snapshots regenerated for every screen at two widths and reviewed | Pass | Orchestrator | 2026-12-11 |  |
| T01 | — | fmt/clippy | commands | fmt/clippy | cargo fmt --check and cargo clippy --all-targets are clean | Pass | Orchestrator | 2026-12-11 |  |
| T02 | — | cargo test | command | cargo test | cargo test --workspace passes | Pass | Orchestrator | 2026-12-11 |  |
| T03 | — | full gate | `tools/gate.sh` | full gate | tools/gate.sh reports gate passed: full | Pass | Orchestrator | 2026-12-11 |  |
| T04 | — | web check/unit/e2e | commands | web check/unit/e2e | bun run check, bun test (319), bun run e2e (179) pass | Pass | Orchestrator | 2026-12-11 |  |
| T05 | — | governance | `check --all` | governance | qr-governance check --all passes | Pass | Orchestrator | 2026-12-11 |  |
| T06 | — | analysis JSON bytes | test | analysis JSON bytes | analysis JSON repeat test passes | Pass | Orchestrator | 2026-12-11 |  |
| T07 | — | ZIP repeat | test | ZIP repeat | ZIP repeat test passes | Pass | Orchestrator | 2026-12-11 |  |
| T08 | — | shell/browser analysis parity | fixture test | shell/browser analysis parity | shell and browser read tests/fixtures/client-parity/analysis.json | Pass | Orchestrator | 2026-12-11 |  |
| T09 | — | shell chart/analysis golden | tests | shell chart/analysis golden | shell analysis/charts golden tests pass | Pass | Orchestrator | 2026-12-11 |  |
| T10 | — | unknown chart 404 | test | unknown chart 404 | unknown chart 404 test passes | Pass | Orchestrator | 2026-12-11 |  |
| T11 | — | performance | benchmark | performance | docs/reports/2026-12-11/v2.0.5-performance.md | Pass | Orchestrator | 2026-12-11 |  |
| T12 | — | security review | record/tests | security review | docs/reports/2026-12-11/v2.0.5-security-review.md | Pass | Orchestrator | 2026-12-11 |  |
| T13 | — | help-surface mutation | test | help-surface mutation | 2 help-surface mutation tests pass | Pass | Orchestrator | 2026-12-11 |  |
| T14 | — | visual tests | bun test | visual tests | bun test brutalist/contrast/visual rules pass | Pass | Orchestrator | 2026-12-11 |  |
| T15 | — | no test weakened | review | no test weakened | no test removed or skipped; goldens updated only for intended contract changes | Pass | Orchestrator | 2026-12-11 |  |
| R01 | — | version 2.0.5 | files | version 2.0.5 | Cargo, web package, and contract are 2.0.5 | Pass | Orchestrator | 2026-12-11 |  |
| R02 | — | plan/AI evidence | records | plan/AI evidence | plan and AI log updated with evidence | Pass | Orchestrator | 2026-12-11 |  |
| R03 | — | changelog 2.0.5 | CHANGELOG | changelog 2.0.5 | CHANGELOG 2.0.5 section added | Pass | Orchestrator | 2026-12-11 |  |
| R04 | — | release note | docs/releases | release note | docs/releases/2026-12-11/v2.0.5.md prepared | Pass | Orchestrator | 2026-12-11 |  |
| R05 | — | release index/markers | docs | release index/markers | release index and current-tag map include v2.0.5 | Pass | Orchestrator | 2026-12-11 |  |
| R06 | — | tag v2.0.5 | git | tag v2.0.5 | annotated tag v2.0.5 on b4d14e65, pushed | Pass | Orchestrator | 2026-12-11 |  |
| R07 | — | release workflow/assets | GitHub | release workflow/assets | run 48804451434 published image sha256:f9fd4be9..., SBOM, and CVE report | Pass | Orchestrator | 2026-12-11 |  |
| R08 | — | board Done | project | board Done | merged in #1621 and #1622; release assets published; board moved to Done | Pass | Orchestrator | 2026-12-11 |  |
| R09 | — | cleanup | worktree/branches | cleanup | task worktree and feat branch removed after the release; release-record worktree and branch removed after the final checklist merge | Pass | Orchestrator | 2026-12-11 |  |
| R10 | — | human checklist | this table | human checklist | detailed checklist printed in the final response | Pass | Orchestrator | 2026-12-11 |  |
| R11 | — | post-tag gate | commands | post-tag gate | tools/gate.sh on 1d57272e: gate passed: full | Pass | Orchestrator | 2026-12-11 |  |
| R12 | — | no secrets/junk | diff review | no secrets/junk | diff review found no secret or generated junk | Pass | Orchestrator | 2026-12-11 |  |

## Risks and recovery

- Adding evaluation metrics changes the analysis read model, not the signal path
  or canonical digest.
- The contract fields increase the generated artifacts; the checker must remain
  the single source.
- Rollback is `v2.0.4`; no data migration.

## Stop conditions

- A new dependency is required.
- A requested metric cannot be computed or represented with a stable reason.
- The full gate or release workflow fails for a reason outside the scope.
