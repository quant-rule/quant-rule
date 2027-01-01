/**
 * Cross-client parity: the browser reads one fixture and builds the same view.
 *
 * The shell test (`crates/quantrule-shell/tests/client_parity.rs`) serves the
 * same `tests/fixtures/client-parity/api.json` and builds the same
 * `view.json`. The transport is stubbed at the `fetch` boundary, so no gateway
 * runs and no request leaves the process.
 */
import { afterEach, describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";

import { ApiError, DEFAULT_PROFILE, call, callReadiness, callVoid, currentProfile, errorText, setProfile, uploadDataset } from "./api";
import { downloadArtifact, sha256Hex } from "./artifacts";
import { COMMANDS as GENERATED_COMMANDS, CONTRACT_HASH } from "./generated/contract";
import type { CommandSpec } from "./generated/contract";
import { fetchRunLineage } from "./lineage";
import {
  createPack,
  downloadPack,
  fetchPack,
  freezePack,
  listPacks,
  retirePack,
  validatePack,
} from "./packs";
import {
  createSignal,
  downloadSignal,
  fetchSignal,
  listSignals,
} from "./signals";
import {
  archive as archiveHistory,
  erase as eraseHistory,
  list as listHistory,
} from "./history";
import { inspectCandles, inspectEvents, inspectTimeframes, verifyRun } from "./inspect";
import { fetchElpmReport } from "./models";
import {
  downloadStageArtifact,
  explainDecision,
  fetchStageArtifacts,
  stageDecisions,
  stageEventView,
  stagePath,
} from "./stage";
import {
  compareRun,
  createRun,
  decideRun,
  fetchBaseline,
  fetchRun,
  listBaselines,
  listInvalidations,
  listRuns,
  submitRun,
} from "./research";
import {
  createRun as createSimulation,
  fetchMarks,
  fetchReview,
  listRuns as listSimulations,
  postCheck,
  postDecision,
  postMark,
  postOracle,
  selectWindows,
} from "./simulation";
import type {
  ConfigSummary,
  DatasetRecord,
  DatasetSummary,
  HealthReport,
  ProfileSummary,
  RunDetail,
  RunSummary,
  SubmitRunResponse,
  StageRunDetail,
  StageRunSummary,
  StageSubmitResponse,
} from "./types";

import { install, respond, type ApiFixture } from "./clientParityFixture";
type View = Record<string, unknown>;

const FIXTURE_URL = new URL("../../../../tests/fixtures/client-parity/api.json", import.meta.url);
const VIEW_URL = new URL("../../../../tests/fixtures/client-parity/view.json", import.meta.url);
const CONTRACT_URL = new URL("../../../../contracts/client-surface.json", import.meta.url);

const API = JSON.parse(readFileSync(FIXTURE_URL, "utf8")) as ApiFixture;
const EXPECTED = JSON.parse(readFileSync(VIEW_URL, "utf8")) as View;
const CONTRACT = JSON.parse(readFileSync(CONTRACT_URL, "utf8")) as {
  commands: { ops: { method: string; path: string }[] }[];
};

const original = globalThis.fetch;

afterEach(() => {
  globalThis.fetch = original;
  setProfile(DEFAULT_PROFILE);
});

/** The normalized view the browser presents for the shared fixture. */
async function browserView(fixture: ApiFixture): Promise<View> {
  setProfile(fixture.profile);

  const commands = GENERATED_COMMANDS.map((item) => item.name);
  const health = await callReadiness<HealthReport>("/ready");
  const datasets = await call<DatasetSummary[]>("/catalog/datasets");
  const dataset = await call<DatasetRecord>(`/catalog/datasets/${fixture.dataset_id}`);
  const configs = await call<ConfigSummary[]>("/catalog/configs");
  const runs = await call<RunSummary[]>("/runs");
  const run = await call<RunDetail>(`/runs/${fixture.run_id}`);
  const profiles = await call<ProfileSummary[]>("/profiles");
  const config = configs.find((item) => item.config_id === fixture.config_id);
  if (config === undefined) {
    throw new Error(`the fixture carries no config ${fixture.config_id}`);
  }

  const candles = await inspectCandles(fixture.dataset_id);
  const timeframes = await inspectTimeframes(fixture.dataset_id);
  const events = await inspectEvents(fixture.dataset_id, fixture.timeframe);
  const digest = await verifyRun(fixture.run_id);
  const reference = run.artifacts[0];
  if (reference === undefined) {
    throw new Error("the fixture run carries no artifact");
  }
  const bytes = await downloadArtifact(fixture.run_id, reference);
  const artifact = {
    name: reference.name,
    bytes: bytes.byteLength,
    sha256: await sha256Hex(bytes),
  };

  const stageSubmit = await call<StageSubmitResponse>("/stages/model/runs", {
    method: "POST",
    body: JSON.stringify({
      kind: "model",
      config_id: fixture.config_id,
      input: { kind: "data_version", data_version: fixture.dataset_id },
    }),
  });
  const stageList = await call<StageRunSummary[]>("/stages/runs?limit=100");
  const stage = await call<StageRunDetail>(stagePath(fixture.stage_id));
  const eventsDetail = await call<StageRunDetail>(stagePath(fixture.stage_id));
  const eventsFile = eventsDetail.artifact?.files.find(
    (file) => file.name === "events.csv",
  );
  const reportFile = eventsDetail.artifact?.files.find(
    (file) => file.name === "report.json",
  );
  if (eventsFile === undefined) {
    throw new Error("the fixture stage carries no events.csv");
  }
  const eventBytes = await downloadStageArtifact(fixture.stage_id, eventsFile);
  const reportBytes =
    reportFile === undefined
      ? null
      : await downloadStageArtifact(fixture.stage_id, reportFile);
  const stageEvents = stageEventView(
    fixture.stage_id,
    fixture.stage_timeframe,
    new TextDecoder().decode(eventBytes),
    reportBytes === null ? null : new TextDecoder().decode(reportBytes),
  );
  const fetchDetail = await call<StageRunDetail>(stagePath(fixture.stage_id));
  const stageFetch = await fetchStageArtifacts(fetchDetail);
  const stageCancel = await call<StageRunDetail>(
    `${stagePath(fixture.stage_id)}/cancel`,
    { method: "POST" },
  );
  await callVoid(stagePath(fixture.stage_id), { method: "DELETE" });
  const stageDelete = { stage_run_id: fixture.stage_id };

  const strategySubmit = await call<StageSubmitResponse>("/stages/strategy/runs", {
    method: "POST",
    body: JSON.stringify({
      kind: "strategy",
      config_id: fixture.config_id,
      input: {
        kind: "model_artifact",
        model_artifact_id: fixture.strategy_model_artifact_id,
      },
    }),
  });
  const strategyStage = await call<StageRunDetail>(
    stagePath(fixture.strategy_stage_id),
  );
  const explainDetail = await call<StageRunDetail>(
    stagePath(fixture.strategy_stage_id),
  );
  const decisionsFile = explainDetail.artifact?.files.find(
    (file) => file.name === "decisions.ndjson",
  );
  if (decisionsFile === undefined) {
    throw new Error("the strategy fixture carries no decisions.ndjson");
  }
  const decisionBytes = await downloadStageArtifact(
    fixture.strategy_stage_id,
    decisionsFile,
  );
  const strategyExplain = explainDecision(
    stageDecisions(new TextDecoder().decode(decisionBytes)),
    1,
  );
  const portfolioSubmit = await call<StageSubmitResponse>(
    "/stages/portfolio/runs",
    {
      method: "POST",
      body: JSON.stringify({
        kind: "portfolio",
        config_id: fixture.config_id,
        input: {
          kind: "decisions_artifact",
          decisions_artifact_id: fixture.portfolio_decisions_artifact_id,
        },
      }),
    },
  );
  const portfolioStage = await call<StageRunDetail>(
    stagePath(fixture.portfolio_stage_id),
  );

  const researchCreate = await createRun({
    tier: "model",
    hypothesis: "the fixture hypothesis",
    partition: "model_dev",
    data_version: fixture.dataset_id,
    config_id: fixture.config_id,
    criteria_id: null,
    green_criteria: { return_target: 0.1 },
    baseline: null,
    code_commit: "c236539f",
    seed: 0,
    analytics: true,
  });
  const researchSubmit = await submitRun(fixture.research_id);
  const researchList = await listRuns();
  const research = await fetchRun(fixture.research_id);
  const researchCompare = await compareRun(
    fixture.research_id,
    "MODEL-2026-11-04-04..05",
  );
  const researchDecision = await decideRun(
    fixture.research_id,
    "accepted",
    "the fixture decision",
  );
  const baselines = await listBaselines();
  const baseline = await fetchBaseline("model");
  const invalidations = await listInvalidations();

  const packFile = new File([fixture.pack_artifact.body], "parity-pack.json", {
    type: "application/json",
  });
  const packCreated = await createPack(packFile);
  const packs = await listPacks();
  const pack = await fetchPack(fixture.pack_id);
  const packValidated = await validatePack(fixture.pack_id);
  const packFrozen = await freezePack(fixture.pack_id);
  const packRetired = await retirePack(fixture.pack_id);
  const packBytes = await downloadPack(pack);
  const packFetch = {
    pack_id: fixture.pack_id,
    bytes: packBytes.byteLength,
    sha256: await sha256Hex(packBytes),
  };

  const signalCreated = await createSignal({
    model_artifact_id: fixture.strategy_model_artifact_id,
    data_version: fixture.dataset_id,
    config_id: fixture.config_id,
    strategy_pack_id: fixture.pack_id,
  });
  const signals = await listSignals();
  const signal = await fetchSignal(fixture.signal_id);
  const signalBytes = await downloadSignal(signal);
  const signalFetch = {
    signal_id: fixture.signal_id,
    bytes: signalBytes.byteLength,
    sha256: await sha256Hex(signalBytes),
  };
  const lineage = await fetchRunLineage(fixture.run_id);
  const modelElpm = await fetchElpmReport(
    fixture.dataset_id,
    fixture.config_id,
    fixture.timeframe,
  );

  return {
    profile: currentProfile(),
    commands,
    health,
    datasets,
    dataset,
    configs,
    config,
    runs,
    run,
    candles,
    timeframes,
    events,
    digest,
    artifact,
    profiles,
    stage_submit: stageSubmit,
    stage_list: stageList,
    stage,
    stage_events: stageEvents,
    stage_fetch: stageFetch,
    stage_cancel: stageCancel,
    stage_delete: stageDelete,
    strategy_stage_submit: strategySubmit,
    strategy_stage: strategyStage,
    strategy_explain: strategyExplain,
    portfolio_stage_submit: portfolioSubmit,
    portfolio_stage: portfolioStage,
    research_create: researchCreate,
    research_submit: researchSubmit,
    research_list: researchList,
    research: research,
    research_compare: researchCompare,
    research_decision: researchDecision,
    baselines,
    baseline,
    invalidations,
    packs,
    pack,
    pack_created: packCreated,
    pack_validated: packValidated,
    pack_frozen: packFrozen,
    pack_retired: packRetired,
    pack_fetch: packFetch,
    signals,
    signal,
    signal_created: signalCreated,
    signal_fetch: signalFetch,
    lineage,
    model_elpm: modelElpm,
  };
}

/** Canonicalize object key order so equality compares values, not insertion. */
function canonical(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.map(canonical);
  }
  if (value !== null && typeof value === "object") {
    const entries = Object.entries(value as Record<string, unknown>)
      .sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0))
      .map(([key, item]) => [key, canonical(item)]);
    return Object.fromEntries(entries);
  }
  return value;
}

