# Whole-Project Audit — AI Transparency Log

- Date: 2027-01-01 (UTC)
- Work item: fresh whole-project audit
- Audit document: `docs/audits/2027-01-01/whole-project-audit.md`
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)

## Intent and boundary

- The human requested a new, comprehensive read-only audit of the current
  repository (documents, README, tests, code, tooling, deployment) without
  consulting earlier audit documents, producing a dated audit document under
  `docs/audits/2027-01-01/`.
- Work was performed on branch `docs/audit-whole-project-2027-01-01` in the
  dedicated worktree based on `main` commit `c0346d85`.
- Audit stage boundary was preserved: no code, test, issue, or pull request was
  modified. Only the audit document and this transparency log were written; no
  commit, push, PR, merge, release, or deployment action was performed.
- Earlier audit documents were not used as evidence. Broad repository searches
  could surface historical filenames or incidental text, but every recorded
  finding was derived from the current tree, reproduced from code or commands,
  and checked against current contracts.

## Verification and evidence

- Baseline checks executed:
  - `cargo fmt --all -- --check` — passed.
  - `cargo run -p quantrule-governance -- check --all` — `governance check ok`.
  - `bash tools/tooling-checks.sh` — passed.
  - `bash tools/gate.sh` — exit 0, `gate passed: full`; Rust tests, clippy,
    rustdoc, governance, tooling, 398 Bun tests, svelte-check, and Vite build
    passed.
- Targeted reproducibility probes executed:
  - `cargo run --quiet -p quantrule-governance -- gate plan --files
    docs/model/2027-01-06/price-core.md --root .` — `mode: docs`;
    the same command for `docs/model/2027-01-05/price-core.md` — `mode: full`.
  - `cd apps/web && bun -e 'import { formatInteger, formatDecimal } from
    "./src/lib/format.ts"; console.log(formatInteger(1.9)+"d",
    formatDecimal(10000,2), formatDecimal(1.5,3));'` — `1d 10,000 1.5`.
  - Generated-fixture size probe with `awk` over
    `target/gate/tmp/report-spec-isolation/isolation-rsi/model/readings.csv`:
    2,612-byte header, 260 rows, 1,516.3-byte mean row, 397,112 bytes total.
  - Read-only code inspection of gateway deadlines, event/model caps, client
    routing bindings, model readings/events, deploy DR scripts, queue/auth
    tooling, and service readiness.
- Three parallel read-only investigative passes were run inside the same
  OpenCode session (Rust engines/model; services/gateway/security/tooling;
  clients/docs). Their candidate findings were re-read against current files
  and only verified findings were included; unconfirmed or duplicate candidate
  items were excluded or combined.
- The audit document contains 26 findings (2 Critical, 13 Major, 11 Minor), each
  with a table row and a detail block; `qr-governance check --all` passed after
  the document and this log were written.
- Limitations stated in the audit: composed, multi-host, HA, and live DR lab
  tiers were not executed; capacity estimates use documented reference figures
  and a generated fixture sample rather than a live full-year run; model and
  deployment findings are code-path findings awaiting remediation tests and,
  where model behavior changes, the Quant Researcher/Developer/Validator route.

## Learning

- The full gate's green result does not cover every contract boundary: the
  change-scope classifier can skip Rust jobs for the current model contract
  when the hard-coded path list names an earlier edition, and new routes can
  miss the hand-maintained deadline allowlist.
- A single authoritative route/deadline and browser-command route table would
  prevent several recurring drifts (gateway deadlines, palette/help navigation,
  metric formatting, and `history` defaults) better than duplicated lists.
- Model findings require a contract-first decision and a new frozen model
  edition for behavior changes; they are recorded as audit findings, not fixed
  here. Capacity and null/event semantics need explicit regression tests at the
  exact boundary (zero-range bar, opposite-kind confirmed pivot, >100,000-row
  event inspection, >128 MiB readings artifact).
- Proposed findings that lacked a clear current-tree invariant or reproducible
  path were not recorded as defects; no test result was invented, and the
  distinction between executed checks and code-reading evidence is recorded in
  the audit limitations section.
