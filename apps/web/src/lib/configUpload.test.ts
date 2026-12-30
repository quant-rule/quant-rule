import { describe, expect, it } from "bun:test";

import { configUploadName } from "./configUpload";

describe("the config upload default name", () => {
  it("uses the selected directory basename like the shell", () => {
    expect(
      configUploadName("", [
        { name: "run.json", webkitRelativePath: "my-config/run.json" },
        { name: "model.json", webkitRelativePath: "my-config/model.json" },
      ]),
    ).toBe("my-config");
  });

  it("keeps an explicit trimmed name", () => {
    expect(
      configUploadName("  chosen  ", [
        { name: "run.json", webkitRelativePath: "my-config/run.json" },
      ]),
    ).toBe("chosen");
  });

  it("falls back to the flat file name or config", () => {
    expect(configUploadName("", [{ name: "run.json" }])).toBe("run.json");
    expect(configUploadName("", [])).toBe("config");
  });
});
