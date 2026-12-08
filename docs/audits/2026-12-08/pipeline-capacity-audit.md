# Pipeline Capacity and Artifact Retrieval Audit — 2026-12-08

- Date: 2026-12-08 (UTC)
- Audit ID: `AUDIT-2026-12-08-pipeline-capacity`
- Status: Published; findings `Fixed` in the remediation plan
- Baseline: `706e365b` (`main`, clean)
- Scope: model-service full-year capacity, shell artifact retrieval, and the
  strategy example configuration
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md)
- Plan: [`pipeline-capacity-fixes.md`](../../execution-plans/2026-12-08/pipeline-capacity-fixes.md)
- Claim type: Behaviour Claim; no model, strategy, edge, or profitability claim

## 1. Method

The audit used the live single-host Compose stack (product `1.9.3`, gateway image
`sha256:f320c81f…`) and a clean `706e365b` tree. It submitted the checked-in
`verify-mini` fixture and a local 7-day BTCUSD fixture, then drove the
full-year 2024 BTCUSD input through the model stage and directly through the
model service. It read the shell, runtime, model-service, and artifact code paths
against the observed failures. No code, test, config, or service was modified
during the audit.

Verification actually executed:

| Check | Observed |
|---|---|
| `stage run model` on 10,080 M1 bars | succeeded in 11 s; model service `duration_ms: 6820` |
| `stage run model` on 521,623 M1 bars | failed `model did not answer in time`; stage `sha256:a96b8958…` |
| direct model-service bundle call, 900 s timeout | `time_total=352.457436`; `curl: (52) Empty reply`; `docker events` `oom` at 13:25:31Z; container restarted |
| `run fetch` on a 29-artifact 7-day run | failed at 18 MB `model/readings.csv` after 10 files; all 29 artifacts downloaded and hash-verified with curl |
| `run fetch` on the 3.58 MB mini run | succeeded |
| `stage run strategy` with `config/sr1/model-compression.json` (local copy) | 44 enter / 44 exit decisions over 7 days |
| `stage run strategy` with `config/examples/btcusd-2024-strategy` | 10,080 hold; no entry |
| `tools/gate.sh` on the baseline tree | `gate passed: full`; 211 targets, 3,993 passed, 53 ignored |
| `tools/test_tiers.sh composed` on the baseline stack | queue isolation, quorum/DLQ, 17 Postgres targets, v4/v5 parity all passed |

The local evidence is under `data/labs/pipeline-2026-12-08/` (gitignored).

## 2. Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-08-01 | Major | model-service capacity | A full-year M1 model bundle exceeds the fixed 30 s internal request deadline and the model service OOM-kills while building the whole bundle in memory | `crates/quantrule-runtime/src/client/http.rs:25,290-330` (30 s); `crates/quantrule-model-service/src/bundle.rs:63-140` (`BuiltBundle` holds every artifact); 521,623 bars → `352.457 s` then `oom`; 10,080 bars → 6.82 s | The documented `max_candles: 600000` path cannot complete through the stage or coupled run; the caller abandons a still-running compute, and the service dies on the full-year bundle | A / B / C below | A | 600k-row stage completes within a long bound and bounded RSS; no OOM; cancel leaves no artifact | Fixed | [plan](../../execution-plans/2026-12-08/pipeline-capacity-fixes.md) |
| AUD-2026-12-08-02 | Major | shell / parity | `run fetch` and `stage fetch` cannot download any artifact over 10 MB because `ureq` 3.5 applies a default 10 MB `read_to_vec()` limit and the shell never raises it | `crates/quantrule-shell/src/client.rs:275-285`; `ureq-3.5.0/src/body/mod.rs:29,308-330`; 18 MB artifact fails, 3.58 MB bundle succeeds; gateway/curl answers in 0.19 s; browser uses `arrayBuffer` | The shell cannot retrieve the evidence set of a real run; the browser can, so the two clients disagree | A / B / C below | A | 18 MB artifact and a 1 GB synthetic artifact download with bounded RSS and verify | Fixed | [plan](../../execution-plans/2026-12-08/pipeline-capacity-fixes.md) |
| AUD-2026-12-08-03 | Minor | examples | The `btcusd-2024-strategy` example disables `compression_breakout` while the SR1 strategy entry is exactly that event, so the example can never enter | `config/examples/btcusd-2024-strategy/model.json`; `config/examples/btcusd-2024-strategy/strategy.json`; `docs/registry/indicators.json` (`signal.compression_breakout`, type 3/subtype 7/source 5); 10,080 hold | The example advertises a complete strategy run but only exercises the no-entry path | A / B / C below | A | The example model enables the event; a test asserts the pairing | Fixed | [plan](../../execution-plans/2026-12-08/pipeline-capacity-fixes.md) |

