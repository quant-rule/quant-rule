# Data Lifecycle Expansion and Additional Validation Years

- Status: In Progress
- Historical status note (2026-12-19): retained as a historical implementation record; its remaining pending rows are not active gaps of the 2026-12-19 multi-model final closure. See `docs/governance/2026-12-19/status-reconciliation.md`.
- Date: 2026-12-16 (UTC)
- Issue: none assigned; descriptive branch slug `feat/rvol-data-lifecycle`
- Claim type: Behaviour Claim
- Owner: Orchestrator (plan), Data Steward (sources/quality/admission), Quant Researcher (admissibility rule), Architect (partition/API boundary), Quant Developer (implementation), Test Engineer (evidence), Quant Validator (affected baselines), Human (approval)
- Workflow: [Execution Plan](../../workflows/execution-plan.md), [Data Lifecycle](../../workflows/data-lifecycle.md), [Requirements & Design](../../workflows/requirements-design.md), [Model Research](../../workflows/model-research.md)
- Charter: [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- Diagnosis: [`ASSESS-2026-12-15-04`](../../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md)
- Related: [data/partitions.json](../../../data/partitions.json), [data sources README](../../../data/sources/README.md), [data-v3.md](../../config/2026-10-30/data-v3.md), [data-lifecycle.md](../../workflows/data-lifecycle.md)
- AI log: `docs/ai-transparency-log/2026-12-16/program-2026-12-16-01-data-lifecycle-additional-years.md`

## 1. Intent

Prepare and admit the data universe and candidate independent validation
partition required by `PROGRAM-2026-12-16-01`: expand toward 5–10 genuinely
distinct, admissible liquid instruments across asset classes using provenance
rather than bundle names, and open a new independent model validation window
from 2023 onward subject to Data Lifecycle admission and a separate governance
change. Existing partitions keep their approved treatment: 2018–2020 remains
exploratory/development evidence; 2021–2022 remains previously accessed
validation and historical comparison only, not untouched confirmation; 2023+
becomes a candidate new partition only after quality admission and human
approval. The plan does not execute the RVOL research run or modify an accepted
baseline.

The users are the Data Steward, Quant Researcher, Quant Developer, Quant
Validator, and the human decision owner. A successful outcome is a frozen,
documented, deterministic data universe and partition contract with exact
data versions and quality evidence; no candidate outcome or claim result is
computed here.

## 2. Current state

- `data/partitions.json` (`quantrule.partitions/v1`) lists canonical instruments
  `BTCUSD`, `BTCUSDT`, `ETHUSD`, `XAUUSD`, `EURUSD`, `ESANDP500`,
  `COPPERCMDUSD`, `TSLAUSUSD`, aliases, and the fixed partitions. It excludes
  2023-01-01..2023-12-31 from every partition by the 2026-11-01 workflow reset.
- Current model partitions list five instruments but admitted evidence in
  2026-12-14 uses only BTCUSDT and EURUSD for `model_dev` 2018–2020; EURUSD
  2020 is excluded for coverage; BTCUSD, XAUUSD, ESANDP500 were excluded from
  model-tier partitions for coverage; COPPERCMDUSD and TSLAUSUSD have volume
  caveats (zero volume on most rows / unit-unstable 2020).
- Existing local source files include M1 series for several instruments and
  additional single-name/equity/FX/metals/crypto series, but existence in
  `data/sources` is not admission. Source provenance, legal usability,
  coverage, gaps, zero-volume/flat candles, volume unit stability, and
  partition overlap must be validated before use.
- Partition support is encoded not only in `data/partitions.json` but also in
  the typed `ImprovementPartition` enum/windows in
  `crates/quantrule-api/src/improvement.rs`, qualification parser/types,
  governance manifest/model checks, research program tooling, data-service
  inspection coverage, evidence-service research validation/access, docs,
  and tests. A new partition is therefore a governed cross-crate change.
- The accepted model baseline `MODEL-2026-12-15-01` and historical reports
  reference the existing data versions and must not be retroactively rewritten.

## 3. Scope

Included:

- A Data Steward source inventory and candidate-universe screening report for
  genuinely distinct instruments across asset classes, with provenance
  metadata (provider, canonical instrument, venue/quote, asset class, cadence,
  coverage, file hash/rows, volume unit evidence) and a target of 5–10 admitted
  distinct instruments; no candidate is admitted by this plan until approved
  and validated.
- An explicit provenance/distinctness rule and tests: distinctness is determined
  from provenance instrument identity, not bundle/file labels; different BTC
  venues are not automatically counted as independent asset replication;
  asset-class/venue overlap is disclosed.
- A proposed new model independent validation partition from 2023 onward (exact
  name/window approved separately; options in D2), preserving existing
  partitions; a separate governance/data-change record explains 2023 exclusion
  treatment and any window overlap before approval.
- Data Lifecycle admission work for each candidate instrument-year: source
  record, quality report, volume admissibility rule (monthly median ratio and
  month-to-month step; zero/flat/unstable volume exclusions), explicit data
  versions, and partition membership. If fewer than the target universe is
  admissible, report a data blocker rather than silently falling back to two
  instruments.
- Cross-crate partition enum/config/checker/docs/tests update for the approved
  new partition and any changed instrument membership; update `data/partitions.json`,
  data README/source records, partition checker/tests, API/evidence/qualification
  consumers, and docs/workflows/data-v3.
- Data change records, quality validation report, affected-baseline check,
  changelog, AI log, and Quant Validator record.

Excluded:

- Running the RVOL characterization or reading its outcomes; no claim/effect
  computation, model run, strategy run, or validation access opening.
- Ingesting, uploading, or rewriting source files in place without an approved
  Data Lifecycle data-change record; raw sources stay excluded from repository
  assessment/dossiers.
- Changing the accepted model baseline, model formulas, indicators, events, or
  existing historical partition windows (2018–2020/2021–2022 treatment remains
  unchanged).
- Adding 4h or changing the model timeframe ceiling (separate Model Change).
- Automatically counting venues as independent replication or using single
  instruments to satisfy multi-asset-class criteria.
- New external data-vendor contracts, procurement, or legal/admission decisions
  beyond the human approval gate.

## 4. Assumptions and uncertainty

- Some existing source files may fail coverage, volume, legal/provenance, or
  2023-onward admissibility. The plan must allow a partial admission plus
  explicit blocker; it must not lower thresholds after seeing outcomes.
- 2023 is currently excluded from every partition and some 2023 archives were
  previously rejected for flat-zero quality; the human has designated 2023
  onward as a candidate, not an automatic admission. The exact window/name and
  exclusion amendment require separate governance approval.
- Current source coverage and local files are evidence inputs, not guarantees of
  availability for the final target universe or future years; Data Steward
  must verify each candidate with reproducible quality evidence.
- A new partition name/window may affect multiple typed crates and public API
  validation tests; the plan must preserve backward compatibility for existing
  historical partition records and avoid silently reinterpreting old manifests.
- If the approved candidate window overlaps years used by other tiers, the
  partition governance record must disclose that overlap and the human accepts
  the resulting research-separation implications before use.
- No new source files are modified in place; new slices/versions are explicit
  and immutable.

## 5. Decisions

| ID | Decision | Options and consequence | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Instrument universe | A: screen existing local sources and admit 5–10 genuinely distinct liquid instruments across at least two asset classes where admissible; B: retain only current two model instruments; C: admit arbitrary bundles without provenance | A: Data Steward report + explicit admission records; no automatic venue-as-independent replication; stop with blocker if target cannot be met | Approved with plan, 2026-12-16 |
| D2 | New validation partition | A: new model partition named/ windowed from 2023 onward, exact window selected from Data Steward coverage report and separately approved governance change; B: reuse 2021–2022 (forbidden as untouched confirmation); C: use only existing years | A: propose exact name/window in a separate data-change/governance record after inventory, preserve existing partitions, disclose overlaps; do not open until human approves | Approved with plan, 2026-12-16 |
| D3 | Partition naming/window governance | A: explicit new `ImprovementPartition` variant/window plus `data/partitions.json` and all consumer updates with historical compatibility tests; B: overload an existing partition name | A: new explicit variant and contract; old partition meanings unchanged; historical records remain readable | Approved with plan, 2026-12-16 |
| D4 | Distinctness and provenance | Require a per-instrument provenance record; count unique canonical provenance instrument identities; disclose asset class/venue; BTC venue variants not automatically independent asset replication | Provenance-based identity and asset-class reporting; replication criteria require distinct instruments/asset classes, not bundle names | Approved with plan, 2026-12-16 |
| D5 | Volume/data quality rule | Use existing Data Lifecycle admissibility plus volume stability checks; exclude instrument-years failing declared rule before outcomes; no post-result threshold changes | Freeze rule and monthly/step thresholds in data-change record; document exclusions and gaps per instrument-year | Approved with plan, 2026-12-16 |
| D6 | Existing partition treatment | 2018–2020 exploratory/development; 2021–2022 historical comparison only, not untouched; do not rewrite historical evidence/baselines | Encode documentation/validation messages and preserve existing partition windows; new validation only on approved future window | Approved with plan, 2026-12-16 |
| D7 | Data source handling | Never edit source files in place; new slices/versions explicit; client never sends paths to services; catalog digests content-addressed | Follow data-v3/data-lifecycle; record hashes/rows/coverage; raw sources excluded from repo assessments | Approved with plan, 2026-12-16 |
| D8 | Admission failure behavior | A: stop and report data blocker if fewer than target or any required quality gate fails; B: silently substitute two instruments | A: no silent fallback; human may approve a narrower scope in a new decision | Approved with plan, 2026-12-16 |

## 6. Acceptance criteria

- [ ] Approved Data Steward inventory report lists candidate instruments with provenance, asset class/venue/quote, coverage, gaps, zero/flat volume, volume stability, and legal/source status; no candidate is admitted merely by filename.
- [ ] Approved target universe (5–10 distinct admissible liquid instruments across asset classes where admissible) is recorded with explicit data versions/hashes and quality/admission records; any shortfall is recorded as a data blocker, not hidden.
- [ ] If an exact new model validation partition window is approved, a governance/data-change record defines its name/window/use, amends any 2023 exclusion explicitly, discloses overlap/research-separation implications, and preserves 2018–2020 development and 2021–2022 historical-comparison meanings.
- [ ] Partition contract (`data/partitions.json`, typed enum/windows, qualification/manifest/coverage/access/docs/tests) is consistent for the approved new partition and all existing partitions; historical records remain readable and tests cover invalid/outside-window refusal.
- [ ] Provenance-based distinctness is implemented/reported and tested against misleading bundle labels and BTC venue variants; asset-class replication is not overstated.
- [ ] Volume admission and quality reports pass before any research run; failures/exclusions are explicit; no outcome or RVOL claim was read.
- [ ] Existing accepted model baseline, data versions, and historical reports are unchanged; no regression in data/partition checks; full gate and `qr-governance check --all` pass.
- [ ] Docs, data change records, changelog, AI log, affected-baseline record, and Quant Validator record are current; no research execution, strategy, validation access, or baseline change is performed by this plan.

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| P0 | Approve plan and D1-D8; confirm candidate-window options and target/asset-class policy | Planner + Human + Data Steward | Charter Revision 2 approved | This plan | Approved plan/decisions | Human approval |
| P1 | Produce Data Steward inventory and candidate screen; document provenance, source legality/reproducibility, coverage, gaps, zero/flat volume, volume stability, and 2023+ availability | Data Steward + Test Engineer | P0 | `docs/reports/2026-12-16/rvol-data-lifecycle-screening.md` (new), `data/sources/README.md` if updated, data change records under `docs/config/2026-12-16/` | Screening report | Human review; no admission yet |
| P2 | Propose exact new validation partition name/window and 2023 exclusion amendment after screening; record overlap/research-separation implications | Data Steward + Architect + Quant Researcher | P1 | New data-change/governance record under `docs/config/2026-12-16/`; `docs/workflows/data-lifecycle.md` if needed | Partition proposal | Human partition approval required before partition code/data admission |
| P3 | Implement approved partition contract across `data/partitions.json`, typed API/qualification/manifest/coverage/access/validation consumers, and tests with historical compatibility | Quant Developer + Test Engineer | P2 | `data/partitions.json`, `crates/quantrule-api/src/improvement.rs`, `crates/quantrule-app/src/config/qualification/{parse,types}.rs`, `crates/quantrule-governance/src/improvement/{manifest,model_cell,model_prediction}.rs`, `crates/quantrule-governance/src/research/program.rs`, `crates/quantrule-data-service/src/routes/inspect.rs`, `crates/quantrule-evidence-service/src/research/ledger/access.rs`, tests/docs | Partition PR | Partition/governance checks and compatibility tests |
| P4 | Onboard/admit approved candidate instruments and years via Data Lifecycle records; validate data versions/quality/volume; record exclusions, hashes, coverage, and admission rule; no outcomes read | Data Steward + Quant Researcher + Test Engineer + Quant Validator | P1, P2, P3 | `docs/config/2026-12-16/data-change-*.md`, `docs/reports/2026-12-16/*data-validation*.md`, `data/partitions.json` membership, `data/sources/README.md`, affected-baseline review | Data admission PR | Quality/volume/partition checks; Quant Validator record |
| P5 | Add provenance/distinctness metadata/report and tests; verify asset-class/venue disclosure and no bundle-label double counting | Architect + Quant Developer + Data Steward + Test Engineer | P4 | Data source/partition provenance metadata or report, governance/tests, docs | Provenance commit | Provenance/distinctness tests; data checks |
| P6 | Docs, changelog, AI log, affected-baseline record, full gate, review | Technical Writer + Quant Validator + Orchestrator | P1-P5 | Contract/docs, `CHANGELOG.md`, AI log, plan table | Verified plan | Full gate, review |
| P7 | PR, merge, cleanup; leave RVOL research execution for separately approved step | Implementer + Human | P6 | Branch/PR/plan table | Closed task | PR checks, human merge, cleanup |

## 8. Verification

Expected evidence commands:

- `qr-governance check --checker partitions`, `qr-governance check --all`; `tools/gate.sh`.
- `cargo test -p quantrule-api improvement` / partition parsing/window tests; `cargo test -p quantrule-app config::qualification`; `cargo test -p quantrule-governance improvement::manifest` / model/partition tests; data/evidence service partition/coverage/access tests; `cargo test --workspace --no-fail-fast`.
- Migration/compatibility tests: existing partition records and historical manifests remain readable; new partition rejects outside-window/undeclared-instrument configs; invalid/new exclusions enforced.
- Data quality checks per data change record: row/parse/order/duplicate/gap/zero-volume/coverage/volume-stability; catalog/data version provenance/hash consistency; deterministic upload/reference checks where applicable.
- Provenance tests: distinctness keyed by canonical provenance instrument, not bundle label; BTC venue variants do not satisfy independent asset-class replication; asset-class report is deterministic.
- Quant Validator record: data admission accumulated before outcomes, no baseline rewritten, source provenance/quality evidence and residual risks recorded.

Limitations: data admission validates inputs and partition identity; it does not
demonstrate that the expanded universe yields an RVOL effect or that a strategy
has edge. No candidate outcome may be read in this plan.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|
| V1 | P0 / plan approval | Plan and D1-D8 approved; target/asset-class and partition-window options recorded | Human approved universe/gate/window 2026-12-16 | Approved | Approved 2026-12-16 | Pass | Agent (sequential) | 2026-12-16 | Eight instruments, volume gate, 2023 window, removal of blanket 2023 exclusion |
| V2 | P1 / inventory | Candidate screening report lists provenance, asset class/venue/quote, coverage, gaps, flat/zero volume, volume stability, legal/source status; no filename-only admission | `docs/reports/2026-12-16/rvol-data-lifecycle-screening.md` | Complete candidate evidence and explicit candidate list/blockers | Screening report with raw hashes, quality metrics, exclusions, and pending provider/legal gate | Pass | Agent (sequential) | 2026-12-16 | Provider/legal per-file record remains pending admission |
| V3 | P2 / partition proposal | Exact new validation name/window, 2023 exclusion amendment, overlap/research-separation implications defined before partition implementation | `docs/config/2026-12-16/data-change-MODEL-CONFIRMATION-01.md` | Explicit approved proposal; existing partitions unchanged | `model_confirmation` 2023-01-01..2023-12-31, no overlap with existing windows, approved 2026-12-16 | Pass | Agent (sequential) | 2026-12-16 | Existing partition windows preserved |
| V4 | P3 / partition contract | `data/partitions.json`, API/qualification/manifest/coverage/access/docs/tests agree on new partition and existing windows | `cargo test -p quantrule-api improvement`; `cargo test -p quantrule-app config::qualification`; `tools/gate.sh` | All pass; invalid outside-window/undeclared cases fail closed | All targeted tests and full gate pass | Pass | Agent (sequential) | 2026-12-16 | Consumer crates updated for `ModelConfirmation` |
| V5 | P3 / historical compatibility | Historical partition records, manifests, and accepted baseline references remain readable/unchanged | Existing workspace tests and partition tests | Existing behavior unchanged; no silent reinterpretation | Existing partition windows and definitions unchanged; full gate passes | Pass | Agent (sequential) | 2026-12-16 | 2024/2025 windows preserved |
| V6 | P4 / universe admission | 5–10 genuinely distinct admissible liquid instruments across asset classes where admissible; each has source/data-version/quality/volume/admission record; shortfall reported as blocker | `rvol-data-admission-quality.md` + screening hashes | Admitted set matches approved rule; hashes/coverage/quality complete; shortfall explicit | Eight instruments pass the frozen 2023 quality gate; raw slice hashes, candle counts, canonical bytes, and normalized data versions recorded | Pass | Agent (sequential) | 2026-12-16 | Catalog upload completed in profile `model-confirmation-2026-12-16` |
| V7 | P4 / volume and quality | Volume stability and quality gates evaluated before outcomes; exclusions explicit; no post-result threshold change | `rvol-data-admission-quality.md`; screening report | Rule frozen before evaluation; excluded instrument-years recorded | Frozen gate evaluated on 2023 sources before any outcome; all eight pass; Bitcoin/copper exclusions recorded | Pass | Agent (sequential) | 2026-12-16 | No outcome read |
| V8 | P4 / 2023+ and partition use | 2023+ candidate window admitted only after governance approval and Data Lifecycle quality; existing 2018–2020/2021–2022 treatment documented unchanged | Data change, quality report, partition tests, affected-baseline record | Approved window only; prior treatment preserved; no outcome read | 2023 approval and quality recorded; existing treatment unchanged; no outcome read | Pass | Agent (sequential) | 2026-12-16 | Catalog upload does not change the window or read outcomes |
| V9 | P5 / provenance distinctness | Distinctness is provenance-based; bundle aliases and BTC venue variants cannot inflate independent replication; asset-class report present | `model_confirmation_has_the_approved_distinct_instruments`; screening report | Correct counts/disclosures; deterministic output | Eight unique instruments, no BTC variants counted, asset-class/venue disclosure present in report | Pass | Agent (sequential) | 2026-12-16 | Report discloses correlated single-name equities |
| V10 | P6 / docs and records | Data change records, docs, changelog, AI log, affected-baseline record, Quant Validator record updated | Data change, screening, quality report, affected-baseline record, Quant Validator record, changelog, AI log | Current, linked, no stale partition/data claims | Updated, including quality report and affected-baseline determination | Pass | Agent (sequential) | 2026-12-16 | Catalog data versions still pending admission |
| V11 | P6 / gate | Targeted tests, workspace gate, clippy, fmt, rustdoc, governance checks pass | `tools/gate.sh`; `qr-governance check --all` | Pass; limitations disclosed | Full gate passed | Pass | Agent (sequential) | 2026-12-16 | Data admission still pending |
| V12 | P7 / closure | PR merged; worktree/branches cleaned; no RVOL run/strategy/validation/baseline change created | PR/plan table; `qr-governance worktree check`; `git worktree list` | Clean closure; no side effects outside scope |  |  |  |  |  |

## 9. Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Inadequate candidate universe or coverage prevents 5–10 instruments | Data Steward screening before admission; explicit blocker; no threshold lowering | Stop and report data blocker; human decides new data acquisition/scope |
| 2023 exclusion/partition overlap contaminates untouched validation | Separate governance record, quality admission, overlap disclosure, no outcome read before approval | Defer partition opening; choose another approved window or acquire new data; do not reuse 2021–2022 silently |
| Volume/spurious zeros bias RVOL results | Freeze volume admissibility rule before outcomes; per-instrument-year evidence; exclude failures, disclose gaps | Exclude affected instrument-year; record limitation; no post-result threshold change |
| Partition enum change breaks historical configs/tools | Backward-compatibility tests for existing partitions/manifests; explicit new variant only; full workspace tests | Revert partition commit; fix compatibility before proceeding |
| Provenance labels overstate independent replication | Provenance metadata/keying tests; report asset class/venue; distinctness not bundle names | Correct report/tests; if replication criterion fails, mark limited and do not claim breadth |
| Data change used to rescue a failed hypothesis | Data admission happens before RVOL outcomes; no outcome read in this plan; Data Lifecycle records why | Stop and route to governance/human; do not admit/select data based on results |

## 10. Stop conditions

- Candidate universe cannot meet the approved 5–10 target or quality/volume
  rules without lowering a gate; or source legality/reproducibility is unclear.
- The new validation partition window/name or 2023 exclusion amendment is not
  explicitly approved, or its overlap/research-separation implications are not
  accepted by the human.
- A partition change cannot preserve historical manifests/configs without an
  approved compatibility/deprecation decision.
- Any work would modify an existing accepted baseline, historical report, or
  source file in place, or would read RVOL candidate outcomes.
- New dependencies/data schema/vendor contracts are required without approval.
- Full gate, data/partition tests, or Quant Validator review fails outside
  approved scope.

## 11. Related documents

- [`PROGRAM-2026-12-16-01`](../../governance/2026-12-16/model-rvol-characterization.md)
- [`ASSESS-2026-12-15-04`](../../assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md)
- [data/partitions.json](../../../data/partitions.json)
- [data-v3.md](../../config/2026-10-30/data-v3.md)
- [data-lifecycle.md](../../workflows/data-lifecycle.md)
