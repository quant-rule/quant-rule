# AI Transparency Log — 2026-12-04 — Docs and Code Alignment Audit

- Date: 2026-12-04 (UTC)
- Tool: OpenCode agent; model DeepSeek V4.1 Flash 1017
- Work item: `AUDIT-2026-12-04-docs-code-alignment`
- Audit record: [`docs/audits/2026-12-04/docs-code-alignment-audit.md`](../../audits/2026-12-04/docs-code-alignment-audit.md)
- Approved remediation plan: [`docs/execution-plans/2026-12-04/docs-code-alignment-audit.md`](../../execution-plans/2026-12-04/docs-code-alignment-audit.md)

## Intent and boundary

The human asked for the Audit Workflow to be run across the whole program so
that the README and docs are aligned with the code, and the code's documented
surfaces are aligned with the README and docs. The first pass was read-only
with respect to the program: no product code, test, issue, pull request,
release, or configuration change was made. The only files created were this
log and the audit record. The human then approved the audit; the Planner pass
re-read every finding, found none stale or duplicate of a prior audit,
published the audit with all ten findings `Triaged`, and wrote a `Proposed`
remediation plan. No fix has been implemented.

## What was examined

- Repository state: `git status --short --branch` (clean, `main` at
  `dc654fd54245aaf1ebc20e7f1d75e42df4e89bbe`), `git worktree list`, and the
  recent history.
- The living documentation set: `README.md`, `AGENTS.md`, `docs/README.md`,
  `docs/architecture/`, `docs/manual/`, `docs/workflows/`,
  `docs/model/2026-11-10/`, the current `docs/config/2026-11-2*` contracts,
  `docs/registry/`, `docs/roles/`, and `tools/README.md`.
- The code-side surfaces those documents name: the workspace manifest, the
  shell command registry and help, the gateway and service route tables, the
  Compose services and PKI bootstrap, the Dockerfile binaries, the model
  registry JSON, the browser package manifest, the shell storage and token
  modules, and the programme-boundary ADR.
- Historical audits, plans, AI logs, release notes, refactor records, and the
  deletion/history registries were read only as history. Their references to
  deleted paths are intentional and were not treated as current claims.

## Planner pass

The human approved the audit. The Planner re-read each of the ten findings
against `dc654fd5` and confirmed the evidence. None is `Stale` or `Duplicate`.
The nearest prior findings are different defects in the same files:
`AUD-2026-11-29-23` (chapter 13 section shape), `AUD-2026-11-30-27` (`make pki`
key check), `AUD-2026-12-03-25` (client-conformance view count), and
`AUD-2026-12-03-11` (AGENTS improvement-run format). The Planner published
`AUDIT-2026-12-04-docs-code-alignment` with all ten findings `Triaged`, wrote
the remediation plan, and created fix issues #1425–#1428 after the human
approved it. Execution moved the findings to `In progress`.

## Execution pass

The human approved the plan. The Planner created four fix worktrees and the
implementer applied the changes:

- **W1 #1426**: the Windows quick start now runs `tools/secrets.sh`,
  `tools/pki.sh`, the build, the image-id capture, and `up -d --wait`; manual 13
  and the agent runbook state the same-host client and profile-only storage.
- **W2 #1425**: the README maps all 19 workspace crates; `http-api.md` has
  `GET /runs/{id}/compare`; the simulation count is ten research routes; the
  `/operations` summary and the matching API, shell, and simulation code doc
  comments say the last cleanup; `contract generate --write` and
  `contract check` pass.
- **W3 #1427**: shell help names `QUANTRULE_TOKEN_FILE` and
  `QUANTRULE_CA_CERT` and states the token precedence; the new shell test passes
  and the baseline has zero occurrences of both strings.
- **W4 #1428**: no living doc says "unsupported in the next release"; AGENTS
  names v1.8.0 as current and the run contract as the current research contract;
  `docs/analytics/` remains history.

The records and fixes are committed on five branches: `15e0951e` (audit, plan,
AI log), `e0970087` (W1), `f12c193b` (W2), `1d698d9b` (W3), and `a765f99f`
(W4). The branches are pushed and the PRs are open: #1429 (records), #1431
(W1), #1432 (W2), #1430 (W3), and #1433 (W4). No PR is merged. The ten findings
are `In progress`, not `Fixed` or `Verified`. V02 (the Windows live run) is
`Blocked`; V10 and V13 are `Pass`; V12, V14, and V15 remain `Pending`.

## Verification and evidence

Commands actually run and the observed results:

| Command | Observed |
|---|---|
| `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| `qr-governance check --all --root <worktree>` after the audit was published and the plan written | `governance check ok` |
| `cargo run -q -p quantrule-governance -- contract check` | `contract ok: 82 commands, 107 views, 37 errors` |
| `jq -r '.commands | length' contracts/client-surface.json` | `82` |
| Generated README command table row count | `82` |
| Generated manual command reference row count | `82` |
| `jq '{indicators:(.indicators|length),events:(.events|length)}' docs/registry/indicators.json` | `49` indicators, `150` events; all 150 events have status `active` |
| `jq '{claims:(.claims|length)}' docs/registry/validation.json` | `199` claims |
| Compose service count and one-shot split | 16 services: 10 long-running, `pki-init`, `db-bootstrap`, and four `*-migrate` jobs |
| Dockerfile service build | seven `qr-*` service binaries |
| Workspace members | 19 crates; the README repository table now lists all 19 after the W2 fix |
| W1 governance | `qr-governance check --all --root <W1>` | `governance check ok`; `deployment.md` at its 170-line cap |
| W2 governance and contract | `qr-governance check --all --root <W2>`; `contract generate --write`; `contract check` | `governance check ok`; `contract ok: 82 commands, 107 views, 37 errors` |
| W3 governance and help test | `qr-governance check --all --root <W3>`; `cargo test -p quantrule-shell the_help_names_the_token_file_and_private_ca`; `cargo fmt --all -- --check` | `governance check ok`; 1 test passed; fmt clean; baseline had 0 occurrences of both variables |
| W4 governance | `qr-governance check --all --root <W4>` | `governance check ok` |
| Shell dependency check | `quantrule-shell` depends on `quantrule-api` plus `serde_json` and `ureq`, no engine |
| `apps/web/package.json` | Svelte `^5.19.0`, Bun scripts, Vite |
| `data/partitions.json` | matches the AGENTS partition table; 2023 excluded |
| Living-doc inline code path scan | no missing current code path beyond the historical/deletion references noted in the audit |
| Module-map path existence check | all named current gateway, service, runtime, and shell paths exist |
| Shell storage code read | `profile.rs` stores one profile id; `token.rs` says the token is never shell state |

The audit record lists the full finding evidence. The two Major findings were
static code-read results. The off-host client statement is corrected and
checked. The Windows doc is corrected, but the live Windows/WSL run is
`Blocked`, so `AUD-01` is not `Fixed` until that run passes or the human records
a dated exception.

## Learning, corrections, and rejected suggestions

- **Corrected during the pass:** an early path scan flagged deleted
  `crates/quantrule-model/src/axes/*`, `crates/quantrule-shell/src/chart/*`, and
  `config/v5-swing/*` paths. Reading the surrounding files showed they are
  deliberate entries in `docs/registry/deletion-manifest.*`,
  `docs/registry/history.md`, and historical plans. Those are not current
  documentation defects, so they were excluded. The audit records why.
- **Verified before keeping:** the "four dashboards including Backup & DR"
  claim was checked against the dashboard JSON. The Backup & DR row is a panel
  in `ha-matrix.json`, not a fifth dashboard, so the claim was not recorded as a
  defect.
- **Verified before keeping:** the 49/150/199 model registry numbers and the
  38-rule/F01..F17 observability numbers were checked against the registry and
  the generated alert-rule fixture. They matched; only the simulation endpoint
  count did not.
- **Corrected severity:** the client credential-storage claim was initially
  considered a security finding. The code shows the shell is safer than the
  document (it stores no token or URL), so the finding is recorded as a Minor
  documentation defect, not a secret-exposure defect.
- **Not executed:** Windows, the browser suite, the composed and HA tiers, and
  the model/strategy research contracts. The full gate on the W3 branch was
  started; its result is recorded in the plan. The Windows finding is proven from
  the `pki-init` and Compose dependency paths, which is why its verification step
  is a clean-host procedure rather than an observed run.
- **Committed and opened as PRs, not merged:** all ten findings are `In
  progress`; the four fix worktrees are committed and their PRs are open. No
  PR is merged, so no finding is `Fixed` or `Verified`. The plan remains
  `In Progress`.

## Limitations

The pass is not an independent human review and is not exhaustive. It focused
on the living documentation and the machine-enumerable code surfaces in the
scope above. It did not re-derive every model formula, research result, or
browser interaction. The governance, contract, command, manual, and client
checks that cover those surfaces passed on the baseline. The plan is
`In Progress`; V02 is `Blocked` and V10, V12, V13, V14, and V15 are `Pending`.
No fix is merged or verified.

## Links

- Audit: [`docs/audits/2026-12-04/docs-code-alignment-audit.md`](../../audits/2026-12-04/docs-code-alignment-audit.md)
- Approved plan: [`docs/execution-plans/2026-12-04/docs-code-alignment-audit.md`](../../execution-plans/2026-12-04/docs-code-alignment-audit.md)
- Fix issues: [#1426](https://github.com/quant-rule/quant-rule/issues/1426) (W1), [#1425](https://github.com/quant-rule/quant-rule/issues/1425) (W2), [#1427](https://github.com/quant-rule/quant-rule/issues/1427) (W3), [#1428](https://github.com/quant-rule/quant-rule/issues/1428) (W4)
- Audit Workflow: [`docs/workflows/audit-workflow.md`](../../workflows/audit-workflow.md)
- Baseline release: [`docs/releases/2026-12-02/v1.8.0.md`](../../releases/2026-12-02/v1.8.0.md)