function difference(left: unknown, right: unknown): string | null {
  const client = JSON.stringify(canonical(left), null, 2);
  const expected = JSON.stringify(canonical(right), null, 2);
  if (client === expected) {
    return null;
  }
  return `the client views differ\nbrowser:\n${client}\nexpected:\n${expected}`;
}

describe("client parity", () => {
  it("the browser view matches the shared client parity view", async () => {
    const seen = install(API);
    const view = await browserView(API);

    expect(difference(view, EXPECTED)).toBeNull();
    expect(seen).toHaveLength(51);
    expect(seen.map((request) => request.path)).toEqual([
      "/ready",
      "/catalog/datasets",
      `/catalog/datasets/${API.dataset_id}`,
      "/catalog/configs",
      "/runs",
      `/runs/${API.run_id}`,
      "/profiles",
      "/inspect/candles",
      "/inspect/timeframes",
      "/inspect/events",
      `/runs/${API.run_id}/digest`,
      `/runs/${API.run_id}/artifacts/${API.artifact.name}`,
      "/stages/model/runs",
      "/stages/runs",
      `/stages/runs/${API.stage_id}`,
      `/stages/runs/${API.stage_id}`,
      `/stages/runs/${API.stage_id}/artifacts/events.csv`,
      `/stages/runs/${API.stage_id}/artifacts/report.json`,
      `/stages/runs/${API.stage_id}`,
      `/stages/runs/${API.stage_id}/artifacts/events.csv`,
      `/stages/runs/${API.stage_id}/artifacts/report.json`,
      `/stages/runs/${API.stage_id}/cancel`,
      `/stages/runs/${API.stage_id}`,
      "/stages/strategy/runs",
      `/stages/runs/${API.strategy_stage_id}`,
      `/stages/runs/${API.strategy_stage_id}`,
      `/stages/runs/${API.strategy_stage_id}/artifacts/decisions.ndjson`,
      "/stages/portfolio/runs",
      `/stages/runs/${API.portfolio_stage_id}`,
      "/research/runs",
      `/research/runs/${API.research_id}/submit`,
      "/research/runs",
      `/research/runs/${API.research_id}`,
      `/research/runs/${API.research_id}/compare`,
      `/research/runs/${API.research_id}/decision`,
      "/research/baselines",
      "/research/baselines/model",
      "/research/invalidations",
      "/catalog/packs",
      "/catalog/packs",
      `/catalog/packs/${API.pack_id}`,
      `/catalog/packs/${API.pack_id}/validate`,
      `/catalog/packs/${API.pack_id}/freeze`,
      `/catalog/packs/${API.pack_id}/retire`,
      `/catalog/packs/${API.pack_id}/bytes`,
      "/signals",
      "/signals",
      `/signals/${API.signal_id}`,
      `/signals/${API.signal_id}/bytes`,
      `/runs/${API.run_id}/lineage`,
      "/model/elpm/report",
    ]);
    for (const request of seen) {
      expect(request.profile).toBe(API.profile);
      expect(request.contract).toBe(CONTRACT_HASH);
      expect(
        CONTRACT.commands.some((command) =>
          command.ops.some(
            (op) =>
              op.method === request.method &&
              matchesRoute(request.path, op.path),
          ),
        ),
        `${request.method} ${request.path} has no matching contract operation`,
      ).toBe(true);
    }
  });

  it("samples command routes at the browser boundary", async () => {
    const seen = install(API);
    const upload = new File(["1704067200,1,2,0.5,1.5,10\n"], "upload.csv");
    await uploadDataset(upload, {});
    await call<SubmitRunResponse>("/runs", {
      method: "POST",
      body: JSON.stringify({ data_version: API.dataset_id, config_id: API.config_id }),
    });
    await call<RunDetail>(`/runs/${API.run_id}/cancel`, { method: "POST" });
    await call<ProfileSummary>("/profiles", {
      method: "POST",
      body: JSON.stringify({ profile_id: "parity", name: "Parity" }),
    });
    setProfile("parity");
    await listSimulations();
    await createSimulation({
      premise: "the parity premise",
      bundle: API.artifact.sha256,
      inputs: "the parity inputs",
      seed: 7,
      criteria: "the parity criteria",
    });
    await selectWindows("sim-1");
    await postMark("sim-1", {
      chart: 0,
      bar: 12,
      action: "entry",
      quality: "good",
      side: "long",
      note: "the parity mark",
    });
    await fetchMarks("sim-1", "human");
    await fetchReview("sim-1");
    await postOracle("sim-1");
    await postCheck("sim-1");
    await postDecision("sim-1", "test", "the parity note");
    await listHistory("run", true);
    await archiveHistory("run", API.run_id);
    await eraseHistory("run", API.run_id, API.run_id);

    expect(currentProfile()).toBe("parity");
    expect(GENERATED_COMMANDS.length).toBe(111);
    expect(seen.map((request) => request.path)).toEqual(
      expect.arrayContaining([
        "/catalog/datasets",
        "/runs",
        `/runs/${API.run_id}/cancel`,
        "/profiles",
        "/simulation/runs",
        "/simulation/runs/sim-1/windows",
        "/simulation/runs/sim-1/marks",
        "/simulation/runs/sim-1/review",
        "/simulation/runs/sim-1/oracle",
        "/simulation/runs/sim-1/check",
        "/simulation/runs/sim-1/decision",
      ]),
    );
  });

  it("declares a route and browser binding for every command", () => {
    for (const command of GENERATED_COMMANDS) {
      expect(command.browser.test_id.length).toBeGreaterThan(0);
      expect(command.browser.section.length).toBeGreaterThan(0);
      if (command.ops.length === 0) {
        expect(command.name).toBe("help");
      }
      const positionalNames = new Set(command.positionals.map((item) => item.name));
      const optionNames = new Set(command.options.map((item) => item.name));
      for (const op of command.ops) {
        if (op.method === "LOCAL") {
          expect(op.local.length, `${command.name} local op`).toBeGreaterThan(0);
          continue;
        }
        expect(["GET", "POST", "PUT", "PATCH", "DELETE"]).toContain(op.method);
        expect(op.path.startsWith("/"), `${command.name} ${op.id}`).toBe(true);
        const placeholders = [...op.path.matchAll(/\{([^}]+)\}/g)].map((match) => match[1]!);
        const responseBindings = new Set(op.path_bindings.map((binding) => binding.name));
        for (const name of placeholders) {
          expect(
            positionalNames.has(name) || optionNames.has(name) || responseBindings.has(name),
            `${command.name} ${op.id} path parameter ${name} is undeclared`,
          ).toBe(true);
        }
        for (const field of ["query", "body"] as const) {
          for (const binding of op[field]) {
            const [kind, name] = binding.source.split(":");
            if (kind === "positional") {
              expect(positionalNames.has(name!), `${command.name} ${field} source ${binding.source}`).toBe(true);
            } else if (kind === "option") {
              expect(optionNames.has(name!), `${command.name} ${field} source ${binding.source}`).toBe(true);
            } else {
              expect(["const", "derived"]).toContain(kind);
            }
          }
        }
      }
    }
  });

  // Scope: request forwarding through call(), not screen reachability. The
  // component binding and test id for each command are checked by
  // contractBinding.test.ts; this loop only proves the shared transport sends
  // the operation the generated contract declares.
  it("forwards every declared command operation through call() with its method, route, query, and body", async () => {
    const seen: { method: string; path: string; query: string; body: string | null }[] = [];
    globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
      const raw = String(input);
      const [rawPath = "", ...rawQuery] = raw.split("?");
      seen.push({
        method: (init?.method ?? "GET").toUpperCase(),
        path: decodeURIComponent(rawPath.replace(/^\/api\/v1/, "")),
        query: decodeURIComponent(rawQuery.join("?")),
        body: typeof init?.body === "string" ? init.body : null,
      });
      return respond({});
    }) as typeof fetch;
    setProfile(DEFAULT_PROFILE);

    const ids: Record<string, string> = {
      run_id: API.run_id,
      candidate_run_id: API.run_id,
      baseline_run_id: API.run_id,
      config_id: API.config_id,
      data_version: API.dataset_id,
      pack_id: API.pack_id,
      strategy_pack_id: API.pack_id,
      model_artifact_id: API.strategy_model_artifact_id,
      signal_id: API.signal_id,
      stage_run_id: API.stage_id,
      mark_id: "mark-1",
      session_id: "session-cli",
      sim_id: "sim-1",
      improvement_id: "IMPROVEMENT-2026-01-01-01",
      tier: "model",
      chart: "0",
      name: "parity",
    };
    const route = (path: string): string =>
      path.replace(/\{([^}]+)\}/g, (_, name: string) => ids[name] ?? "x");
    const valueFor = (command: CommandSpec, source: string): string => {
      const [kind, name = ""] = source.split(":");
      if (kind === "option") {
        const option = command.options.find((item) => item.name === name);
        return option?.default ?? option?.values[0] ?? (option?.kind === "flag" ? "true" : ids[name] ?? "x");
      }
      if (kind === "positional") {
        const positional = command.positionals.find((item) => item.name === name);
        return ids[name] ?? positional?.values[0] ?? "x";
      }
      if (kind === "derived") return ids[name] ?? "x";
      return name === "" ? "x" : name;
    };

    for (const command of GENERATED_COMMANDS) {
      for (const op of command.ops) {
        if (op.method === "LOCAL") continue;
        const query = new URLSearchParams();
        for (const binding of op.query) {
          query.set(binding.name, valueFor(command, binding.source));
        }
        const queryText = query.toString();
        const body =
          op.body.length === 0
            ? undefined
            : JSON.stringify(
                Object.fromEntries(
                  op.body.map((binding) => [binding.name, valueFor(command, binding.source)]),
                ),
              );
        const path = route(op.path);
        await call<unknown>(`${path}${queryText === "" ? "" : `?${queryText}`}`, {
          method: op.method,
          ...(body === undefined ? {} : { body }),
        });
        expect(
          seen,
          `${command.name} ${op.id} did not send its declared operation`,
        ).toContainEqual({
          method: op.method,
          path,
          query: decodeURIComponent(queryText),
          body: body ?? null,
        });
      }
    }
  });

  it("the fixture artifact matches its recorded size and digest", async () => {
    const bytes = new TextEncoder().encode(API.artifact.body);
    expect(bytes.byteLength).toBe(API.artifact.bytes);
    expect(await sha256Hex(bytes)).toBe(API.artifact.sha256);
    expect(API.responses.run.artifacts[0]?.sha256).toBe(API.artifact.sha256);
    expect(API.responses.run.artifacts[0]?.bytes).toBe(API.artifact.bytes);
  });

  it("a substituted artifact fails the download check", async () => {
    const seeded: ApiFixture = {
      ...API,
      artifact: { ...API.artifact, body: "{\"ok\":false}\n" },
    };
    install(seeded);
    setProfile(seeded.profile);

    const run = await call<RunDetail>(`/runs/${seeded.run_id}`);
    const reference = run.artifacts[0]!;
    await expect(downloadArtifact(seeded.run_id, reference)).rejects.toThrow(
      "does not match the run record",
    );
  });

  it("a seeded fixture divergence fails the comparison", async () => {
    const seeded: ApiFixture = {
      ...API,
      responses: {
        ...API.responses,
        health: { ...API.responses.health, queue_depth: 3 },
      },
    };
    install(seeded);
    const view = await browserView(seeded);

    const divergence = difference(view, EXPECTED);
    expect(divergence).not.toBeNull();
    expect(divergence).toContain('"queue_depth": 3');
  });
});

