/**
 * Fixture transport for the cross-client parity test.
 *
 * The transport stubs `globalThis.fetch` at the boundary so the browser view
 * is built from the shared fixture without a gateway process.
 */
import type {
  BaselineRecord,
  ImprovementComparison,
  ImprovementRunDetail,
  ImprovementRunSummary,
  InvalidationRecord,
} from "./research";
import type { PackRecord, PackSummary } from "./packs";
import type { ArtifactRecord, SignalResponse } from "./signals";
import type { StageFetchView } from "./stage";
import type {
  ConfigSummary,
  DatasetRecord,
  DatasetSummary,
  HealthReport,
  InspectEvents,
  ProfileSummary,
  RunDetail,
  RunDigest,
  RunLineage,
  RunSummary,
  StageEventView,
  StageRunDetail,
  StageRunSummary,
  StageSubmitResponse,
  TimeframeInspection,
} from "./types";

export interface ParityResponses {
  health: HealthReport;
  datasets: DatasetSummary[];
  dataset: DatasetRecord;
  configs: ConfigSummary[];
  runs: RunSummary[];
  run: RunDetail;
  candles: DatasetSummary;
  timeframes: TimeframeInspection;
  events: InspectEvents;
  digest: RunDigest;
  profiles: ProfileSummary[];
  stage_submit: StageSubmitResponse;
  stage_list: StageRunSummary[];
  stage: StageRunDetail;
  stage_cancelled: StageRunDetail;
  stage_events: StageEventView;
  stage_fetch: StageFetchView;
  stage_delete: { stage_run_id: string };
  stage_run_strategy: StageSubmitResponse;
  strategy_stage: StageRunDetail;
  strategy_explain: Record<string, unknown>;
  stage_run_portfolio: StageSubmitResponse;
  portfolio_stage: StageRunDetail;
  research_create: ImprovementRunDetail;
  research_submit: ImprovementRunDetail;
  research_list: ImprovementRunSummary[];
  research: ImprovementRunDetail;
  research_compare: ImprovementComparison;
  research_decision: ImprovementRunDetail;
  baselines: BaselineRecord[];
  baseline: BaselineRecord;
  invalidations: InvalidationRecord[];
  packs: PackSummary[];
  pack: PackRecord;
  pack_create: PackRecord;
  pack_validated: PackRecord;
  pack_frozen: PackRecord;
  pack_retired: PackRecord;
  signal: ArtifactRecord;
  signals: ArtifactRecord[];
  signal_create: SignalResponse;
  lineage: RunLineage;
}

export interface ApiFixture {
  profile: string;
  dataset_id: string;
  config_id: string;
  run_id: string;
  timeframe: string;
  stage_id: string;
  stage_timeframe: string;
  strategy_stage_id: string;
  strategy_model_artifact_id: string;
  portfolio_stage_id: string;
  portfolio_decisions_artifact_id: string;
  research_id: string;
  pack_id: string;
  signal_id: string;
  elpm_report: Record<string, unknown>;
  pack_artifact: {
    body: string;
    bytes: number;
    sha256: string;
  };
  signal_artifact: {
    body: string;
    bytes: number;
    sha256: string;
  };
  commands: string[];
  artifact: {
    name: string;
    body: string;
    bytes: number;
    sha256: string;
  };
  stage_artifacts: {
    name: string;
    body: string;
    bytes: number;
    sha256: string;
  }[];
  strategy_artifacts: {
    name: string;
    body: string;
    bytes: number;
    sha256: string;
  }[];
  portfolio_artifacts: {
    name: string;
    body: string;
    bytes: number;
    sha256: string;
  }[];
  responses: ParityResponses;
}

export interface Seen {
  path: string;
  method: string;
  query: string;
  body: string | null;
  profile: string | null;
  contract: string | null;
}

export function respond(value: unknown, status = 200): Response {
  return new Response(JSON.stringify(value), {
    status,
    headers: { "content-type": "application/json" },
  });
}

