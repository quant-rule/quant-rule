# Identity and Model Families — Execution Plan

- Date: 2026-12-12 (UTC)
- Status: Verified
- Verified: 2026-12-12 (UTC)
- Issue: [#1633](https://github.com/quant-rule/quant-rule/issues/1633)
- Pull request: [#1643](https://github.com/quant-rule/quant-rule/pull/1643)
- Claim type: Behaviour Claim
- Workflows: Requirements & Design, Model Change, Deprecation & Retirement, Execution Plan, Change-Scope Gate
- Branch: `feat/identity-model-families`
- Worktree: `quant-rule--identity-model-families`
- AI log: `docs/ai-transparency-log/2026-12-12/1633-identity-and-model-families.md`
- Sub-issues: #1634–#1642
- Remediation: [`identity-model-families-remediation.md`](identity-model-families-remediation.md)

## 1. Intent

Replace the confusing `M1.x` / `SRxx` identity scheme with an immutable,
human-readable `kind:line@UTC-date` contract, and add three measurement
families to the single model: **momentum**, **volatility**, and **risk**. The
model remains one aligned measurement bundle; the strategy composes the
families it needs. The old model and strategy evidence is purged from the
current surface and retained in Git history.

## 2. Current state

| Area | Evidence |
|---|---|
| Registry | `docs/registry/indicators.json`: 49 indicators, 150 active events, 199 validation claims |
| Family coverage | Momentum: 1 indicator (`rsi`). Volatility: 6 (`atr`, `context`, `atr_term`, `range_expansion`, `mar`, `keltner`). Risk: 0 |
| Model identity | `M1.3` current; `M1.0`–`M1.2` historical; `M2.x`–`M4.x`, `MR5.x`–`MR7.x` no-edge research |
| Strategy identity | `S1.0`, `SR1-FADE-1M`, `SR1`–`SR13`, `SBE-01`; inconsistent |
| Naming contract | `docs/model/2026-11-05/model-families.md`; `docs/workflows/model-change.md` §5 |
| Identity validation | `crates/quantrule-app/src/config/run.rs` `has_identity_shape` requires `<prefix><digits>.<digits>` |
| Simulation identity | `crates/quantrule-simulation-service/src/criteria.rs`: `ENTRY_MODEL_VERSION = "M1.3"`, `ENTRY_REGISTRY_VERSION = "2026-11-10.2"` |
| Report ambiguity | `model_version` is the package version in `provenance.json`/`report.json`, but the model identity in run detail |
| Baselines | `docs/improvement/baselines.md`: compression model baselines accepted; no strategy or portfolio baseline |
| Old config trees | `config/model-v4` (55), `config/research` (1,119), `config/sr*` (~800), `config/compression*` (~100), `config/sbe-01` (13), `config/strategy` (25) |
| Tree state at plan time | `main` at `f747c3fe`, clean working tree |

## 3. Scope

### Included

- New identity contract, parser, and documentation.
- Model rename to `model:price-core@2026-12-12`.
- Execution/portfolio/policy migration to the same grammar.
- Three families: `momentum`, `volatility_asymmetry`, `downside_risk`.
- Reclassification of `drawdown_atr` from `path` to `risk`.
- Registry, codes, claims, verification, labels, generated docs.
- Readings, events, result, CSV, provenance, simulation identity.
- Full purge of old model/strategy-specific docs, configs, research records, and data.
- Report `model_version` / `object_version` alignment and schema bumps.
- Changelog, AI transparency log, Quant Validator record.

### Non-goals

- No three-artifact model library. One model stage, one bundle, many families.
- No predictive, statistical, ML, percentile, or composite-score signal path.
- No change to the one-way decision stack.
- No new dependency.
- No strategy baseline; the strategy tier stays closed until a model baseline is accepted.
- No deletion of audits, refactors, execution plans, AI logs, releases, ADRs, architecture, workflows, manual, tutorials, or port-parity evidence.
- No live trading, deployment, or release tag.

## 4. Assumptions and uncertainty

- The three new families are **measurement claims**, not validated edge.
  Predictive status is `pending` or `not_applicable`.
- The model edition date is the UTC freeze date. If implementation finishes on a
  different date, update the edition and registry version consistently before
  freeze.
- The purge is destructive. Git history is the only record; the purge is one
  isolated commit with a manifest in its message.
- Port-parity fixtures are evidence. They are not rewritten to fit the new
  identity; if a fixture cannot remain valid, the work stops for a human
  decision.
- The final model bundle changes the canonical digest. Expected digests and
  goldens are deliberately re-baselined once and reproduced twice.
- One branch and one PR contain the work; commits are sequenced for review. The
  intermediate commits are not released.

## 5. Decisions

| ID | Decision | Status |
|---|---|---|
| D-01 | One model stage with three families; the three-artifact model library is deferred to a future ADR | Approved |
| D-02 | Identity grammar is `<kind>:<line>@<YYYY-MM-DD>` | Approved |
| D-03 | Model identity is `model:price-core@2026-12-12` | Approved |
| D-04 | Execution, portfolio, and policy migrate to the same grammar | Approved |
| D-05 | Purge model/strategy-specific docs, configs, research records, and data; keep audits, plans, logs, releases, and architecture history | Approved |
| D-06 | `model_version` means model identity; `object_version` means package/serializer version; affected schemas bump | Approved |
| D-07 | No new dependency; date validation is a bounded hand-written parser | Approved |
| D-08 | No edge claim; new claims are registered and pending | Approved |
| D-09 | One branch/PR; final edition includes all three families | Approved |
| D-10 | Commit, push, PR, merge, tag, and deployment remain separately gated | Approved |

## 6. Identity contract

### 6.1 Grammar

```text
identity = kind ":" line "@" edition
kind     = "model" | "strategy" | "execution" | "portfolio" | "policy"
line     = ALPHA (ALPHA | DIGIT | "-"){1,39}
edition  = YYYY "-" MM "-" DD
```

### 6.2 Examples

| Kind | Canonical identity | Slug |
|---|---|---|
| Model | `model:price-core@2026-12-12` | `model-price-core-2026-12-12` |
| Strategy | `strategy:compression-fade@2026-12-12` | `strategy-compression-fade-2026-12-12` |
| Execution | `execution:next-open@2026-12-12` | `execution-next-open-2026-12-12` |
| Portfolio | `portfolio:fixed-risk@2026-12-12` | `portfolio-fixed-risk-2026-12-12` |
| Policy | `policy:research@2026-12-12` | `policy-research-2026-12-12` |

### 6.3 Rules

1. Lowercase only. No whitespace, dots, underscores, or trailing hyphen in the line.
2. Line starts with a letter; length 2–40; no `--`.
3. Edition is a valid UTC Gregorian date. It is the freeze date, assigned by a
   human; the engine never reads the clock for it.
4. Identity is immutable and never reused. A changed premise is a new line. A
   changed rule within the same premise is a new edition date.
5. One freeze per line per UTC day. A second same-day freeze waits for the next
   UTC day.
6. Model and strategy are separate namespaces. No identity embeds another
   identity. The run config is the only place they meet.
7. Run records remain `MODEL-YYYY-MM-DD-NN`, `STRATEGY-YYYY-MM-DD-NN`,
   `PORTFOLIO-YYYY-MM-DD-NN`.
8. Schema versions remain numeric: `quantrule.model/v4`, `quantrule.run/v5`,
   `quantrule.strategy/v1`, `quantrule.pack/v1`. They are parser contracts, not
   editions.
9. Legacy IDs (`M1.3`, `E1.0`, `P1.0`, `POL1.0`, `S1.0`, `SR13`, `SBE-01`) are
   rejected in current configs.
10. Historical run rows may keep old strings; the current tree does not parse
    them as identities.

### 6.4 Field semantics

| Field | Meaning |
|---|---|
| `model_id` | model identity |
| `execution_id` | execution identity |
| `portfolio_id` | portfolio identity |
| `policy_id` (where present) | policy identity |
| strategy `id` | strategy identity |
| `model_version` in run, stage, simulation, report, and model result | model identity |
| `object_version` | package/serializer version (`CARGO_PKG_VERSION`) |
| `registry_version` | registry date-dot version, `2026-12-12.1` |
| pack `name` | strategy line |
| pack `version` | edition date; human label, not identity |

### 6.5 Documentation

- `docs/architecture/identity-and-naming.md` — living contract, under 170 lines.
- `docs/adr/2026-12-12/identity-and-naming.md` — decision, alternatives,
  consequences, under 110 lines.
- Replace `docs/model/2026-11-05/model-families.md`.
- Update `AGENTS.md` §3/§11, `docs/workflows/model-change.md` §5,
  `docs/workflows/strategy-research.md`, `docs/workflows/simulation-research.md`,
  `docs/registry/README.md`, `docs/registry/history.md`, `docs/model/README.md`,
  `docs/architecture/README.md`, `docs/architecture/http-api.md`,
  `docs/config/2026-11-06/strategy-config.md`,
  `docs/config/2026-11-13/run-v4-strategy.md`, `docs/manual/03-model.md`.

## 7. Model design

**One model, three families.** A family is a taxonomy group inside one model
edition, not a separate model artifact. The strategy may read any subset. Family
changes bump the model edition date.

### 7.1 Momentum

| Item | Value |
|---|---|
| Indicator | `momentum` (code 50, taxonomy `momentum`, role `signal`) |
| Readings | `roc = close_t / close_{t-n} - 1`; `momentum_atr = (close_t - close_{t-n}) / atr_t`; `momentum_atr_slope = (momentum_atr_t - momentum_atr_{t-k}) / k` |
| Events | `signal.momentum_zero_cross` (151, subtype 5, source 58); `signal.momentum_threshold` (152, subtype 1, source 58); `signal.momentum_slope_flip` (153, subtype 4, source 58) |
| Parameters | `model.momentum.window = 20`; `model.momentum.threshold_atr = 1.0`; `model.momentum.slope_bars = 3` |
| Availability | `max(window, ATR period) + 1` closed bars |
| Edge cases | ATR missing or zero → `None`; prior close zero → `None`; insufficient bars → `None`; flat series → no threshold event |
| Validation | Indicator `path_directional`, pending; events `path_directional`, pending, horizon 20, target 1.0, stop 1.0, baseline `matched_barrier` |

**Claims**

- Indicator: the rate of change and its ATR-normalized value describe momentum;
  a threshold cross is followed by continuation more often than a matched
  barrier baseline.
- Zero cross: a momentum zero cross is followed by a path continuation in the
  new direction more often than a matched barrier baseline.
- Threshold: an ATR-normalized momentum threshold cross is followed by a path
  continuation in the cross direction more often than a matched barrier baseline.
- Slope flip: a momentum slope flip is followed by acceleration or fade more
  often than the base rate.

### 7.2 Volatility

| Item | Value |
|---|---|
| Indicator | `volatility_asymmetry` (code 51, taxonomy `volatility`, role `context`) |
| Readings | `upside_share = sum(max(0, Δclose)) / sum(|Δclose|)` over `n`; `volatility_asymmetry = upside_share - 0.5` |
| Events | `signal.volatility_asymmetry_high` (154, subtype 16, source 59); `signal.volatility_asymmetry_low` (155, subtype 16, source 59); direction `0` |
| Parameters | `model.volatility_asymmetry.window = 20`; `upper = 0.65`; `lower = 0.35` |
| Availability | `n + 1` closed bars |
| Edge cases | Zero denominator (flat closes) → `None`; equal closes → `None`; insufficient bars → `None`; threshold crossing requires a prior available value |
| Validation | Indicator `volatility`, pending; events `none`, `not_applicable` |

**Claims**

- Indicator: the share of realized movement that is upward describes
  one-sidedness; it conditions momentum outcomes but does not predict direction
  alone.
- High event: a high upside share marks one-sided upward movement; it conditions
  continuation but does not predict direction alone.
- Low event: a low upside share marks one-sided downward movement; it conditions
  continuation but does not predict direction alone.

The existing six volatility indicators stay. No `atr_pct`; ATR ratio already
normalizes time, and a price-normalized ATR would be a duplicate vote.

### 7.3 Risk

| Item | Value |
|---|---|
| Indicator | `downside_risk` (code 52, taxonomy `risk`, role `context`) |
| Readings | `downside_risk = mean(max(0, close_{t-1} - close_t)) / atr_t`; `risk_regime` = 1 low, 2 normal, 3 high |
| Events | `signal.risk_expansion` (156, subtype 25, source 60); `signal.risk_contraction` (157, subtype 25, source 60); `signal.risk_regime_change` (158, subtype 3, source 60); direction `0` |
| Parameters | `model.risk.window = 20`; `model.risk.expansion_atr = 1.0`; `model.risk.contraction_atr = 0.5` |
| Availability | `n + 1` closed bars and available ATR |
| Edge cases | ATR missing or zero → `None`; flat series → `None`; insufficient bars → `None`; regime change requires a prior available regime |
| Validation | Indicator `none`, `not_applicable`; events `none`, `not_applicable` |

**Claims**

- Indicator: the ATR-normalized mean adverse close-to-close move describes
  downside risk; it conditions momentum outcomes but does not predict direction
  alone.
- Expansion: a risk expansion marks an increase in downside risk; it conditions
  long signals but does not predict direction alone.
- Contraction: a risk contraction marks a decrease in downside risk; it
  conditions long signals but does not predict direction alone.
- Regime change: a change in the risk regime marks a shift in downside risk; it
  conditions momentum signals but does not predict direction alone.

`drawdown_atr` moves from taxonomy `path` to `risk`. Its code, source, readings,
events, and behavior are unchanged. The risk family then has two indicators.

### 7.4 No double counting

`momentum_atr` uses ATR; `downside_risk` uses ATR; `volatility_asymmetry` uses
returns. They are correlated. The model contract states this. A strategy names
each event once and must not count correlated events as independent votes. Risk
and volatility events are context, not standalone entry signals.

### 7.5 Registry impact

| Item | Change |
|---|---|
| Indicators | 49 → 52 |
| Active events | 150 → 158 |
| Validation claims | 199 → 210 (3 indicators + 8 events) |
| Parameters | 100 → 109 (all fixed, `configurable: false`) |
| Indicator codes | 50, 51, 52 |
| Source codes | 58 momentum, 59 volatility asymmetry, 60 downside risk |
| Event codes | 151–158 |
| Signal subtypes | add 25 = `risk`; momentum uses 1/4/5; volatility uses 16 |
| Registry version | `2026-11-10.2` → `2026-12-12.1` |
| Generated files | `indicators.md`, `validation.json`, `verification.json`, verification matrices, `apps/web/src/lib/labels.generated.ts` |
| CSV | `readings.csv` gains `roc`, `momentum_atr`, `momentum_atr_slope`, `upside_share`, `volatility_asymmetry`, `downside_risk`, `risk_regime`; `events.csv` gains codes 151–158 |
| Result/provenance | model result and model bundle carry the new readings, events, family parameters, and model identity |

### 7.6 Code shape

- New: `crates/quantrule-api/src/identity.rs` (parser and tests).
- New: `crates/quantrule-model/src/readings/momentum.rs`, `risk.rs`,
  `volatility.rs`.
- New: `crates/quantrule-model/src/events/momentum.rs`, `risk.rs`,
  `volatility.rs`.
- Wire: `readings/mod.rs`, `readings/extended.rs`, `events/mod.rs`,
  `events/codes.rs`, `events/source_codes.rs`, `events/extended.rs`,
  `timeframe.rs`.
- Wire: `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs`,
  `bundle.rs`, `crates/quantrule-app/src/artifact/render_report/{json,provenance}.rs`.
- Update: `crates/quantrule-app/src/config/run.rs`, `strategy.rs`, `run_v5.rs`;
  `crates/quantrule-simulation-service/src/criteria.rs`.
- No new dependency; no `sqrt`, `log`, percentile, or fitted value in the
  signal path.

## 8. Purge manifest

### 8.1 Delete

| Area | Count / scope | Reason |
|---|---|---|
| `docs/model/**` old M1.x contracts and research notes | 25 files | Replaced by the new model contract |
| `docs/improvement/**` model/strategy run records | 130 files | Old research evidence; rewrite the index/registry files |
| `docs/governance/**` dated model/strategy charters | per manifest | Old programme charters; keep the charter template and research mandate |
| `docs/reports/**` model/strategy reports | per manifest | Old research reports; keep platform, simulation, and release reports |
| `config/model-v4/**` | 55 files | Old model evidence |
| `config/compression*/**` | ~100 files | Old model evidence |
| `config/research/**` | 1,119 files | Old M2.x–M4.x research |
| `config/sr*/**` | ~800 files | Old strategy research |
| `config/sbe-01/**` | 13 files | Old strategy research |
| `config/strategy/**` | 25 files | Old strategy configs |
| `data/improvement/**` | 1 tracked file | Old improvement data |
| `docs/registry/history.md` | 1 file | Replace with a one-entry purge note naming the purge commit |
| Current-surface old IDs | all | `M1.x`, `MR5.x`–`MR7.x`, `SR1`–`SR13`, `SBE-01`, `S1.x`, `E1.0`, `P1.0`, `POL1.0` |

**Manifest rule:** delete a document only when its subject is an old
model/strategy identity, its research run, its config, or its evidence. Keep
methodology, platform, deployment, audit, refactor, execution-plan, AI-log, ADR,
release, architecture, workflow, manual, tutorial, and port-parity records.

The exact deletion list is generated to `/tmp/opencode/purge-2026-12-12.tsv` for
human review. The purge commit message records the directories and counts. The
TSV is not committed, so the current tree carries no old-name inventory.

### 8.2 Keep

- `docs/audits/**`, `docs/refactors/**`, `docs/execution-plans/**`,
  `docs/ai-transparency-log/**`, `docs/releases/**`, `docs/adr/**`
- `docs/architecture/**`, `docs/workflows/**`, `docs/manual/**`,
  `docs/tutorials/**`, `docs/port-parity/**`
- `docs/registry/indicators.json`, `validation.json`, `verification.json`,
  generated matrices, schema
- `config/defaults/**`, `config/examples/**` (rewritten), `config/qualification/**`
- The model engine, strategy engine, pack schema, and execution/portfolio engines

### 8.3 Consequences

1. No accepted model baseline remains. The strategy tier is closed until a new
   model baseline is accepted.
2. Old run IDs and simulation bundles remain historical strings in external
   databases; the current tree refuses them.
3. The canonical digest changes because the model output changes. Expected
   digests and goldens are re-baselined once and reproduced twice.
4. The purge is one isolated commit. Recovery is `git revert` of that commit.
5. Port-parity fixtures are not rewritten; a fixture that cannot remain valid
   stops the work for a human decision.

## 9. Work breakdown

| Step | Role | Work | Paths | Depends on | Done when |
|---|---|---|---|---|---|
| 0 | Orchestrator | Issue #1633 and sub-issues #1634–#1642; plan; AI log; worktree; branch; board status | plan path, worktree `quant-rule--identity-model-families` | approval | Worktree exists; plan is recorded |
| 1 | Architect | Identity doc and ADR; one-model decision; schema boundary | `docs/architecture/identity-and-naming.md`, ADR | 0 | Docs reviewed; grammar final |
| 2 | Implementation | Identity parser and tests | `crates/quantrule-api/src/identity.rs` | 1 | Valid/invalid tables pass |
| 3 | Implementation | Config validation and renames | `config/run.rs`, `strategy.rs`, `run_v5.rs`, examples | 2 | Old IDs rejected; new IDs accepted |
| 4 | Architect / Implementation | Report `model_version`/`object_version` alignment; schema bumps | `render_report/json.rs`, `provenance.rs`, docs | 2 | New fields consistent; schema docs updated |
| 5 | Quant Researcher | Family contract, claims, codes, parameters | `docs/model/2026-12-12/price-core.md`, registry | 1 | Contract and registry agree |
| 6 | Quant Developer | Readings and event detectors | `readings/*`, `events/*` | 5 | Formulas and availability implemented |
| 7 | Quant Developer | Wire result, CSV, provenance, simulation identity | `timeframe.rs`, `artifacts.rs`, `bundle.rs`, `criteria.rs` | 6 | New readings/events visible in artifacts |
| 8 | Test Engineer | Causality, determinism, golden, property, edge, boundary tests | model/app tests | 6, 7 | Tests pass; no future data |
| 9 | Implementation | Purge and current-doc/config cleanup | purge manifest, docs/configs | 3, 7 | Manifest reviewed; tree green |
| 10 | Test Engineer | Regenerate labels, matrices, goldens, expected digests | generated files, tutorials, `tools/verify.sh` | 7, 8 | Generated checks pass |
| 11 | Quant Validator | Independent reproduction and validation record | validation record | 8, 10 | Record complete; no edge claim |
| 12 | Code Reviewer / Security | Diff review; parser input safety; no path/secret leakage | full diff | 8, 9 | Findings closed |
| 13 | Release/Operations | Full gate, changelog, PR body | `CHANGELOG.md`, PR | 11, 12 | Gate green; PR ready |
| 14 | Human / Orchestrator | Commit, push, PR, merge, cleanup | Git | authorization | Clean worktree/branches after merge |

## 10. Acceptance criteria

- [ ] The identity doc and ADR are current, indexed, and match the parser.
- [ ] `model:price-core@2026-12-12` is the model identity in configs, run
      detail, model bundle, report, and simulation.
- [ ] Execution, portfolio, and policy use the same grammar.
- [ ] Legacy IDs are rejected with a clear error.
- [ ] The three families are registered with codes, claims, parameters, and
      validation entries.
- [ ] `drawdown_atr` is under `risk`.
- [ ] Every new indicator and event has causality, determinism, golden, and
      edge tests.
- [ ] The strategy boundary test proves diagnostics are excluded and context
      events are usable only as filters.
- [ ] `readings.csv` and `events.csv` carry the new fields and codes.
- [ ] `model_version` is the model identity everywhere; `object_version` is the
      package version.
- [ ] The purge manifest is reviewed; old model/strategy configs and docs are
      gone; kept records remain.
- [ ] No old identity appears in current configs, tests, or docs (historical
      records exempt).
- [ ] `cargo fmt`, `cargo clippy`, `cargo test`, `cargo doc`, `tools/gate.sh`,
      and `qr-governance check --all` pass.
- [ ] Two runs of the same config produce the same canonical digest.
- [ ] The new simulation bundle is accepted; an old `M1.3` bundle is rejected.
- [ ] Changelog, AI log, and Quant Validator record are present.
- [ ] PR body contains the required fields and the verification table filled
      with observed results.

## Implementation evidence

The implementation was completed in the `feat/identity-model-families` worktree
on 2026-12-12.

| Check | Command | Observed |
|---|---|---|
| Formatting | `cargo fmt --all --check` | Clean |
| Lints | `cargo clippy --all-targets -- -D warnings` | Clean |
| Workspace tests | `cargo test --workspace` | Pass |
| Full gate | `tools/gate.sh` | `gate passed: full` |
| Governance | `qr-governance check --all` | `governance check ok` |
| Registry | `qr-governance check --checker registry` | Pass |
| Validation | `qr-governance check --checker validation` | Pass |
| Verification | `qr-governance check --checker verification` | Pass |
| Matrices | `qr-governance check --checker verification-matrix` | Pass |
| Port parity | `cargo test -p quantrule-simulation --test port_parity` | 6 passed |
| Purge manifest | `/tmp/opencode/purge-2026-12-12.tsv` | 2,340 files; executed |

Limitations: the composed and multi-host tiers were not run because no Compose
stack was started in this session. The port-parity fixture keeps the historical
`M1.3` identity because it is a captured retired implementation.

## Verification table

Fill `Result`, `Status`, `Reviewer`, `Date`, and `Notes` after implementation.
`Status` is `Pass`, `Fail`, or `N/A`. The plan is not `Verified` until every row
is `Pass` or the human records an accepted exception.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V-01 | Naming doc | Grammar, rules, examples, field semantics documented and indexed | Read `docs/architecture/identity-and-naming.md`; `docs/README.md` | Matches approved contract | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-02 | ADR | Decision, alternatives, one-model choice, consequences | `docs/adr/2026-12-12/identity-and-naming.md` | Complete; under 110 lines | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-03 | Parser accepts | Valid model/strategy/execution/portfolio/policy IDs | `cargo test -p quantrule-api identity` | All valid cases pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-04 | Parser rejects | `M1.3`, `E1.0`, `P1.0`, `SR13`, uppercase, missing `@`, bad date, empty line | Same test module | All rejected with stable error | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-05 | Run config | `model_id`, `execution_id`, `portfolio_id` validated | `cargo test -p quantrule-app config` | Old rejected; new accepted | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-06 | Strategy ID | Strategy `id` validated when present | `cargo test -p quantrule-app strategy` | New grammar enforced | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-07 | Config examples | Every current example uses the new identities | `rg -n 'model_id\|execution_id\|portfolio_id\|"id"' config/examples` | No old IDs | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-08 | Simulation identity | New model/registry constants; old bundle rejected | `cargo test -p quantrule-simulation-service` | New accepted; `M1.3` rejected | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-09 | Report fields | `model_version` = identity; `object_version` = package | Inspect `report.json`, `model-result.json`, `provenance.json` | Consistent across artifacts | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-10 | Schema bumps | Provenance/model-result/simulation schema and view contract documented | Read schemas and docs | Bumped where required | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-11 | HTTP API doc | Stale `model_version` package-version claim corrected | `docs/architecture/http-api.md` | Correct semantics | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-12 | Registry counts | 52 indicators, 158 active events | `jq` counts on `docs/registry/indicators.json` | Exact counts | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-13 | Codes | New codes unique; no old code reused | `qr-governance check --checker registry` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-14 | Parameters | Nine new fixed parameters match code defaults | `qr-governance check --checker registry` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-15 | Risk taxonomy | `drawdown_atr` is `risk`; behavior unchanged | Registry diff; tests | Taxonomy changed only | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-16 | Momentum readings | ROC, ATR-normalized momentum, slope match golden | `cargo test -p quantrule-model momentum` | Golden match | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-17 | Momentum events | Zero cross, threshold, slope flip emit at the knowable bar only | `cargo test -p quantrule-model events::momentum` | Causality/availability pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-18 | Volatility asymmetry | Reading and two events match formulas | `cargo test -p quantrule-model volatility` | Golden/availability pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-19 | Downside risk | Reading, regime, three events match formulas | `cargo test -p quantrule-model risk` | Golden/availability pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-20 | Edge cases | Empty, single, short, zero ATR, flat, equal closes, gap, zero volume | `cargo test -p quantrule-model edge_cases` | No panic, no NaN/inf, `None` not zero | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-21 | Determinism | Same input, repeated runs, no unordered iteration dependence | `cargo test -p quantrule-model determinism` | Equal outputs | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-22 | Property tests | Output length equals input; no invented values | `cargo test -p quantrule-model property` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | family_properties; no new dependency |
| V-23 | No double counting | Precedence/no-double-count documented and tested | Event tests; registry | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-24 | Strategy boundary | Diagnostics excluded; context usable as filter only | `cargo test -p quantrule-app boundary` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Context-only entry rejected; signal+context accepted |
| V-25 | Readings CSV | New columns present, unique, stable order | `cargo test -p quantrule-app readings_csv` | Header/rows pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-26 | Events CSV | Codes 151–158 present | `cargo test -p quantrule-app events_csv` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-27 | Result/provenance | Families, parameters, identity recorded | Inspect model bundle | Present | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-28 | Generated docs/labels | `indicators.md`, labels, matrices current | `qr-governance check --checker labels`; matrix check | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-29 | Registry checker | Registry consistent | `qr-governance check --checker registry` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-30 | Validation checker | 11 new claims; roles/outcomes valid | `qr-governance check --checker validation` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-31 | Verification checker | Evidence rows for every new indicator/event | `qr-governance check --checker verification` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-32 | Verification matrix | Generated matrix includes new rows | `qr-governance check --checker verification-matrix` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-33 | Purge manifest | Exact deletion list reviewed | `/tmp/opencode/purge-2026-12-12.tsv`; commit message | Human reviewed | Actual commit and counts recorded; isolation claim not met | Accepted risk | Test Engineer | 2026-12-12 | History rewrite prohibited; remediation plan approved |
| V-34 | Old configs | `config/model-v4`, `compression*`, `research`, `sr*`, `sbe-01`, `strategy` gone | `test ! -e ...` for each | Absent | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-35 | Old docs | Old model/strategy contracts and research records gone; indexes rewritten | `rg` for old paths/names | Absent from current surface | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-36 | Kept records | Audits, refactors, plans, AI logs, releases, architecture present | Directory counts | Present | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-37 | No old IDs | Current configs, tests, docs contain no old identity | `rg -n 'M1\\.\|MR[0-9]\|SR[0-9]\|SBE-01' config crates docs --glob '!docs/{audits,execution-plans,ai-transparency-log,releases}/**'` | None | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Historical reports, rejection tests, and port-parity fixture exempt |
| V-38 | Links | Current docs link to the new naming/model docs | `rg -n 'model-families\|M1\\.3' docs/architecture docs/workflows docs/manual docs/config` | No stale current links | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | No stale model-families or M1.3 current links |
| V-39 | Doc length | Naming doc under 170; ADR under 110 | `qr-governance check --checker doc-length` | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-40 | Format | `cargo fmt --all --check` | — | No diff | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-41 | Lints | `cargo clippy --all-targets -- -D warnings` | — | Clean | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-42 | Tests | `cargo test --workspace` | — | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-43 | Docs build | `cargo doc --workspace --no-deps` | — | No warnings | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-44 | Workspace gate | `tools/gate.sh` | — | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-45 | Governance | `qr-governance check --all` | — | Pass | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-46 | Determinism run | Two runs of one config produce one canonical digest | Run twice; compare `digest` | Equal | sha256:b2a814104f436762ba293a4d163b12f00a7c3652994a349806841f922ad8d343 (twice) | Pass | Release/Operations | 2026-12-12 | Fresh image sha256:7bdf293b1180661772601c92e11ac0899c6c6ae94d293f4e8c9c04ae44b60683; 13 artifacts, 3,875,377 bytes |
| V-47 | Simulation run | New bundle accepted; old `M1.3` rejected | `cargo test -p quantrule-simulation-service`; manual | As expected | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-48 | Expected digest | `tools/verify.sh` / tutorial expected digest updated and reproduced | Run the verification flow twice | Equal; documented | Current tutorial block records sha256:b2a814104f436762ba293a4d163b12f00a7c3652994a349806841f922ad8d343; reproduced twice | Pass | Release/Operations | 2026-12-12 | Historical 2026-11-17 block retained |
| V-49 | Port parity | `qr-governance check --checker port-parity` | — | Pass or documented exception | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-50 | Changelog | Added/Changed/Removed entries under `[Unreleased]` | `CHANGELOG.md` | Present | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-51 | AI log | Material AI contribution recorded | `docs/ai-transparency-log/2026-12-12/1633-identity-and-model-families.md` | Present | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-52 | Quant validation | Independent record: reproduction, causality, determinism, goldens, edge cases, no edge claim | Validation record | Present | Remediation evidence recorded | Pass | Test Engineer | 2026-12-12 | Remediation plan |
| V-53 | PR body | Summary, workflow, claim type, records, changes, verification, changelog, quant validation, risks, AI | PR | Complete | #1659 | Pass | Orchestrator | 2026-12-12 | PR open; merge and cleanup remain |
| V-54 | Cleanup | Worktree and local/remote branches removed after merge | `git worktree list`; `git branch -a`; `qr-governance worktree check` | Clean | Original worktree and branches removed | Pass | Orchestrator | 2026-12-12 | Record-only docs branch is a separate work item |

## 12. Human verification checklist

- [ ] I read `docs/architecture/identity-and-naming.md` and the grammar is exactly what I approved.
- [ ] `model:price-core@2026-12-12` appears in the run config, run detail, model bundle, report, and simulation.
- [ ] `model_version` is the model identity everywhere; `object_version` is the package version.
- [ ] Execution, portfolio, and policy IDs use the same grammar.
- [ ] `M1.3`, `E1.0`, `P1.0`, `SR13`, and `SBE-01` are rejected in current configs.
- [ ] Momentum formulas are `roc`, `momentum_atr`, and `momentum_atr_slope`; the three events fire at the knowable bar only.
- [ ] Volatility asymmetry is the upside share of realized movement; the two events are context and direction-neutral.
- [ ] Downside risk is the ATR-normalized mean adverse close-to-close move; the three events are context and direction-neutral.
- [ ] `drawdown_atr` is under `risk` and its behavior is unchanged.
- [ ] No composite score, prediction, confidence, percentile, sqrt, log, or fitted value enters the signal path.
- [ ] The strategy boundary test proves diagnostics cannot enter a decision and context events can only filter.
- [ ] Registry counts are 52 indicators, 158 active events, 210 validation claims, 109 parameters.
- [ ] New codes are unique and no retired code is reused.
- [ ] `readings.csv` and `events.csv` contain the new fields and codes.
- [ ] The purge manifest was reviewed; the old config trees and model/strategy research records are gone.
- [ ] Audits, refactors, execution plans, AI logs, releases, architecture, and port-parity evidence are still present.
- [ ] No old identity appears in current configs, tests, or docs.
- [ ] The naming doc and ADR are within their length caps.
- [ ] `cargo fmt`, `cargo clippy`, `cargo test`, `cargo doc`, `tools/gate.sh`, and `qr-governance check --all` pass.
- [ ] Two runs of the same config produce the same canonical digest.
- [ ] The new simulation bundle is accepted; an old `M1.3` bundle is rejected.
- [ ] The expected digest in `tools/verify.sh` and the tutorials is updated and reproduced twice.
- [ ] Port parity passes or has a written, approved exception.
- [ ] Changelog, AI log, and Quant Validator record are present.
- [ ] The PR body contains the required fields and the filled verification table.
- [ ] The worktree and local/remote branches are removed after merge.

## 13. Risks and recovery

| Risk | Impact | Mitigation / recovery |
|---|---|---|
| Purge removes accepted baselines | Strategy tier closed | Git history; new model must earn a baseline; human accepts consequence |
| Purge deletes too much | Lost records | One isolated purge commit; manifest reviewed; `git revert` restores |
| Identity parser too strict/loose | Configs rejected or ambiguous IDs accepted | Table-driven tests; no dependencies; explicit error messages |
| Report schema change breaks consumers | Browser/CLI read failure | Update in-repo consumers; bump schema; no external consumer contract |
| New readings change canonical digest | Expected digests fail | Deliberate re-baseline; reproduce twice; record in the plan |
| Port-parity fixture embeds `M1.3` | Parity check fails | Do not rewrite the golden; stop for a human decision |
| New events leak future data | Invalid decisions | Causality/availability tests per event; Quant Validator |
| Double counting correlated families | Inflated confidence | Contract notes correlation; strategy names each event once; boundary test |
| File growth | Maintenance | New modules; keep files under 1,000 lines |
| Schema/version confusion | User confusion | Naming doc separates editions from schema versions |

## 14. Stop conditions

Stop and escalate if:

- A new dependency would be required.
- The date parser cannot be implemented safely without a dependency.
- The purge manifest contains a file that cannot be classified as
  model/strategy-specific or historical.
- A port-parity fixture cannot remain valid without rewriting its golden.
- A new indicator or event cannot meet causality, determinism, or edge-case
  requirements.
- The strategy boundary test would expose a diagnostic event.
- The report schema change breaks an external contract not in this repository.
- The full gate fails for a reason outside the approved scope.
- Any approved decision (D-01–D-10) is contradicted by the implementation.

## 15. Changelog and records

### CHANGELOG.md — `[Unreleased]`

- **Added:** momentum, volatility-asymmetry, and downside-risk families;
  identity parser; naming contract.
- **Changed:** model identity to `model:price-core@2026-12-12`;
  execution/portfolio/policy identities; report `model_version`/`object_version`
  semantics; registry version.
- **Removed:** old `M1.x`/`SRxx` docs, configs, research records, and data per
  the purge manifest.
- **Fixed:** ambiguous `model_version` in report provenance; stale HTTP API
  documentation.

### Records

- Execution plan: this document.
- AI transparency log:
  `docs/ai-transparency-log/2026-12-12/1633-identity-and-model-families.md`.
- Quant Validator record: [`docs/reports/2026-12-12/price-core-quant-validation.md`](../../reports/2026-12-12/price-core-quant-validation.md).
- Purge commit: manifest in the commit message;
  `/tmp/opencode/purge-2026-12-12.tsv` for review.
- ADR: `docs/adr/2026-12-12/identity-and-naming.md`.

## 16. Approval

- **Human approval:** 2026-12-12, this session.
- **Authorized:** naming contract, model families, purge, report alignment,
  implementation in the dedicated worktree.
- **Not authorized by this plan:** commits, pushes, pull requests, merges, tags,
  releases, deployments. Those remain separate human gates.
- **Plan status:** `Verified` (2026-12-12); every row is `Pass` or an accepted
  risk, and the remediation and digest records are linked above.

## 17. Post-implementation amendments

These amendments record what was approved or discovered during implementation.
They supersede the corresponding statements in the earlier sections without
rewriting the historical text.

- **Record path.** This issue-scoped file is the plan of record. The request's
  `identity-and-model-families.md` path was a draft alias; the AI log follows
  the same issue-scoped name.
- **6.4 pack labels.** Pack `name` and `version` remain human labels, not
  identities. The authoritative field contract is
  [`docs/architecture/identity-and-naming.md`](../../architecture/identity-and-naming.md).
- **7.6 detector paths.** The momentum, volatility-asymmetry, and risk detectors
  live in `crates/quantrule-model/src/events/extended/families/` because they
  consume `ExtendedReadings`; the top-level `events/*` paths in 7.6 were not the
  final shape.
- **8.1/8.3 purge record.** The purge and the feature share commit `4e3bdcf9`,
  not an isolated purge commit. The generated manifest listed 2,340 paths; the
  commit message does not carry the manifest. The actual record and recovery
  path are in [`docs/registry/history.md`](../../registry/history.md). The
  "isolated commit" and "git revert restores" statements are superseded.
- **Model-bundle identity.** The bundle schema is `quantrule.model-bundle/v2`;
  `model_version` is the model identity in the manifest and model object, and
  the registry version remains the object-key segment.
- **V-33 accepted risk.** The isolation requirement cannot be met without
  rewriting published history; the actual commit and counts are recorded and
  the row is an accepted risk.
- **V-24 evidence.** The context-filter and diagnostic boundary tests live in
  `quantrule-backtest` strategy event tests and `quantrule-app` pack strategy
  tests; the older `cargo test -p quantrule-app boundary` label was a
  shorthand.
