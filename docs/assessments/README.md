# Assessments

- Status: Current; approved 2026-12-14; dated layout 2026-12-15
- Workflow: [`expert-assessment.md`](../workflows/expert-assessment.md)
- Contract: [`AGENTS.md`](../../AGENTS.md) section 5
- Claim type: record index; no model, strategy, or edge claim

This folder holds self-contained expert assessment dossiers and the experts'
diagnoses. Both are always stored in Markdown and PDF. The Markdown is the
authoritative text; the PDF is generated from it by
`qr-governance assessment build` or `render`.

## Layout

Each assessment lives under its UTC date folder, with the dossier and diagnosis
as sibling directories. The folder date matches the `ASSESS-YYYY-MM-DD-NN` ID.

```text
docs/assessments/
  README.md
  <YYYY-MM-DD>/
    dossier/
      ASSESS-YYYY-MM-DD-NN.briefing.md
      ASSESS-YYYY-MM-DD-NN.manifest.json
      ASSESS-YYYY-MM-DD-NN.md
      ASSESS-YYYY-MM-DD-NN.pdf
    diagnosis/
      ASSESS-YYYY-MM-DD-NN.md
      ASSESS-YYYY-MM-DD-NN.pdf
```

A dossier is a frozen snapshot. It copies every included document, code file,
test, config, registry, and report in full into one merged Markdown and PDF;
references are not a substitute. The manifest records the snapshot commit,
included files and hashes, exclusions, and output paths.

## Diagnosis contract

- The diagnosis `.md` file is the authoritative transcription. Preserve the
  expert's technical content; add only a short metadata header (assessment ID,
  expert name/role when supplied, date received, source format).
- The diagnosis `.pdf` is generated from the Markdown with
  `qr-governance assessment render --md <md> --pdf <pdf>`.
- The manifest status moves to `answered`; the diagnosis is then triaged into
  the owning workflow (Audit, Refactor, Requirements & Design, Model Research,
  Strategy Research, Portfolio Research, Data Lifecycle, or an ADR).
- The workflow creates no findings and changes no system behaviour.

## Assessments

