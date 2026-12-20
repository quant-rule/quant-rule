import { afterEach, describe, expect, test } from "bun:test";

import { DEFAULT_PROFILE, setProfile } from "./api";
import { fetchElpmReport } from "./models";

const original = globalThis.fetch;

afterEach(() => {
  globalThis.fetch = original;
  setProfile(DEFAULT_PROFILE);
});

describe("the shared ELPM report client", () => {
  test("reads the shared route with the exact query and renders no local projection", async () => {
    const seen: string[] = [];
    globalThis.fetch = (async (input: Parameters<typeof fetch>[0]) => {
      seen.push(String(input));
      return new Response(
        JSON.stringify({
          schema: "quantrule.elpm-report/v1",
          model_version: "model:liquidation-pressure@2026-12-20",
          data_version: `sha256:${"c".repeat(64)}`,
          timeframe: "5m",
          timeframe_secs: 300,
          as_of_bar_index: 2,
          as_of_timestamp: 1704067500,
          available: true,
          unavailable_reason_code: null,
          distribution_coverage_code: 2,
          reference_close: 100,
          window_start_bar_index: 0,
          window_end_bar_index: 2,
          lookback: 3,
          grid: {
            k_min: -10,
            k_max: 10,
            anchor: 100,
            multiplier: 1.0025,
            price_scale: 10000,
            mass_scale: 100,
            boundary_count: 21,
            bin_count: 20,
            grid_hash: `sha256:${"9".repeat(64)}`,
          },
          readings: [{ name: "long_5x_band_a_mass", mass_units: "5" }],
          out_of_range: [{ name: "long_5x_out_of_range_mass", mass_units: null }],
          distribution: [
            {
              side_code: 1,
              leverage_scenario_id: "5x",
              price_bin_index: -3,
              pressure_mass_units: "5",
            },
          ],
          distribution_schema: "quantrule.elpm-distribution/v1",
        }),
        { status: 200, headers: { "content-type": "application/json" } },
      );
    }) as typeof fetch;
    setProfile("default");

    const view = await fetchElpmReport(
      `sha256:${"c".repeat(64)}`,
      "cfg_elpm",
      "5m",
      2,
    );
    expect(seen).toEqual([
      `/api/v1/model/elpm/report?data_version=sha256%3A${"c".repeat(64)}&config_id=cfg_elpm&timeframe=5m&bar=2`,
    ]);
    expect(view.schema).toBe("quantrule.elpm-report/v1");
    expect(view.distribution_coverage_code).toBe(2);
    expect(view.grid.grid_hash).toBe(`sha256:${"9".repeat(64)}`);
    expect(view.distribution[0]?.pressure_mass_units).toBe("5");
    expect(view.out_of_range[0]?.mass_units).toBeNull();
  });
});
