# AI Transparency Log — Whole-Project Audit 2026-12-24

- Date: 2026-12-24 (UTC)
- Work item: `whole-project-audit-2026-12-24`
- Tool: OpenCode agent (AI-assisted)
- Intent: Run a fresh whole-project audit of baseline `5c082a7b`, exercise the
  application end to end on an isolated single-host stack, and produce a
  proposed remediation plan. Earlier audit, refactor, plan, and assessment
  records were excluded as inputs.
- Boundary: Read-only code/test/issue/PR audit; runtime verification used an
  isolated Compose project and a shell built in the task worktree; only the
  audit, proposed plan, this log, and the verification report were written. No
  commits, pushes, PRs, releases, merges, or source/test edits were made.

## Evidence and verification observed

- Baseline clean checkout `5c082a7bb838676515d8593281e435704426d530`; task
  worktree `/home/zantgo/Proyectos/quant-rule--audit-2026-12-24` on
  `docs/audit-whole-project-2026-12-24`.
- Sequential Audit Agent review passes (not independent agents/verdicts):
  docs/governance, engines/determinism, services/infrastructure, clients/parity,
  security/auth, plus Planner code-read/reproduction and our own live probes.
- `qr-governance check --all` on baseline: `governance check ok`.
- Full gate in worktree: `CARGO_BUILD_JOBS=2 ./tools/gate.sh` → `gate passed:
  full`; 5,061 Rust tests passed, 63 ignored, 0 failed; rustdoc clean; Svelte
  check 0 errors/0 warnings; 369 Bun tests passed; Vite build succeeded. An
  earlier concurrent gate attempt exited 101 under host memory/disk pressure
  while another Cargo build was running; the serialized rerun above passed all
  stages.
- End-to-end runtime on isolated project `quantrule-audit-2026-12-24`:
  `make compose-check` → `compose config ok`; fresh `make up` reached
  `QuantRule v2.5.2 ready → http://localhost:8080` after environment retries
  (host pre-existing default-project volume password state; one transient
  RabbitMQ `.erlang.cookie: eacces` first start); `/ready` healthy for postgres,
  data, model, evidence, simulation, strategy; image digest
  `sha256:0be2f788…`; v4 parity `verified sha256:91a7aee3…` (13 artifacts,
  3,857,897 bytes/run); v5 parity `verified sha256:adfe547a…` (13 artifacts,
  3,538,189 bytes/run); `tools/check_queue_isolation.sh` passed; manual shell
  profile/dataset/inspect/config/submit/status/fetch/verify succeeded; the
  tutorial's `b2a814…` expected digest failed against current output
  (AUD-06).
- Health outage probe: stopping `data` left `/health` 200 healthy (only
  postgres) and shell `health` healthy while `/ready` returned 503 down naming
  data/model/evidence/strategy (AUD-05).
- Plan status: Proposed, 35 findings (3 Critical, 16 Major, 15 Minor, 1 Info),
  all Triaged; no finding Planned/Fixed/Verified; no issue/PR created.

## Learning and corrections

- The current release's documented tutorial reference digest drifted from the
  full-run reference; the failure was a documentation defect, not a
  non-deterministic run (both equivalent runs matched per version).
- The full gate passes, but several contract/compliance defects are not covered
  by its checkers (model identity/registry drift, `design-conformance` `.any`
  bug, client health/readiness, deployment healthchecks, docs/status drift);
  the proposed plan adds targeted regression tests/checkers.
- The Planner/Audit/Release-Operations passes were sequential AI passes, not
  independent human or agent verdicts; human approval is required for the plan,
  the model edition/baseline decision, and the updated verification reference.
- Environment observations (host stale default volume, one-time RabbitMQ
  startup failure, first gate resource abort) are recorded as limitations, not
  silently treated as passes or as confirmed product defects.
