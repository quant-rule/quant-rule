# Config Tree

- Date: 2026-12-12 (UTC)
- Status: Current after the identity and model-family reset

This directory holds current run configs and the qualification-criteria
boundary. Historical model and strategy trees were purged from the current tree
on 2026-12-12 and remain in Git history.

## Current config

| Path | Holds |
|---|---|
| `config/defaults/` | Default portfolio and model files |
| `config/examples/` | Current example runs: v4 runs carry `run.json`, the four engine files, and the strategy; `verify-v5/` carries a v5 `run.json`, its two engine files, and `packs/` |
| `config/qualification/` | Qualification-criteria boundary and the checked-in `STRATEGY-2026-12-15-01-DEV.json` fixture referenced by the 2026-12-15 strategy charter |
| `config/research/` | Frozen research programme and strategy pre-registration configs referenced by the registry and governance records |

A file-based current `run.json` uses `quantrule.run/v4` and names five files:
`data`, `model`, `execution`, `portfolio`, and `strategy`, plus `output_root` and
the optional identity fields. `quantrule.run/v3` remains accepted for a
model-only run and must not carry a `strategy` field. `quantrule.run/v5` is
additive: it names the strategy, portfolio and execution packs and the optional
model and signal artifacts by content hash. `analytics` is still rejected. The
qualification criteria are explicit command arguments, not run fields.

Identities use `<kind>:<line>@<YYYY-MM-DD>`; the model in the current examples
is `model:price-core@2027-01-07`. The contract is
[`docs/architecture/identity-and-naming.md`](../docs/architecture/identity-and-naming.md).
Model schemas `quantrule.model/v4` and `quantrule.model/v5` are accepted;
`quantrule.model/v5` is the default and adds the optional ELPM block. Model
schemas 1–3 are rejected. The current portfolio contract is
`quantrule.portfolio/v2`.

## Historical evidence

The pre-`price-core` model and strategy config trees were purged on 2026-12-12:
`config/model-v4`, `config/compression*`, the pre-reset `config/research` trees,
`config/sr*`, `config/sbe-01`, and `config/strategy`. They remain in Git history
and are not a current run path. The post-reset `config/research/PROGRAM-*` and
`STRATEGY-*` trees listed above are current frozen research records. Do not
resubmit historical pre-reset trees as current evidence.

## Deleted

`config/v5-swing/`, the example `analytics.json`, and the pre-reset model and
strategy trees are in Git history, not in the current tree.