/**
 * Match one observed path against a surface route template.
 *
 * A `{name}` segment matches one non-empty path segment; no wildcard crosses a
 * slash, so a route cannot silently absorb an unrelated endpoint.
 */
function matchesRoute(path: string, route: string): boolean {
  const observed = path.split("/").filter((segment) => segment.length > 0);
  const expected = route.split("/").filter((segment) => segment.length > 0);
  if (observed.length !== expected.length) {
    return false;
  }
  return expected.every((segment, index) => {
    const value = observed[index] ?? "";
    return segment.startsWith("{") && segment.endsWith("}") ? value.length > 0 : segment === value;
  });
}

describe("parity journeys", () => {
  it("every browser request belongs to a surface route", async () => {
    const seen = install(API);
    await browserView(API);
    const routes = CONTRACT.commands
      .flatMap((entry) => entry.ops)
      .filter((op) => op.method !== "LOCAL")
      .map((op) => op.path);
    for (const request of seen) {
      expect(
        routes.some((route) => matchesRoute(request.path, route)),
        `${request.path} has no surface route`,
      ).toBe(true);
    }
  });

  it("the browser renders a stable error code and message", () => {
    const error = new ApiError(404, "run.not_found", "run is unknown");
    expect(errorText(error)).toBe("run.not_found: run is unknown");
  });
});
