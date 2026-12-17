# AI Transparency Log — Close Multi-Model Implementation Gaps

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `close-multi-model-gaps`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/close-multi-model-gaps.md`
- Branch: `fix/close-multi-model-gaps`

## Intent and boundary

Close implementation-level contract, governance, provenance, strategy-baseline,
and record consistency gaps from the read-only audit. No claim or baseline is
accepted, no confirmation data is opened, `model:price-core@2026-12-13` is not
changed, and no release or production migration is performed.

## Implemented

- Updated claim counts and stale doc statements; approved the choppiness narrow
  ADR and D6 allocation contract per the human instruction; recorded the
  sequential same-agent Quant Validator procedure review; corrected the trend
  preregistration cohort to BTCUSDT 2018–2020 and EURUSD 2018–2019 and marked
  the ten trend cells preregistered pending development; updated merged plan
  statuses.
- Added `model-contracts` governance checker for four schema responsibilities,
  derived indicator/event/claim ownership, and complete claim relationship
  registry coverage; registered it and updated the checker count.
- Strengthened `ResearchProgrammeVersion`, `ResearchProbe`, and evidence
  validation; added accepted-baseline validation for strategy selection and
  multi-model strategy stage submission, with regression fixtures.
- Corrected canonical input provenance to use per-row `timeframe_secs` for
  `bar_end`/`available_at`; added panel `available_at`/`staleness_secs` columns
  and per-source canonical metadata with exact-staleness/no-forward-fill policy.
- Added model-service reuse of a complete already-published bundle manifest
  before recomputation; the cache identity and manifest key remain the existing
  content-addressed contract.

## Verification and evidence

Observed 2026-12-17: `cargo test -p quantrule-governance --lib model_contracts`
passed; `cargo test -p quantrule-research -p quantrule-api` passed (214 tests);
`cargo test -p quantrule-app artifact::model_bundle::domain_tests` passed (7
tests); `cargo test -p quantrule-evidence-service --test models --test
governance --test stages` passed (26 tests); `cargo test -p
quantrule-model-service` passed (39 tests); `tools/gate.sh` passed full
(workspace tests, fmt, clippy `-D warnings`, rustdoc, governance check, web
335 tests, vite build). No independent Quant Validator or external review was
performed.

## Learning

- The immutable validation history cannot be rewritten to add contract fields;
  the contract checker validates the four schema responsibilities and the
  separate relationship registry while the v3 claim history remains byte-stable.
- Baseline references can be checked against the accepted evidence ledger at
  the service boundary, but no domain baseline yet exists; synthetic test
  baselines must be seeded in the fixture.
- Multi-model orchestration/worker fan-out, cache reuse, research probe
  execution, acceptance-to-strategy propagation, research outcomes, release,
  and dossier remain gated or unimplemented and are reported as remaining gaps
  rather than fabricated.
