import { describe, expect, test } from "bun:test";

import {
  SecureContextRequiredError,
  downloadName,
  sha256Hex,
  sha256HexWithSubtle,
} from "./artifacts";

describe("artifact download names", () => {
  test("a nested name keeps its identity", () => {
    expect(downloadName("execution/provenance.json")).toBe(
      "execution__provenance.json",
    );
    expect(downloadName("portfolio/provenance.json")).toBe(
      "portfolio__provenance.json",
    );
  });

  test("traversal and empty segments are refused", () => {
    expect(downloadName("../secret")).toBe("secret");
    expect(downloadName("/etc/passwd")).toBe("etc__passwd");
    expect(downloadName("execution//fills.csv")).toBe("execution__fills.csv");
    expect(downloadName("")).toBe("artifact");
  });
});

describe("artifact hashing", () => {
  test("a non-secure context gets a clear error", async () => {
    await expect(sha256HexWithSubtle(new Uint8Array([1, 2, 3]), undefined)).rejects.toBeInstanceOf(
      SecureContextRequiredError,
    );
    await expect(sha256HexWithSubtle(new Uint8Array([1, 2, 3]), undefined)).rejects.toThrow(
      "HTTPS or localhost",
    );
  });

  test("a secure context hashes the bytes", async () => {
    expect(await sha256Hex(new TextEncoder().encode("abc"))).toBe(
      "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    );
  });
});
