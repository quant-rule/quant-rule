# AI Transparency Log — #1457 Accounts Residual Hardening and Release

- Date: 2026-12-05 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: #1457
- Execution plan: `docs/execution-plans/2026-12-05/1457-accounts-release.md`

## Intent and boundary

The human approved finishing the residual accounts hardening and the v1.9.0
release record. AI performed the code, tests, documentation, and release
preparation. The tag, residual-risk acceptance, and final human acceptance
remain human gates. The security checks in this work are a sequential role pass
by the same agent; no independent review is claimed.

## Implemented

- A required `QR_CODE_PEPPER_FILE`; the short code is stored as a SHA-256 over a
  server-side pepper and the normalized code. The compose accounts overlay and
  the secrets harness generate and mount it.
- A one-minute global sign-in request cap with a memory and Postgres seam, and
  migration 9 indexing the window query.
- A browser confirmation step before a magic link is consumed.
- `Cache-Control: no-store` on every API response and a `Secure` logout deletion
  cookie when the public origin is HTTPS.
- Gateway regression tests for the pepper, the global cap, no-store, and the
  logout cookie; the browser link test now asserts that no session exists before
  the confirmation click.
- The accounts config, manual, changelog, audit addendum, plan statuses, and
  release note.

## Verification and learning

- `tools/gate.sh`: v1.9.2 full gate passed, exit 0.
- `cargo test -p quantrule-gateway`: all targets passed, including 17 accounts
  tests (pepper binding, global cap, no-store, Secure logout).
- `tools/test_tiers.sh composed`: product 1.9.2; queue isolation, 15 Postgres
  targets, v4 digest `sha256:d15bc64f…`, v5 digest `sha256:312e5ab0…`.
- Accounts stack: migration 9 applied; seed passed; smoke 17/17.
- Browser: 274 unit tests, 124 fixture e2e, 2 auth e2e, and the live Alice/Bob
  two-context test passed.
- Live gateway: `/api/v1/auth/status` returned `Cache-Control: no-store`.
- `qr-governance check --all`: ok.
- Runtime base fix: a clean layer with the new `apt-get upgrade` reports
  `libssl3t64` and `openssl-provider-legacy` `3.5.10-1~deb13u1`; the model oracle
  moves to `sha256:844cb42f…` for the 1.9.2 version string.
- Pre-tag snapshot run 47512295611 passed the image, SBOM, and CVE gate.
- Release run 47513537256 published image
  `sha256:0ab6adf5220e519561c06f0eda79bac15dd9ba3c548f79628b5c4dd88ac78dee`,
  SBOM `d0aa379148705927fe02c3b36c6dd9baff0b8bdf6acc54bf8697daa640ac1bb4`,
  and a scan of 0 Critical, 54 High (all allowlisted), 0 fixable High, and 0
  violations.

The earlier independent review found that a database reader could brute-force
the 40-bit code from an unsalted hash; the pepper moves the secret to a second
store instead of enlarging the code, which keeps the typed code short. The
magic-link risk is reduced by a confirmation gate; the reader still has to trust
the link they requested, and the residual is recorded.

## Release recovery

The first `v1.9.0` tag was created after the human authorized full completion.
Its release run failed at the image gate: the pinned Debian runtime carried 18
fixable High `libssl3t64` and `openssl-provider-legacy` findings, and Debian had
already published `3.5.10-1~deb13u1` in the security archive. The first recovery
changed only the local `Dockerfile`, while the release workflow builds
`Dockerfile.release`, so `v1.9.1` failed the same gate. A published tag is never
moved, so both runtime stages now refresh Debian security updates and the
product version moves to `1.9.2`. The v1.9.0 and v1.9.1 notes record the
supersession; the v1.9.2 note is the release record.

## Follow-up

Tag creation for `v1.9.2`, residual-risk acceptance, and final human acceptance
remain human decisions.
