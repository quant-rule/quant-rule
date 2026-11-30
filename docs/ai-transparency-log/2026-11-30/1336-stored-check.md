# AI Transparency Log — 1336 Stored Simulation Check and Lock Alignment

- Date: 2026-11-30 (UTC)
- Tool: OpenCode agent session
- Work item: #1336
- Plan: [#1332](../../execution-plans/2026-11-30/1332-strict-client-parity.md)

## Intent and boundary

Added a read-only stored-check route and the `simulation check show` command. The existing POST check remains the run action. The browser loads the stored result when a run opens and no longer invents a decided-run lock for the check. No schema migration was needed because `RunRecord.check_result` already exists.

## Verification and evidence

- Service tests cover absent check (`simulation.check_absent`, 404), stored check, and a decided run.
- Shell parity fixture exercises `simulation check show`; the command surface grows to 67.
- Browser `bun run check` and the shell tests are the local evidence for the type and compile changes.
- The full gate and composed tier are recorded in the plan verification table.

## Learning

- The check result was stored but had no read path; the missing read made the stored research evidence invisible after a reload.
- The browser lock was stricter than the server. The check is now allowed in both clients, while marking and decisions remain locked.
