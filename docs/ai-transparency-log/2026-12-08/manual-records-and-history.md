# AI Transparency Log — Manual Records and Historical Cleanup

- Date: 2026-12-08 (UTC)
- Work item: `manual-records-and-history`
- Tool: OpenCode (DeepSeek V4.1 Flash), one documentation session
- Claim type: Behaviour Claim

## Intent and boundary

The human asked to fix the user manual first, then remove all runnable support
and references for historical `quantrule.run/v2` configs and retired labs, then
check whether the distributed single-image/multi-host claim needs a code fix.

The AI edited documentation, deleted the retired v2 experiment runner and the
retired lab tutorials, and recorded the retirement. It did not change model,
strategy, execution, portfolio, service, or client behavior.

## What was done

- Added manual chapter 18 (Simulation) and chapter 19 (Records, Results,
  Evidence, and Reports).
- Added the glossary terms for backtest, result, report, email, artifact,
  simulation, research plane, mark, oracle, check, exit lab, research artifact,
  lab, run workspace, and deployment lab, plus the “not synonyms” rows.
- Clarified the backtest result/evidence/report boundary and the current
  evidence location: service ledger and object store; a repository report is a
  written record, not the artifact bytes.
- Removed `tools/experiment/`, `data/labs/README.md`, the eight
  `docs/tutorials/2026-11-06/` lab procedures, and
  `docs/tutorials/2026-11-07/workflow-lab.md`.
- Recorded the retirement in `docs/registry/history.md` section 3.10 and
  `docs/registry/deletion-manifest.md` section 8, with `45788c52` as the last
  commit containing the removed files.
- Added `docs/architecture/portability.md` and linked it from the root README,
  the architecture index, and the multi-host manual. The invariant: one image
  and seven service binaries; every peer address, store, queue, and TLS trust
  path is configuration; placement is not a code change.
- Added a named `mailpit` volume and `MP_DATABASE=/data/mailpit.db` to the
  accounts overlay; a test message survived container removal and recreation.
- Updated `serde_json` to 1.0.157 to clear three fixable High advisories before
  the v1.9.4 image gate.
- Bumped the workspace, contract, and browser package to 1.9.4, regenerated the
  client contract artifacts, and added the v1.9.4 release note.

## Verification and evidence

Observed in this worktree:

| Check | Result |
|---|---|
| `qr-governance check --all` | `governance check ok` |
| `git diff --check` | no whitespace errors |
| Manual checker | `governance check ok` after adding chapters 18 and 19 |
| Full gate | `gate passed: full` on the v1.9.4 tree |
| Model-service version oracle | 8/8 tests passed after updating the 1.9.4 artifact hash |
| Composed tier | product 1.9.4; v4 `sha256:7b52e4c9…`, v5 `sha256:f018e7df…`; queue isolation and quorum/DLQ passed |
| Image | local `local/quantrule-platform:1.9.4`, digest `sha256:9f9945da…`; `/version` product 1.9.4 |
| SBOM and CVE | syft SPDX sha256:cd7c6ad0…; Grype/cargo-audit 0 Critical, 0 fixable High, 0 violations |
| Mailpit persistence | a test message survived removing and recreating the Mailpit container with `MP_DATABASE=/data/mailpit.db` and the `mailpit` volume |

The portability claim was checked read-only: the service client reads
`QR_*_URL` values in `crates/quantrule-runtime/src/client.rs`; the database,
queue, object store, and TLS paths come from configuration and secret files;
the only loopback default is the shell client's
`http://127.0.0.1:8080/api/v1`, which `QUANTRULE_API_URL` overrides. No server
code fix was found.

## Release

Issue [#1576](https://github.com/quant-rule/quant-rule/issues/1576) records the
release work. The tree is bumped to 1.9.4, `serde_json` is updated to 1.0.157
for the CVE gate, and the release note is
`docs/releases/2026-12-08/v1.9.4.md`. The image is a local build, not a GHCR
push; the tag is the repository marker requested by the human.

## Learning and corrections

- The repository already had a user manual and an evidence-label vocabulary, but
  it had no simulation chapter and no records/storage chapter; the glossary did
  not separate result, evidence, report, email, lab, and run workspace.
- “v2” was overloaded: `quantrule.deploy/v2` is a deployment descriptor, while
  `quantrule.run/v2` is historical evidence and cannot be submitted. The manual
  now states the difference.
- Historical labs were kept only where they are immutable release/audit history;
  their runnable procedures and the v2 experiment runner were removed. The
  pre-M1.0 role manuals remain as history with a do-not-run notice.
- No code fix is required for single-machine/multi-host placement; the
  multi-host tier and the existing configuration contract are the verification
  path.
