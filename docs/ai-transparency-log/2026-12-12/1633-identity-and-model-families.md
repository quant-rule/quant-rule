# AI Transparency Log — Identity and Model Families

- Date: 2026-12-12 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: [#1633](https://github.com/quant-rule/quant-rule/issues/1633)
- Plan: [`1633-identity-and-model-families.md`](../../execution-plans/2026-12-12/1633-identity-and-model-families.md)
- Claim type: Behaviour Claim

## Intent and boundary

Replace the `M1.x` / `SRxx` identity scheme with `kind:line@UTC-date`, add the
momentum, volatility-asymmetry, and downside-risk measurement families to the
single model bundle, align report `model_version` with the model identity, and
purge the old model/strategy surface. The boundary is the approved execution
plan; the model remains one aligned bundle, not three model artifacts.

## Implemented

- `crates/quantrule-api/src/identity.rs` parses the five namespaces, validates
  the UTC date and line shape, and rejects legacy ids. `quantrule-app` uses it
  for `model_id`, `execution_id`, `portfolio_id`, and a strategy `id`.
- `model:price-core@2026-12-12` is the current model. Registry version
  `2026-12-12.1` has 52 indicators, 158 active events, 210 validation claims,
  and 109 parameters.
- The momentum reading/events, volatility-asymmetry reading/events, and
  downside-risk reading/events are implemented in new pure modules. `drawdown_atr`
  is reclassified to `risk` without a behavior change.
- The extended readings fixture, extended event fixture, browser/CLI labels,
  model result CSV header, and model result/provenance fields carry the new
  readings and codes.
- `model_version` is the model identity; `object_version` is the package
  version. Provenance v2 and model-result v5 record both.
- The 2026-12-12 purge removed 2,340 tracked files: old model/strategy configs,
  dated research records, model contracts, and model/strategy reports. Audits,
  refactors, execution plans, AI logs, releases, architecture, workflows,
  manual, tutorials, and port-parity evidence remain.

## Verification and evidence

| Check | Command | Observed |
|---|---|---|
| Formatting | `cargo fmt --all --check` | Clean |
| Lints | `cargo clippy --all-targets -- -D warnings` | Clean |
| Workspace tests | `cargo test --workspace` | Pass |
| Docs | `cargo doc --workspace --no-deps` (inside gate) | No warnings |
| Full gate | `tools/gate.sh` | `gate passed: full` |
| Governance | `qr-governance check --all` | `governance check ok` |
| Registry | `qr-governance check --checker registry` | Pass |
| Validation | `qr-governance check --checker validation` | Pass |
| Verification | `qr-governance check --checker verification` | Pass |
| Matrices | `qr-governance check --checker verification-matrix` | Pass |
| Port parity | `cargo test -p quantrule-simulation --test port_parity` | 6 passed |
| Link checker | `qr-governance check --all` | No broken links |
| Purge | `/tmp/opencode/purge-2026-12-12.tsv` | 2,340 files; executed |

The composed and multi-host tiers were not run: no Compose stack was started in
this session. The port-parity fixture keeps the historical `M1.3` identity
because it is a captured retired implementation; it is not rewritten to the new
model.

## Learning

- The three families are measurement families, not three predictive experts.
  Splitting artifacts would move composition into the strategy and complicate
  alignment and run identity; the one-bundle design keeps the decision stack
  intact.
- `model_version` had two meanings. The plan makes the model identity the only
  meaning and moves the package version to `object_version`.
- The governance verification builder derives evidence scope from test names.
  New rows needed explicit row contracts in `verification/evidence.rs`, not just
  a manual `verification.json` edit; the generated manifest is the source of
  truth.
- The purge broke historical links. The link checker is repository-wide, so
  historical links to purged artifacts were changed to `(Git history)` rather
  than leaving the gate red.
- The model output changed, so the canonical digest and the model-service object
  baseline were deliberately re-baselined. The new digest is a model change, not
  a determinism defect.