### AUD-2026-12-08-01 — full-year model bundle capacity

**Expected characteristic:** a run that respects `max_candles: 600000`
(`docs/config/2026-10-30/data-v3.md:49`) completes through the stage and coupled
paths, with a bounded wait and bounded worker memory.

**Observed:** 10,080 M1 bars take 6.82 s in the model service (0.677 ms/bar).
The 521,623-bar input predicts ~353 s; a direct call with a 900 s timeout ran
352.457 s and then the service was OOM-killed. The stage path abandons the call
at 30 s, so it never reaches the OOM in normal operation but leaves the service
computing. After the streaming model fix, the service completed three full-year
bundles in 386–395 s with status 200. The stage then failed with
`evidence did not answer in time`: the evidence service read every blob into
memory to re-hash it, and the worker's `stage_computed` call used the 30 s
control-plane deadline. The evidence container restarted during the attempt.

**Root cause:** the model bundle is a long synchronous compute behind the generic
30 s typed-call deadline, `BuiltBundle` collected every artifact byte in memory,
the stage executor copied the bundle through a second in-memory vector, and the
evidence service read every stage blob into memory while the worker waited only
30 s to record completion. The stage and run leases renew every 20 s, so the
worker can wait; the client deadlines and the whole-bundle memory are the
blockers.

**Options:** A. dedicated model-compute and stage-completion deadlines,
cancellation, memory-bounded model/stage publication, and streaming evidence
verification; B. asynchronous model jobs; C. lower the documented cap and
document the host memory. A is recommended.

**Verification:** a 600k-row stage completes with peak RSS below the host
budget; a stalled body still times out; a cancel leaves no artifact; the stage
and coupled model artifacts are byte-identical; evidence verifies the full-year
blobs with bounded RSS.

### AUD-2026-12-08-02 — shell artifact download limit

**Expected characteristic:** the shell retrieves the same artifact set as the
browser and verifies each artifact against the run record.

**Observed:** the shell wrote 10 small files and failed repeatedly at the 18 MB
`model/readings.csv`; the gateway serves that file in 0.19 s and curl verifies
it. The browser's `fetchBytes` uses `arrayBuffer` and has no 10 MB limit.

**Root cause:** `ureq` 3.5 `Body::read_to_vec()` defaults to a 10 MB body; the
shell's shared `exchange` calls it for every response.

**Options:** A. a streaming artifact download to disk with an explicit deadline
and size cap; B. raise the limit and add a per-artifact deadline; C. presigned
object-store URLs. A is recommended; B still buffers a full-year bundle.

**Verification:** an 18 MB artifact downloads and verifies; a 1 GB synthetic
artifact streams with bounded RSS; a stalled artifact times out at the named
bound; a failed download leaves no partial file; the shell and browser retrieve
the same bytes.

### AUD-2026-12-08-03 — example strategy event mismatch

**Expected characteristic:** a checked-in strategy example exercises the rule it
declares.

**Observed:** the example model disables `compression_breakout`; the strategy's
only entry is `event_type=3, subtype=7, source=5` (`signal.compression_breakout`),
so the example produces only `hold`. A local copy with
`config/sr1/model-compression.json` produces 44 entries/exits over 7 days.

**Root cause:** the example model was copied from the model-only default and
paired with the SR1 strategy without enabling the event.

**Options:** A. enable the event in the example and update its identity/docs;
B. change the strategy to an enabled event; C. keep it as a no-entry fixture and
document/test that intent. A is recommended because the example is presented as
a full strategy run; `verify-mini` remains the deliberate zero-entry digest
fixture.

**Verification:** the example model enables the event; a test asserts the
strategy's entry event is enabled; the config hash and documentation are updated
together.

## 3. Residual limits

The audit is a sequential AI pass; no independent human review or independent
model judgment is claimed. The host has 5.6 GiB RAM and no Compose memory limit;
the full-year measurement is evidence for this host, not a cross-host benchmark.
The direct full-year bundle did not publish. The model engine's signal values are
not under audit; only capacity and control-plane behavior are.
