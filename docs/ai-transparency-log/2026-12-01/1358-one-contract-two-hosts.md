# AI Transparency Log — One Contract, Two Generated Hosts

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1358 (ADR)
- Plan: [`1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)
- ADR: [`1358-one-contract-two-hosts.md`](../../adr/2026-12-01/1358-one-contract-two-hosts.md)

## Intent and boundary

Record the accepted architecture decision that one machine-readable client
contract generates both hosts, with server-owned `allowed_actions`, a
`client_contract` hash, a conformance corpus, and zero exceptions or waivers.
The work was documentation only: the ADR, its index rows, and this log. No
product code, test, configuration, dependency, execution plan, or historical
record was changed.

## Verification and evidence

At branch `arch/1358-one-contract-two-hosts` (base `main` `48f93c4e`):

- `tools/gate.sh --changed main` — printed `governance check ok` and
  `gate passed: docs with CARGO_TARGET_DIR=.../target/gate`.
- `wc -l docs/adr/2026-12-01/1358-one-contract-two-hosts.md` — 109 lines,
  within the 110-line ADR cap.
- `git diff --stat` — only `docs/adr/README.md` (+1) and
  `docs/architecture/README.md` (+1); the ADR and this log are new files.
- No code, test, config, dependency, or engine file is in the change.
- Not verified here: any claim that the generated clients or conformance corpus
  exist. Those results belong to the implementation rows in the plan and are not
  inferred from this ADR.

## Learning, including rejected or corrected suggestions

- Rejected "status quo plus stricter tests": the existing tests build their
  expected view from the same hand-maintained lists, so they cannot detect a
  field or option that a client never renders.
- Deferred a shared Rust client core compiled to WASM: it would unify the hosts
  but adds toolchain and bundle weight and moves browser presentation into Rust.
  Generated clients plus a shared `ViewSpec` meet the content and behaviour
  parity goal; WASM remains a possible later step.
- Rejected a server-rendered canonical view: it would move presentation logic
  into the gateway, contradict the thin-client boundary, and lose the static SPA.
- Corrected an index assumption: the task named `docs/architecture/README.md`
  as the ADR index, but the repository's ADR table is `docs/adr/README.md`. The
  row was added to the actual index and a client-contract link was added to the
  architecture entry point, without rewriting unrelated rows.
- Corrected the first draft, which was 113 lines and over the cap; it was
  trimmed to 109 lines without dropping a required section.
- Did not add a changelog entry: this is a documentation-only ADR and the plan's
  v1.7.0 release section owns the user-facing changelog.
