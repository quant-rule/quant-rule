# AI Transparency Log — living documentation consistency pass

- Date: 2026-12-07 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash)
- Work item: living documentation consistency pass; no issue or execution plan
- Boundary: documentation only; no code, contract, release, or historical record changed.

## Intent and boundary

The human asked whether `docs/README.md` and every Markdown file are current and
consistent with the code, and to fix the drift. The agent audited the living
documentation against the workspace, the client contract, the Compose file, the
crate list, the registry, the model contract, and the current release. Historical
records (audits, refactors, execution plans, AI logs, reports, release notes,
ADRs, and dated improvement evidence) were read as history and not rewritten.

## Changes

- Corrected the client count to 98 in the README status,
  `docs/architecture/client.md`, `apps/web/README.md`, and `docs/model/README.md`.
- Recorded the human decision that multi-user accounts are current and remote
  accounts over HTTPS are supported: added
  `docs/adr/2026-12-07/remote-accounts-client-boundary.md`, amended
  `ADR-PC-001`, and updated `README.md`, `docs/architecture/user-journey.md`,
  `docs/architecture/deployment.md`, `docs/architecture/services.md`,
  `docs/architecture/security.md`, `docs/architecture/kata.md`,
  `docs/architecture/ha.md`, `docs/architecture/multi-host.md`,
  `docs/architecture/README.md`, `docs/manual/08-operations.md`,
  `docs/manual/13-client-access.md`, `docs/manual/14-multi-host.md`,
  `docs/manual/15-ha-deployment.md`, `docs/manual/agent-runbook.md`,
  `docs/config/2026-12-04/accounts.md`,
  `docs/config/2026-11-25/support-and-licence.md`,
  `docs/config/2026-11-25/research-readiness.md`,
  `docs/config/2026-11-24/reference-topologies.md`,
  `docs/config/2026-11-23/ingress.md`, `deploy/multi-host/README.md`,
  `docs/tutorials/2026-11-12/03-remote-compute.md`, and
  `docs/model/README.md`.
- Kept token mode as the legacy same-host/lab path and open mode loopback-only.
- Corrected the tutorial commands and expected output: `run fetch` instead of the
  retired bundle route, `canonical digest`, and v1.9.3 with ten containers in the
  end-to-end tutorial.
- Marked the retired local data tools and stores historical in
  `data/*/README.md`, and moved `improvement/` and `simulation/` out of the
  current workspace.
- Corrected the current model contract (M1.3), the SR10 status, the research
  programme status, the current research-artifact command count, the
  research-route count, the one-call exceptions, and the `/operations`
  last-cleanup wording.
- Added the missing registry and prompt kinds and the historical analytics kind
  to `docs/README.md`.
- Fixed stale cross-references: the quant role map now points to M1.3 and the
  model manual; the manual chapter order and tutorial count are corrected.

## Verification and evidence

- `qr-governance check --all` — `governance check ok`.
- `qr-governance contract check` — `contract ok: 98 commands, 131 views, 48 errors`.
- `tools/gate.sh --changed main` — `gate passed: full` (fmt, clippy with
  `-D warnings`, workspace tests, rustdoc, governance check).
- `git diff --check` — clean.

## Learning

- The governance checker catches links, counts, terms, the programme boundary,
  and the generated command tables, but it does not catch a stale state described
  as current (for example the retired bundle route, the 46/94-command counts, or
  a second-machine journey). Those needed a manual read against the code and the
  accepted ADR.
- `config/`, `data/`, `deploy/`, and `docker/` paths classify as full-gate
  changes even when only a README changes; the full gate was run for that reason.
- The human approved the diff on 2026-12-07; this change is committed locally.
  No push, pull request, merge, tag, release, or deployment was performed.