| ID | Date folder | Subject | Audience | Snapshot commit | Dossier | Diagnosis |
|---|---|---|---|---|---|---|
| `ASSESS-2026-12-14-01` | `2026-12-14` | `model:price-core@2026-12-13` | `quant` | `241fc16dd1da290f946c470c0a8b5d9e52cf61a5` | `2026-12-14/dossier/ASSESS-2026-12-14-01.md` / `.pdf` | answered: `2026-12-14/diagnosis/ASSESS-2026-12-14-01.md` / `.pdf` |
| `ASSESS-2026-12-15-01` | `2026-12-15` | `model:price-core@2026-12-13` — ten-premise campaign and underpowered `CELL-10` validation | `quant` | `0d10c860ad4e220f4cf81622230997a66e2a5141` | `2026-12-15/dossier/ASSESS-2026-12-15-01.md` / `.pdf` | superseded by `ASSESS-2026-12-15-02` |
| `ASSESS-2026-12-15-02` | `2026-12-15` | `model:price-core@2026-12-13` — hundred-premise campaign, three magnitude candidates, no validated baseline | `quant` | `2ad6e761211eebd49926b91e1ea0e69745bc0909` | `2026-12-15/dossier/ASSESS-2026-12-15-02.md` / `.pdf` | superseded by `ASSESS-2026-12-15-03` |
| `ASSESS-2026-12-15-03` | `2026-12-15` | `model:price-core@2026-12-13` — validated magnitude claims `CELL-15`/`CELL-57`, retired `CELL-52`, baseline decision | `quant` | `ef7657d8e84cc0e3066e0a05f30bb440c65bcbd3` | `2026-12-15/dossier/ASSESS-2026-12-15-03.md` / `.pdf` | superseded by `ASSESS-2026-12-15-04` |
| `ASSESS-2026-12-15-04` | `2026-12-15` | `model:price-core@2026-12-13` — all post-reset model evidence and accepted baseline `MODEL-2026-12-15-01` | `quant` | `9026f853f70098fffc99dcfc5588f1076eb6fad5` | `2026-12-15/dossier/ASSESS-2026-12-15-04.md` / `.pdf` | answered 2026-12-16: `2026-12-15/diagnosis/ASSESS-2026-12-15-04.md` / `.pdf` (AI-assisted, human-designated authoritative) |
| `ASSESS-2026-12-15-05` | `2026-12-15` | `strategy:rvol-expansion-follow@2026-12-15` — first post-baseline strategy development on `strategy_dev` (15 cells; no edge) | `quant` | `9026f853f70098fffc99dcfc5588f1076eb6fad5` | `2026-12-15/dossier/ASSESS-2026-12-15-05.md` / `.pdf` | awaiting expert diagnosis (`draft`) |
| `ASSESS-2026-12-16-01` | `2026-12-16` | `model:price-core@2026-12-13` / RVOL candidate `model:price-core@2026-12-16` — post-closeout model evidence, registry v3, typed strategy, data admission, and RVOL `no_edge` closeout | `quant` | `247bb42cce3621af45127334209c069587804fb2` | `2026-12-16/dossier/ASSESS-2026-12-16-01.md` / `.pdf` | answered 2026-12-16: `2026-12-16/diagnosis/ASSESS-2026-12-16-01.md` / `.pdf` (human-supplied, designated authoritative) |
| `ASSESS-2026-12-19-01` | `2026-12-19` | `model:price-core@2026-12-13` frozen / 15 executable candidate domain models — multi-model gap closure 2: synchronized contracts, programme version 3 full-search correction, committed result evidence, cache identity, property evidence, and 15-model tests | `full` | `7ee90d22b1efa671b18e7c5d08d521b58346290d` | `2026-12-19/dossier/ASSESS-2026-12-19-01.md` / `.pdf` | draft; no external expert send or diagnosis |
| `ASSESS-2026-12-19-02` | `2026-12-19` | `model:price-core@2026-12-13` frozen / 15 executable candidate domain models — multi-model final closure: 129-prior-cell / 887-opportunity search-space correction, ledger v2, migration 0042, evaluator and provenance hardening, verification evidence, and final fresh-context review approval | `full` | `d3232ea0a26060635e0e314bb4856ec28602c9b4` | `2026-12-19/dossier/ASSESS-2026-12-19-02.md` / `.pdf` | draft; built and verified; no external expert send or diagnosis |
| `ASSESS-2026-12-21-03` | `2026-12-21` | QuantRule front end after workstation remediation — every GUI screen/tab/detail/overlay and primary state, 112-screenshot atlas, 104-command CLI view model, feature-parity evidence, and known enforcement limits | `cs-architecture` | `4b72237a946295d3e6bb7713eab43442691c0453` | `2026-12-21/dossier/ASSESS-2026-12-21-03.md` / `.pdf` | answered 2026-12-21: `2026-12-21/diagnosis/ASSESS-2026-12-21-03.md` / `.pdf` |
| `ASSESS-2026-12-21-04` | `2026-12-21` | QuantRule front end finalization — restored per-request client-contract enforcement ahead of auth, compact narrow masthead, single-label lookup forms, 114 content-asserted screenshots, and dashboard/CLI parity evidence | `cs-architecture` | `5fb6b23ca5012c5814bcc19ad1d313f234df1e18` | `2026-12-21/dossier/ASSESS-2026-12-21-04.md` / `.pdf` | draft; awaiting review and diagnosis |
| `ASSESS-2026-12-22-01` | `2026-12-22` | QuantRule front end — every GUI screen/tab/detail/form/dialog/overlay and primary state in a 184-screenshot atlas, the 104-command CLI view surface, and feature-parity enforcement at snapshot `8a00ddfa` | `cs-architecture` | `8a00ddfae278bdb461e98ae2763938fc90c7730f` | `2026-12-22/dossier/ASSESS-2026-12-22-01.md` / `.pdf` | answered 2026-12-22: `2026-12-22/diagnosis/ASSESS-2026-12-22-01.md` / `.pdf` |
| `ASSESS-2026-12-18-01` | `2026-12-18` | `model:price-core@2026-12-13` frozen state / 15 executable candidate domain models — `PROGRAM-2026-12-17-01` 150-premise no-edge closure, WP6 independent verification, and Phase 7 no-migration decision | `full` | `fc0f423313132e001a321ffd1bb12a277d3dc752` | `2026-12-18/dossier/ASSESS-2026-12-18-01.md` / `.pdf` | human-reviewed/accepted 2026-12-19 (`docs/governance/2026-12-19/final-closure-decision-addendum.md`); awaiting optional expert send/diagnosis (`draft`) |

| `ASSESS-2026-12-23-01` | `2026-12-23` | QuantRule model layer — 16 candidate domain models, the many-indicators-per-model and many-models-per-strategy architecture, and all model-tier evidence through the 2026-12-23 20-premise-per-model exploratory screen | `quant` | `43813992e42d47cdb76b40784b0f371c40097849` | `2026-12-23/dossier/ASSESS-2026-12-23-01.md` / `.pdf` | answered 2026-12-23: internal AI-assisted diagnosis by ChatGPT (OpenAI), no external expert, external review pending — `2026-12-23/diagnosis/ASSESS-2026-12-23-01.md` / `.pdf` |
| `ASSESS-2026-12-23-02` | `2026-12-23` | QuantRule login and authentication — passwordless email accounts, one-time links and codes, browser/CLI/agent sessions, user-owned profiles, retention, legacy token-mode boundary, and CLI/GUI parity with a 30-figure atlas | `security` | `f0c62d4d5c0e5591dd5825c769f48e65e3299af7` | `2026-12-23/dossier/ASSESS-2026-12-23-02.md` / `.pdf` | answered 2026-12-23: human-supplied expert diagnosis — `2026-12-23/diagnosis/ASSESS-2026-12-23-02.md` / `.pdf`; awaiting human triage |

## Records

| Field | Rule |
|---|---|
| ID | `ASSESS-YYYY-MM-DD-NN`; assigned once, never reused |
| Date folder | `docs/assessments/<YYYY-MM-DD>/`, matching the ID date |
| Dossier | `docs/assessments/<YYYY-MM-DD>/dossier/ASSESS-<id>.*` |
| Diagnosis | `docs/assessments/<YYYY-MM-DD>/diagnosis/ASSESS-<id>.*` |
| Status | `draft`, `sent`, `answered`, `closed`, `superseded` |
| Verification | `qr-governance check --checker assessments` |
