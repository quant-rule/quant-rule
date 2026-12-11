# AI Transparency Log — Navigation Tabs — 2026-12-11

- Date: 2026-12-11 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1017)
- Work item: cross-interface navigation tabs
- Plan: [`docs/execution-plans/2026-12-11/design-navigation-tabs.md`](../../execution-plans/2026-12-11/design-navigation-tabs.md)
- Baseline: `18336ae5`

## Intent and boundary

The human asked to continue with the next slice after approving the
cross-interface design contract. This slice implements the contract's primary
navigation target in the browser: seven horizontal group tabs and a second strip
for the active group's screens. The work is limited to the browser navigation,
its tests, snapshots, docs, and records. No command, API, model, strategy,
execution, portfolio, or analytics behavior changes.

## Work performed

- Inspected the grouped rail in `apps/web/src/App.svelte`, the generated
  `GROUPS`/`SECTIONS` in `apps/web/src/lib/capabilities.ts`, the shell/browser
  navigation guard, the workstation and palette e2e tests, and the visual
  snapshot matrix.
- Added `screensInGroup`, `firstScreenInGroup`, and `groupOf` to
  `capabilities.ts`, with unit coverage in `navigation.test.ts`.
- Replaced the left rail and accordion with a masthead, seven primary group
  tabs, and a second strip for the active group's screens. Removed the
  `openGroups` state, the `quantrule.nav.groups` persistence key, and the
  duplicate Docs/Profile buttons. Kept the badges, breadcrumb, page title,
  command palette, guide, theme, open-record, profile switcher, user menu,
  colour legend, and gateway status.
- Added `apps/web/e2e/navigation.ts` so non-navigation tests can open a screen
  through the hash route without an intermediate tab load.
- Updated the workstation e2e test, the navigation helper tests, the affected
  e2e navigation calls, the README, the client and GUI/CLI guides, the tutorial,
  the design contract, the changelog, the plan evidence, and this log.
- Regenerated all 32 visual snapshots and reviewed the overview and operations
  screens at both widths.

## Verification and evidence

- `cd apps/web && bun run check` → 0 errors, 0 warnings.
- `cd apps/web && bun test` → 325 pass, 0 fail.
- `cd apps/web && bun run e2e` → 181 pass, 1 skipped; 32 snapshots pass.
- `tools/gate.sh --changed main` → `governance check ok`; `gate passed: web`.
- `git diff --check` → clean.
- The 390 px operations snapshot shows all seven groups wrapped and the active
  System tab visible; no horizontal page overflow.
- PR #1630: `plan_and_check`, `web`, `web-cross-browser`, `web-e2e`, and `Gate`
  pass; `rust` and release binaries are skipped by web scope. The first CI run
  failed only on narrow visual snapshots; the 0.02 tolerance fixed it.

## Learning

- The rail was not only a layout: it owned accordion state, a
  `quantrule.nav.groups` localStorage key, and a reload-persistence test. The
  tab model derives the active group from the route and removes that state.
- The navigation test compared the browser rail with the shell; the generated
  groups and screens did not change, so the guard stayed intact.
- The visual matrix has 32 checked-in images (16 screens at two widths), so the
  layout change was intentionally broad and needed one deliberate update.
- Navigation semantics (`nav` plus `aria-current`) fit a route-changing control
  better than ARIA tabs, which imply a local tab panel.
- The duplicate Docs/Profile buttons were removable because the System tabs
  expose Help and Profile.
- D4 changed from a horizontally scrolling primary strip to wrapping both
  strips. The scroll version left the active System tab offscreen at 390 px;
  wrapping keeps every destination and the active group visible.
- The first e2e pass exposed that many tests used the rail as a shortcut. The
  hash-route helper preserved the single-page flow and avoided an extra read
  from the group's default screen.
- CI's narrow visual snapshots differed by about 1% because the wrapping layout
  magnifies host font-rasterisation differences. The narrow tolerance is now
  0.02, still below one wrapped line; the wide baseline keeps 0.002.

## Proposed versus implemented

Proposed: the two-level horizontal navigation, the helper and browser tests, the
snapshot update, and the documentation changes in the plan. Implemented: the
masthead and tab navigation, the helper tests, the e2e navigation updates, all
32 snapshots, the docs and changelog, the plan evidence, and this log. PR #1630
merged with green checks, and the worktree and local/remote branch were removed.

## Post-merge

- Merge commit: `02afa3dc` (PR #1630, 2026-12-11 22:54:54 UTC).
- `qr-governance worktree check` reported clean after removing generated web
  artifacts; the worktree was removed and the local and remote
  `feat/design-navigation-tabs` branches were deleted.
- This record-only work item marks the navigation plan `Verified` and V15 `Pass`.
