# AI Transparency Log — Cross-Interface Design Contract — 2026-12-11

- Date: 2026-12-11 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1017)
- Work item: cross-interface design contract
- Record: [`docs/design.md`](../../design.md)
- Baseline: `d37195bb`

## Intent and boundary

The human supplied the design direction and the document content: one product,
one interaction model, two interfaces. The work was limited to placing that
contract at `docs/design.md`, aligning its examples and terminology with the
current `quantrule` shell and generated client contract, referencing it from
`AGENTS.md`, and indexing it. No code, test, model, strategy, or runtime behavior
was changed.

## Work performed

- Created `docs/design.md` with the shared philosophy, brutalist visual language,
  navigation model, CLI and GUI rules, research presentation, implementation
  guidance, and parity checklist.
- Added `AGENTS.md` section 15 and the `docs/design.md` entry in the repository
  layout.
- Added the design contract to `docs/README.md`, linked it from the browser
  client and CLI visual guides, and added the `CHANGELOG.md` `[Unreleased]`
  section.

## Verification and evidence

- `cargo run --quiet -p quantrule-governance -- check --all` → `governance check ok`.
- `--checker doc-length`, `--checker links`, and `--checker terms` → each
  `governance check ok`.
- `wc -l docs/design.md` → 324 lines, within the 330-line reference cap.
- `git diff --check` → no whitespace errors.

## Learning

- The supplied examples used `quant-rule`; the repository command is `quantrule`.
- The generated contract defines seven navigation groups (`Home`, `Data`,
  `Design`, `Backtest`, `Results`, `Research`, `System`), so the examples use
  those groups rather than a generic `MODELS`/`STRATEGIES` list.
- The run lifecycle is `queued`, `running`, `succeeded`, `failed`, `cancelled`;
  `ready`, `warning`, and `no data` are validation and availability states. The
  document keeps those separate.
- `--json` prints the gateway's `quantrule.api/v1` payload; the shell does not
  add a second envelope.
- The horizontal tab bar is recorded as the target GUI navigation. The current
  grouped left rail is described as transitional so the document does not claim
  an unimplemented presentation.

## Proposed versus implemented

Proposed: the target navigation tab bar and any future parity work named by the
checklist. Implemented: the design document, the `AGENTS.md` reference, the docs
index entry, and the changelog entry.
