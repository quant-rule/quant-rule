# HA-014 Failure and Chaos Matrix

- Date: 2026-11-24 (UTC)
- Status: Current for the 23-row matrix and the `--chaos` cases. The 2026-11-25
  single-host lab proves HA-01, HA-03, HA-08, HA-10, HA-11, HA-12, HA-14, HA-15,
  HA-17, and HA-18..HA-21 (13 rows) as `Simulated HA`. HA-22/HA-23 are
  `Permanent non-goal` under [ADR-PC-001](../../adr/2026-11-29/1230-programme-boundary.md);
  `Simulated HA` is the maximum claim.
- Issue: [#1112](https://github.com/quant-rule/quant-rule/issues/1112)
- Claim type: Behaviour Claim
- Related: [reference topologies](reference-topologies.md), [HA architecture](../../architecture/ha.md), [observability](../2026-11-23/observability.md), [deploy/v3](../2026-11-22/deploy-v3.md), [backup and restore](backup-restore.md), [HA manual](../../manual/15-ha-deployment.md), [ADR-HA](../../adr/2026-11-22/1082-ha-deployment-profile.md)

The machine-readable record is [chaos-matrix.json](chaos-matrix.json)
(`quantrule.ha-matrix/v1`). The 23 rows are failure rows, not delivery issues.
The 15 delivery issues are separate; no row ID is a delivery issue number.

## 1. Status vocabulary

| Status | Meaning |
|---|---|
| `Current` | Static, unit, or gate proof exists; it is not a live failure. |
| `Simulated HA` | The three-VM lab case actually passed. |
| `Unverified` | A lab row was skipped or its preconditions were not met. A reason is required. |
| `Permanent non-goal` | The row is out of scope for the programme and names `superseded_by`. |
| `Retired` | The row is superseded and names `superseded_by`. |

`Real HA`, `Accepted risk`, `Blocked`, and `Measured` are not matrix statuses.
`Measured` belongs to a specific run artifact, not a failure claim.

## 2. The 23 rows

`F01..F17` are the alert/contract rows in the [observability
contract](../2026-11-23/observability.md). A `Current` F row claims the static
alert and check coverage only; the live failure is not run here. HA-01, HA-03,
HA-08, HA-10, HA-11, HA-12, HA-14, HA-15, HA-17, and HA-18..HA-21 carry
`Simulated HA` lab evidence (13 rows).

| ID | Claim | Test / evidence | Status | Live |
|---|---|---|---|---|
| HA-01 | F01 ingress and gateway alert/check coverage | `alerts.rs` HA-matrix test; lab [`HA-01.json`](../../reports/2026-11-25/ha-014/HA-01.json) | `Simulated HA` | `Simulated HA` |
| HA-02 | F02 readiness alert/check coverage | `alerts.rs` HA-matrix test | `Current` | `Unverified` |
| HA-03 | F03 service replica alert/check coverage | `alerts.rs` HA-matrix test; lab [`HA-01.json`](../../reports/2026-11-25/ha-014/HA-01.json) | `Simulated HA` | `Simulated HA` |
| HA-04 | F04 drain alert/check coverage | `alerts.rs` HA-matrix test | `Current` | `Unverified` |
| HA-05 | F05 consumer reconnect alert/check coverage | `alerts.rs` HA-matrix test | `Current` | `Unverified` |
| HA-06 | F06 evidence leader alert/check coverage | `alerts.rs` HA-matrix test | `Current` | `Unverified` |
| HA-07 | F07 partial publish alert/check coverage | `alerts.rs` HA-matrix test | `Current` | `Unverified` |
| HA-08 | F08 Patroni leader/backend alert/check coverage | `alerts.rs` HA-matrix test; lab [`database.json`](../../reports/2026-11-25/ha-014/database.json) | `Simulated HA` | `Simulated HA` |
| HA-09 | F09 Patroni lag alert/check coverage | `alerts.rs` HA-matrix test | `Current` | `Unverified` |
| HA-10 | F10 Patroni sync alert/check coverage | `alerts.rs` HA-matrix test; lab [`database.json`](../../reports/2026-11-25/ha-014/database.json) | `Simulated HA` | `Simulated HA` |
| HA-11 | F11 etcd alert/check coverage | `alerts.rs` HA-matrix test; lab [`lab.md`](../../reports/2026-11-25/ha-014/lab.md) | `Simulated HA` | `Simulated HA` |
| HA-12 | F12 RabbitMQ node/quorum alert/check coverage | `alerts.rs` HA-matrix test; lab [`queue.json`](../../reports/2026-11-25/ha-014/queue.json) | `Simulated HA` | `Simulated HA` |
| HA-13 | F13 RabbitMQ alarm/backlog alert/check coverage | `alerts.rs` HA-matrix test | `Current` | `Unverified` |
| HA-14 | F14 MinIO node/drive/health alert/check coverage | `alerts.rs` HA-matrix test; lab [`object.json`](../../reports/2026-11-25/ha-014/object.json) | `Simulated HA` | `Simulated HA` |
| HA-15 | F15 MinIO healing/capacity alert/check coverage | `alerts.rs` HA-matrix test; lab [`object.json`](../../reports/2026-11-25/ha-014/object.json) | `Simulated HA` | `Simulated HA` |
| HA-16 | F16 backup/verify/token/self alert/check coverage | `alerts.rs` HA-matrix test | `Current` | `Unverified` |
| HA-17 | F17 manager/node capacity alert/check coverage | `alerts.rs` HA-matrix test; lab [`lab.md`](../../reports/2026-11-25/ha-014/lab.md) | `Simulated HA` | `Simulated HA` |
| HA-18 | Worker SIGKILL: no `succeeded` without a digest; lease retry gives one digest | `test.sh --chaos --confirm`; lab [`HA-18.json`](../../reports/2026-11-25/ha-014/HA-18.json) | `Simulated HA` | `Simulated HA` |
| HA-19 | Evidence-leader SIGKILL: one takeover, one finalisation, one digest | `test.sh --chaos --confirm`; lab [`HA-19.json`](../../reports/2026-11-25/ha-014/HA-19.json) | `Simulated HA` | `Simulated HA` |
| HA-20 | No partial publish after a worker or leader kill | `test.sh --chaos --confirm`; lab [`HA-20.json`](../../reports/2026-11-25/ha-014/HA-20.json) | `Simulated HA` | `Simulated HA` |
| HA-21 | Canonical digest parity across failed and restarted worker/leader | `test.sh --chaos --confirm`; lab [`HA-21.json`](../../reports/2026-11-25/ha-014/HA-21.json) | `Simulated HA` | `Simulated HA` |
| HA-22 | Power event on separate physical hosts | Permanent non-goal; historical non-run [`HA-22.json`](../../reports/2026-11-25/ha-014/HA-22.json) | `Permanent non-goal` | `Not applicable` |
| HA-23 | AZ loss, disk-controller failure, or true network partition | Permanent non-goal; historical non-run [`HA-23.json`](../../reports/2026-11-25/ha-014/HA-23.json) | `Permanent non-goal` | `Not applicable` |

## 3. Chaos mode

```bash
deploy/v3/chaos.sh --preview                 # Docker/SSH/jq/secret-free
deploy/v3/test.sh --preview                  # includes the chaos preview
deploy/v3/test.sh --confirm --chaos       # opt-in; runs HA-18..HA-21 and the F mappings
deploy/v3/test.sh --confirm --skip-chaos  # default; every chaos row Unverified
deploy/v3/lab.sh --reference lab --confirm --chaos
```

`--chaos` requires `--confirm`. The default is `--skip-chaos`, so an existing
`ha` run is unchanged. `deploy/v3/lab.sh` forwards `--chaos` or `--skip-chaos`
to the failure harness.

The cases use `docker kill --signal=SIGKILL`, `docker stop/start`, and
`node drain/active`. They never run `docker stack/volume/secret/config/node/service
rm`, `swarm leave`, `down -v`, an unbounded `rm -rf`, `mkfs`, `dd` on a device,
`shutdown`, `poweroff`, or `reboot`. The exact traps start an etcd member the
case stopped.

| Case | What it asserts |
|---|---|
| HA-18 worker | Submit the fixed `verify-mini` run; SIGKILL a backtest task; assert no `succeeded` run without a digest and no referenced partial artifact; wait for the expired lease; one `succeeded`, one digest. |
| HA-19 leader | SIGKILL the evidence leader; wait for a higher lease term; one finalisation and one digest. |
| HA-20 partial | Fetch every artifact the killed run references; a failed fetch or a `succeeded`-without-digest row fails. |
| HA-21 parity | `tools/verify.sh --expected sha256:<baseline>` reproduces the clean digest after both restarts. |
| F01 gateway | SIGKILL a non-VIP gateway task; ingress `/health` and `/ready` stay healthy and the task restarts. |
| F11 etcd | Stop one etcd member; two remain healthy; start it and require all three healthy. |

The script also runs `qr-deploy check --remote docker --runtime` before and
after the cases, so the all-service digest is a separate `Measured` row, not a
failure claim.

## 4. Permanent non-goals

HA-22 and HA-23 are `Permanent non-goal` under
[ADR-PC-001](../../adr/2026-11-29/1230-programme-boundary.md). The historical
`HA-22.json` and `HA-23.json` records are non-runs; they are retained as history.
No operator gate, real-host evidence, power test, AZ test, or second site is
supported. A new real-host programme needs a new ADR and release.

## 5. Boundary: AZ1 MinIO and ingress

The 3-AZ reference has four MinIO nodes with two in AZ1 at EC:2. Losing AZ1
leaves two drives and blocks writes; the edge/VIP pair is AZ1-only, so a full
AZ1 loss removes public ingress until AZ1 returns. This is a permanent
architectural boundary, recorded as `AR-AZ1-MINIO-INGRESS` in the JSON
`accepted_risks` array with the next action `None; permanent boundary
(ADR-PC-001)`. It does not support a second site or a `Real HA` claim.

## 6. Evidence boundary

A static F row is `Current` because its rule, check, and matrix test exist. A
live row is `Unverified` when a lab case was skipped or a precondition was not
met. The `Simulated HA` label is written only by a passing lab case; `Real HA` is
not a valid status. `qr-governance check --checker ha-matrix` fails a missing row,
an unknown status, a `Current` row without a test, a `Real HA` status, or a
missing AZ1 boundary.
