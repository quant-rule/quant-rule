import { describe, expect, it } from "bun:test";
import { previewCommand } from "./commandPreview";
import { requireCommand } from "./screens";

describe("the equivalent command preview", () => {
  it("uses the command name, positionals, and current option values", () => {
    const command = requireCommand("run.submit");
    const text = previewCommand(command, {
      data_version: "sha256:abc",
      config_id: "cfg_1",
    });
    expect(text).toBe("quantrule run submit sha256:abc cfg_1");
  });

  it("quotes a value with whitespace", () => {
    const command = requireCommand("research.create");
    const text = previewCommand(command, {
      hypothesis: "trend follows",
      tier: "model",
      partition: "model_dev",
      "data-version": "sha256:abc",
      config: "cfg_1",
      "green-criteria": '{"metric":"profit_factor"}',
      "code-commit": "abcdef0",
    });
    expect(text).toContain("--hypothesis 'trend follows'");
    expect(text).toContain("--tier model");
    expect(text).toContain('--green-criteria \'{"metric":"profit_factor"}\'');
  });

  it("adds a flag only when it is set", () => {
    const command = requireCommand("dataset.upload");
    const text = previewCommand(command, {
      "csv-path": new File(["a,b"], "candles.csv"),
      name: "btc",
      tolerant: true,
    });
    expect(text).toBe(
      "quantrule dataset upload <csv-path> --name btc --tolerant",
    );

    const without = previewCommand(command, {
      "csv-path": new File(["a,b"], "candles.csv"),
      name: "",
      tolerant: false,
    });
    expect(without).toBe("quantrule dataset upload <csv-path>");
  });

  it("keeps a required placeholder when the value is empty", () => {
    const command = requireCommand("config.show");
    expect(previewCommand(command, {})).toBe(
      "quantrule config show <config_id>",
    );
  });
});
