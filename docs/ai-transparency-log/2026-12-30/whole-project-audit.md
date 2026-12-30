# Whole-Project Audit — AI Transparency Log

- Date: 2026-12-30 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash 1214) with four read-only background review passes (docs/workflows, engines/contracts, services/security, clients/parity)
- Work item: fresh whole-project audit; output `docs/audits/2026-12-30/whole-project-audit.md`
- Claim type: audit record; no model, strategy, or edge claim

## Intent and boundary

Run a new read-only whole-project Audit Workflow pass over the current `main`
tree (`0202aa99`) without consulting prior audit, assessment, refactor, or
execution-plan records as evidence. The boundary was repository inspection,
governance checks, targeted shell/git/jq evidence collection, and writing the
draft audit record and this transparency log; no code, tests, contracts, issues,
or PRs were modified and no commits were made.

## Verification and evidence

- `cargo run --quiet -p quantrule-governance -- check --all` → `governance check ok` (exit 0).
- `qr-governance check --all --root ...` after writing the audit → `governance check ok`.
- `cargo test -p quantrule-governance --quiet` → 522 unit/integration tests plus 27 test binaries, 0 failed.
- `cargo fmt --all -- --check` → exit 0.
- `tools/tooling-checks.sh` → `tooling checks ok`.
- Reproduced the private-key checker nested-`pki` gap on a temp root: `other/server.key` reported, `deploy/v3/pki/server.key` ignored.
- Verified code/doc findings by direct `file:line` inspection and `jq`/`git` commands recorded in the audit document.

## Learning, rejected or corrected suggestions

- The four helper passes proposed many findings; each was re-checked against
  the current tree before inclusion. Weak or ambiguous observations (for example
  the Tauri retirement table wording and duplicate `history.md` links in the
  deprecation workflow) were rejected to keep the record focused on verified
  defects.
- An initial draft contained unescaped Markdown table pipes and a stray drafting
  typo; both were corrected before the final check.
- The critical v3 Host-gate finding was retained after confirming the rendered
  v3 gateway fixture has neither `QR_ALLOWED_HOSTS` nor `QR_PUBLIC_URL` and the
  Traefik router forwards the `quantrule.dev` Host header.
- Limitations are recorded in the audit document: full workspace tests, clippy,
  rustdoc, Bun suites, composed, multi-host, and lab/HA tiers were not run.
