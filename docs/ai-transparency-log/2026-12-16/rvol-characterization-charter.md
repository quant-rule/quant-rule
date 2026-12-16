# RVOL Characterization Diagnosis and Charter — AI Transparency Log

- Date: 2026-12-16 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `ASSESS-2026-12-15-04` diagnosis and `PROGRAM-2026-12-16-01` proposed charter
- Claim type: record-keeping; no model, strategy, or edge claim

## Intent and boundary

The human supplied the diagnosis text for `ASSESS-2026-12-15-04`, designated it
authoritative, and approved phase-one scope: archive the diagnosis and produce a
proposed formal model-change research charter for RVOL characterization. The
human explicitly identified the diagnosis as AI-assisted and human-designated
authoritative, not an independent external quantitative review. The agent
transcribed the diagnosis without changing its technical wording, rendered the
PDF, marked manifest `ASSESS-2026-12-15-04` as `answered`, and wrote the proposed
charter `docs/governance/2026-12-16/model-rvol-characterization.md`.

No model code, strategy code, test, registry migration, data ingestion,
research run, validation access, or baseline change was performed. The charter
is `Proposed` and explicitly authorizes no implementation or execution.
`ASSESS-2026-12-15-05` remains `draft` awaiting a separate diagnosis.

## Implemented and verified

| Item | Observed |
|---|---|
| Diagnosis Markdown | `docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.md`; metadata header records AI-assisted, human-designated authoritative provenance and received date 2026-12-16 UTC |
| Diagnosis PDF | `qr-governance assessment render` rendered `docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.pdf` |
| Assessment records | `ASSESS-2026-12-15-04` manifest status changed to `answered`; `docs/assessments/README.md` and `docs/assessments/2026-12-15/diagnosis/README.md` updated |
| Proposed charter | `docs/governance/2026-12-16/model-rvol-characterization.md` defines 26 primary claims across experiments A–E, 15m/1h only, 2023+ candidate validation subject to data admission, ≥100,000 deterministic draws, dependence-aware inference, count-only feasibility plus statistical power gates, Bonferroni correction, acceptance, retirement, stop rule, and frozen baseline reference |
| Revision 2 | Human review returned the charter for targeted revision; Revision 2 records the native RV5 lookback/portability distinction, exact D segment formulas and 40-bar stride, tightened B matching and C interaction interpretation, frozen cluster/block/permutation/bootstrap/PRNG/confidence conventions, count-only feasibility vs statistical power separation, and removal of typed strategy consumption as a prerequisite for model-only characterization; change history is in §13; status remains `Proposed` awaiting human acceptance |
| Approval | Human instruction 2026-12-16 (`aproved proceed`) accepted Revision 2 as a research specification; no execution is authorized until separate implementation plans are approved and verified |
| Proposed plans | Four separate `Proposed` execution plans created under `docs/execution-plans/2026-12-16/` for typed strategy consumption, immutable claim registry, inference/evidence tooling, and data lifecycle/additional years; each awaits its own human approval and authorizes no implementation |
| Registries | `docs/improvement/programmes.md` lists Revision 2 as approved research specification with implementation plans pending and no active programme; `CHANGELOG.md` updated |
| Checker | `qr-governance check --all` run after updates (see final verification) |

## Learning

- The diagnosis's recommended 4-hour timeframe was deferred by the human; the
  charter is limited to 15m and 1h and preserves the 1h model ceiling.
- The human chose additional years (2023 onward as a candidate new independent
  validation partition) rather than only additional instruments; that data and
  partition work remains a separate Data Lifecycle governance change.
- The charter's 26-cell family and proposed minimum effects are a proposal for
  human review; no claims file, configs, or research run were created.
