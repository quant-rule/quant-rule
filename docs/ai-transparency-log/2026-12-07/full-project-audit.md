# AI Transparency Log — Full-Project Audit 2026-12-07

- Date: 2026-12-07 (UTC)
- Tool: OpenCode agent, DeepSeek V4.1 Flash 1017
- Work item: `docs/audits/2026-12-07/full-project-audit.md`
- Intent: perform a fresh, read-only audit of the whole repository at baseline
  `c6d8aeee`, without using prior audit documents as evidence.
- Boundary: read the current tree, run the fast gate and the web unit/type/build
  checks, reproduce findings in a temporary directory, and write only the audit
  document and this log.

## What was done

- Ran `tools/gate.sh` to completion. Observed: format, clippy, 3,973 tests
  passed with 53 ignored, rustdoc, and `check --all` all passed.
- Ran `apps/web` `bun run check`, `bun test`, and `bun run build`. Observed:
  0 type errors, 297 unit tests passed, production build succeeded.
- Attempted `apps/web` `bun run e2e`. Observed: Playwright Chromium was not
  installed on the host; the failure was a missing executable, not a product
  assertion. The audit records this as an environmental limitation.
- Ran `tools/verify.sh --self-test` and observed the documented canonical
  digest.
- Read the high-risk implementation paths: gateway auth and proxies, profile
  ownership, data/model/backtest seams, event availability, config workspace
  handling, retention, governance checkers, and release/changelog/command
  documentation.
- Ran three parallel read-only review passes (services/evidence, clients and
  contract, model/data). Their candidate findings were independently checked
  against the code and commands before being promoted to findings; unconfirmed
  candidates were kept as limitations or omitted.
- Reproduced the private-key checker gap with a temporary OpenSSH private-key
  fixture and the governance binary.
- Reproduced the shell retry error-loss with a local `503` server and
  `quantrule --json dataset list`.
- Reproduced the malformed-hash `URIError` with the browser router's
  `parseHash`.
- Checked the v1.9.3 tag's command count with `git show` and the current
  contract with `jq`.

## What was not done

- No code, test, issue, pull request, branch, tag, or deployment was changed.
- No Docker-backed composed, Postgres, RabbitMQ, multi-host, or HA tier was
  run, because Docker is unavailable on the host.
- No live market data, SMTP relay, object store, or broker was contacted.
- No cross-CPU digest experiment was performed.

## Learning and corrections

- The full gate is strong on compilable behavior and generated-artifact
  consistency; the confirmed Critical and Major findings are mostly
  state-boundary and value-contract defects that the fast gate does not
  exercise.
- The signed-zero data-identity finding was verified by inspecting
  `Candle::new` and `canonical_line` and by confirming that Rust formats
  `-0.0` as `-0`; it is an edge case, not a value corruption.
- The model deep pass found that `f64::signum()` is not the contract's
  three-valued sign, that zero-volume `rvol_ratio` is `NaN`, and that the
  default model config disables MACD; the divergence window also does not match
  its registry formula. The signum, NaN, and divergence findings were promoted
  to Critical only after reading the named code and the registry formula.
- The service deep pass found lease-term reuse after erase, failed-run artifact
  visibility, stage-retention races, and mutable config bundles. These were
  promoted only after reading the SQL predicates, the finalizer, and the
  download/store routes.
- A possible `powf` concern in benchmark metric code was not recorded as a
  finding because the reviewed canonical run artifact set does not include the
  analytics benchmark stage; a cross-machine experiment would be needed before
  claiming it.
- The audit deliberately did not use prior audit documents, so every finding
  is supported by current code or a current command.