/** Serve the shared responses at the `fetch` boundary and record the profile. */
export function install(fixture: ApiFixture): Seen[] {
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const raw = String(input);
    const [rawPath = "", ...rawQuery] = raw.split("?");
    const path = decodeURIComponent(rawPath.replace(/^\/api\/v1/, ""));
    const query = decodeURIComponent(rawQuery.join("?"));
    const method = (init?.method ?? "GET").toUpperCase();
    const headers = new Headers(init?.headers);
    seen.push({
      path: path!,
      method,
      query,
      body: typeof init?.body === "string" ? init.body : null,
      profile: headers.get("X-QuantRule-Profile"),
      contract: headers.get("X-QuantRule-Client-Contract"),
    });

    if (path === "/stages/model/runs" && method === "POST") {
      return respond(fixture.responses.stage_submit, 202);
    }
    if (path === "/stages/strategy/runs" && method === "POST") {
      return respond(fixture.responses.stage_run_strategy, 202);
    }
    if (path === "/stages/portfolio/runs" && method === "POST") {
      return respond(fixture.responses.stage_run_portfolio, 202);
    }
    if (
      path === `/stages/runs/${fixture.portfolio_stage_id}` &&
      method === "GET"
    ) {
      return respond(fixture.responses.portfolio_stage);
    }
    if (
      path === `/stages/runs/${fixture.strategy_stage_id}` &&
      method === "GET"
    ) {
      return respond(fixture.responses.strategy_stage);
    }
    const strategyArtifact = fixture.strategy_artifacts.find(
      (artifact) =>
        path ===
        `/stages/runs/${fixture.strategy_stage_id}/artifacts/${artifact.name}`,
    );
    if (strategyArtifact !== undefined && method === "GET") {
      return new Response(new TextEncoder().encode(strategyArtifact.body), {
        status: 200,
        headers: { "content-type": "application/octet-stream" },
      });
    }
    if (path === "/stages/runs" && method === "GET") {
      return respond(fixture.responses.stage_list);
    }
    if (path === `/stages/runs/${fixture.stage_id}` && method === "GET") {
      return respond(fixture.responses.stage);
    }
    if (path === `/stages/runs/${fixture.stage_id}/cancel` && method === "POST") {
      return respond(fixture.responses.stage_cancelled);
    }
    if (path === `/stages/runs/${fixture.stage_id}` && method === "DELETE") {
      return new Response(null, { status: 204 });
    }
    const stageArtifact = fixture.stage_artifacts.find(
      (artifact) =>
        path ===
        `/stages/runs/${fixture.stage_id}/artifacts/${artifact.name}`,
    );
    if (stageArtifact !== undefined && method === "GET") {
      return new Response(new TextEncoder().encode(stageArtifact.body), {
        status: 200,
        headers: { "content-type": "application/octet-stream" },
      });
    }
    if (path === "/research/runs" && method === "GET") {
      return respond(fixture.responses.research_list);
    }
    if (path === "/research/runs" && method === "POST") {
      return respond(fixture.responses.research_create, 201);
    }
    if (path === `/research/runs/${fixture.research_id}/submit` && method === "POST") {
      return respond(fixture.responses.research_submit, 202);
    }
    if (path === `/research/runs/${fixture.research_id}` && method === "GET") {
      return respond(fixture.responses.research);
    }
    if (path === `/research/runs/${fixture.research_id}/compare` && method === "GET") {
      return respond(fixture.responses.research_compare);
    }
    if (path === `/research/runs/${fixture.research_id}/decision` && method === "POST") {
      return respond(fixture.responses.research_decision);
    }
    if (path === "/research/baselines" && method === "GET") {
      return respond(fixture.responses.baselines);
    }
    if (path === "/research/baselines/model" && method === "GET") {
      return respond(fixture.responses.baseline);
    }
    if (path === "/research/invalidations" && method === "GET") {
      return respond(fixture.responses.invalidations);
    }
    if (path === "/catalog/packs" && method === "GET") {
      return respond(fixture.responses.packs);
    }
    if (path === "/catalog/packs" && method === "POST") {
      return respond(fixture.responses.pack_create, 201);
    }
    if (path === `/catalog/packs/${fixture.pack_id}` && method === "GET") {
      return respond(fixture.responses.pack);
    }
    if (path === `/catalog/packs/${fixture.pack_id}/validate` && method === "POST") {
      return respond(fixture.responses.pack_validated);
    }
    if (path === `/catalog/packs/${fixture.pack_id}/freeze` && method === "POST") {
      return respond(fixture.responses.pack_frozen);
    }
    if (path === `/catalog/packs/${fixture.pack_id}/retire` && method === "POST") {
      return respond(fixture.responses.pack_retired);
    }
    if (path === `/catalog/packs/${fixture.pack_id}/bytes` && method === "GET") {
      return new Response(new TextEncoder().encode(fixture.pack_artifact.body), {
        status: 200,
        headers: { "content-type": "application/json" },
      });
    }
    if (path === "/signals" && method === "GET") {
      return respond(fixture.responses.signals);
    }
    if (path === "/signals" && method === "POST") {
      return respond(fixture.responses.signal_create, 201);
    }
    if (path === `/signals/${fixture.signal_id}` && method === "GET") {
      return respond(fixture.responses.signal);
    }
    if (path === `/signals/${fixture.signal_id}/bytes` && method === "GET") {
      return new Response(new TextEncoder().encode(fixture.signal_artifact.body), {
        status: 200,
        headers: { "content-type": "application/octet-stream" },
      });
    }
    if (path === `/runs/${fixture.run_id}/lineage` && method === "GET") {
      return respond(fixture.responses.lineage);
    }
    if (path === "/health" || path === "/ready") {
      return respond(fixture.responses.health);
    }
    if (path === "/catalog/datasets") {
      return respond(fixture.responses.datasets);
    }
    if (path === `/catalog/datasets/${fixture.dataset_id}`) {
      return respond(fixture.responses.dataset);
    }
    if (path === "/catalog/configs") {
      return respond(fixture.responses.configs);
    }
    if (path === "/runs") {
      return respond(fixture.responses.runs);
    }
    if (path === `/runs/${fixture.run_id}` && method === "DELETE") {
      return respond({ record_id: fixture.run_id, bytes: 0 });
    }
    if (path === `/runs/${fixture.run_id}/archive` && method === "POST") {
      return respond(fixture.responses.runs[0]);
    }
    if (path === `/runs/${fixture.run_id}`) {
      return respond(fixture.responses.run);
    }
    if (path === `/runs/${fixture.run_id}/digest`) {
      return respond(fixture.responses.digest);
    }
    if (path === `/runs/${fixture.run_id}/artifacts/${fixture.artifact.name}`) {
      return new Response(new TextEncoder().encode(fixture.artifact.body), {
        status: 200,
        headers: { "content-type": "application/octet-stream" },
      });
    }
    if (path === "/inspect/candles") {
      return respond(fixture.responses.candles);
    }
    if (path === "/inspect/timeframes") {
      return respond(fixture.responses.timeframes);
    }
    if (path === "/inspect/events") {
      return respond(fixture.responses.events);
    }
    if (path === "/catalog/datasets" && method === "POST") {
      return respond(fixture.responses.dataset, 201);
    }
    if (path === "/runs" && method === "POST") {
      return respond(
        { run_id: fixture.run_id, status: "queued", created: true },
        202,
      );
    }
    if (path === `/runs/${fixture.run_id}/cancel` && method === "POST") {
      return respond({ ...fixture.responses.run, status: "cancelled" }, 202);
    }
    if (path === "/profiles" && method === "POST") {
      return respond(
        { profile_id: "parity", name: "Parity", datasets: 0, runs: 0, simulations: 0 },
        201,
      );
    }
    if (path === "/simulation/runs" && method === "GET") {
      return respond([
        {
          sim_id: "sim-1",
          premise: "the parity premise",
          status: "draft",
          windows: 1,
          marks: 0,
          bundle: fixture.artifact.sha256,
          marked_windows: 0,
        },
      ]);
    }
    if (path === "/simulation/runs" && method === "POST") {
      return respond({ sim_id: "sim-3" }, 201);
    }
    if (path === "/simulation/runs/sim-1/windows" && method === "POST") {
      return respond({
        sim_id: "sim-1",
        windows: [{ index: 0, start: 0, end: 120 }],
      });
    }
    if (path === "/simulation/runs/sim-1/marks" && method === "POST") {
      return respond({ mark_id: "mark-1" }, 201);
    }
    if (path === "/simulation/runs/sim-1/marks" && method === "GET") {
      return respond({
        sim_id: "sim-1",
        marks: [
          {
            mark_id: "mark-1",
            chart: 0,
            bar: 12,
            marked_time_utc: "2026-11-14T10:00:00Z",
            action: "entry",
            quality: "good",
            side: "long",
            origin: "human",
            note: "",
          },
        ],
      });
    }
    if (path === "/simulation/runs/sim-1/review" && method === "GET") {
      return respond({
        sim_id: "sim-1",
        cells: [
          { human: "good", oracle: "good", pairs: [] },
          { human: "good", oracle: "bad", pairs: [] },
          { human: "good", oracle: "neutral", pairs: [] },
          { human: "bad", oracle: "good", pairs: [] },
          { human: "bad", oracle: "bad", pairs: [] },
          { human: "bad", oracle: "neutral", pairs: [] },
          { human: "neutral", oracle: "good", pairs: [] },
          { human: "neutral", oracle: "bad", pairs: [] },
          { human: "neutral", oracle: "neutral", pairs: [] },
        ],
        matched: [],
        agreed: [],
        disagreed: [],
        human_only: [],
        oracle_only: [],
        windows: [],
      });
    }
    if (path === "/simulation/runs/sim-1/oracle" && method === "POST") {
      return respond({
        sim_id: "sim-1",
        marks: [
          {
            mark_id: "oracle-1",
            chart: 0,
            bar: 80,
            marked_time_utc: "2026-11-14T10:00:00Z",
            action: "entry",
            quality: "good",
            side: "long",
            origin: "oracle",
            note: "",
          },
        ],
      });
    }
    if (path === "/simulation/runs/sim-1/check" && method === "POST") {
      return respond({
        events: 31,
        mean_net: 0.01,
        hit_rate: 0.6,
        control: 60,
        control_mean_net: 0,
        control_hit_rate: 0.5,
        positive_half_years: 3,
        passed: true,
        failures: [],
        verdict: "survives",
      });
    }
    if (path === "/simulation/runs/sim-1/decision" && method === "POST") {
      return respond({ decision: "test", note: "the parity note" });
    }
    if (path === "/model/elpm/report" && method === "GET") {
      return respond(fixture.elpm_report);
    }
    if (path === "/profiles") {
      return respond(fixture.responses.profiles);
    }
    return respond(
      { v: "quantrule.api/v1", error: { code: "test.unhandled", message: path } },
      404,
    );
  }) as unknown as typeof fetch;
  return seen;
}

