/**
 * The conformance gate over the one generated client contract.
 *
 * This suite does not keep a second command or field list. It walks the
 * generated `COMMANDS`/`VIEWS` and proves that the shell table, the browser
 * bindings, the generic form, the generic record renderer, the error catalog,
 * and the action catalog all cover every declared item.
 */
import { describe, expect, it } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { GROUPS, SECTIONS } from "./capabilities";
import {
  ACTIONS,
  COMMANDS,
  CONTRACT_HASH,
  ERRORS,
  VIEWS,
  type FieldSpec,
  type ViewSpec,
} from "./generated/contract";
import { formFields } from "./optionForm";
import { detailRows, tableCells, tableColumns } from "./recordView";
import { SCREEN_BINDINGS } from "./screens";

function sampleField(field: FieldSpec, seen: Set<string>): unknown {
  switch (field.type) {
    case "boolean":
      return true;
    case "integer":
    case "number":
      return 1;
    case "enum":
      return field.values[0] ?? "value";
    case "array":
      return field.item_view === null ? [] : [sampleView(field.item_view, seen)];
    case "object":
      return field.view === null ? {} : sampleView(field.view, seen);
    case "json":
      return {};
    default:
      return "value";
  }
}

function sampleView(name: string, seen: Set<string> = new Set()): Record<string, unknown> {
  if (seen.has(name)) {
    return {};
  }
  const view = VIEWS[name];
  if (view === undefined) {
    throw new Error(`no view ${name}`);
  }
  seen.add(name);
  const value: Record<string, unknown> = {};
  for (const field of view.fields) {
    value[field.name] = sampleField(field, seen);
  }
  seen.delete(name);
  return value;
}

function nestedPaths(view: ViewSpec, prefix = ""): string[] {
  const paths: string[] = [];
  for (const field of view.fields) {
    const path = prefix === "" ? field.name : `${prefix}.${field.name}`;
    paths.push(path);
    if (field.type === "object" && field.view !== null) {
      paths.push(...nestedPaths(VIEWS[field.view]!, path));
    }
    if (field.type === "array" && field.item_view !== null) {
      paths.push(...nestedPaths(VIEWS[field.item_view]!, `${path}[0]`));
    }
  }
  return paths;
}

describe("client conformance", () => {
  it("binds every generated command once and names a real screen", () => {
    expect(COMMANDS.length).toBe(111);
    expect(new Set(COMMANDS.map((command) => command.name)).size).toBe(COMMANDS.length);
    expect(new Set(COMMANDS.map((command) => command.id)).size).toBe(COMMANDS.length);
    expect(new Set(COMMANDS.map((command) => command.browser.test_id)).size).toBe(
      COMMANDS.length,
    );
    expect(Object.keys(SCREEN_BINDINGS).sort()).toEqual(
      COMMANDS.map((command) => command.id).sort(),
    );
    const sections = new Set(SECTIONS.map((section) => section.id));
    for (const command of COMMANDS) {
      expect(command.usage.length, command.name).toBeGreaterThan(0);
      expect(command.output.length, command.name).toBeGreaterThan(0);
      const binding = SCREEN_BINDINGS[command.id];
      expect(binding.component).toBe(command.browser.component);
      expect(binding.testId).toBe(command.browser.test_id);
      expect(sections.has(binding.section), command.name).toBe(true);
    }
  });

  it("classifies every command effect and preview surface", () => {
    for (const command of COMMANDS) {
      expect(["read", "create", "modify", "delete"], command.name).toContain(
        command.effect,
      );
      expect(["none", "form", "confirmation"], command.name).toContain(
        command.preview,
      );
      if (command.effect === "read") {
        expect(command.preview, command.name).toBe("none");
      }
    }
  });

  it("places every screen in one trader-first navigation group", () => {
    expect(SECTIONS).toHaveLength(16);
    const groups = new Set<string>(GROUPS);
    const ids = new Set(SECTIONS.map((section) => section.id));
    expect(ids.size).toBe(SECTIONS.length);
    for (const section of SECTIONS) {
      expect(groups.has(section.group), section.id).toBe(true);
    }
    for (const group of GROUPS) {
      expect(
        SECTIONS.some((section) => section.group === group),
        group,
      ).toBe(true);
    }
  });

  it("renders every declared view field and every nested field", () => {
    expect(Object.keys(VIEWS).length).toBe(161);
    for (const [name, view] of Object.entries(VIEWS)) {
      const value = sampleView(name);
      const rows = detailRows(view, value);
      const paths = new Set(rows.map((row) => row.path));
      for (const path of nestedPaths(view)) {
        expect(paths.has(path), `${name} ${path}`).toBe(true);
      }
      expect(tableColumns(view).map((column) => column.field.name)).toEqual(
        view.fields.map((field) => field.name),
      );
      expect(tableCells(view, value).map((cell) => cell.field)).toEqual(
        view.fields.map((field) => field.name),
      );
    }
  });

  it("generates every option and positional, including positional enums", () => {
    for (const command of COMMANDS) {
      const fields = formFields(command);
      expect(fields.map((field) => field.name), command.name).toEqual([
        ...command.positionals.map((positional) => positional.name),
        ...command.options.map((option) => option.name),
      ]);
      for (const positional of command.positionals) {
        const field = fields.find((candidate) => candidate.name === positional.name);
        expect(field, `${command.name} ${positional.name}`).toBeDefined();
        expect(field?.kind).toBe("positional");
        if (positional.values.length > 0) {
          expect(field?.control, `${command.name} ${positional.name}`).toBe("enum");
          expect(field?.values).toEqual(positional.values);
        }
      }
      for (const option of command.options) {
        const field = fields.find((candidate) => candidate.name === option.name);
        expect(field, `${command.name} ${option.name}`).toBeDefined();
        expect(field?.kind).toBe("option");
        expect(field?.values).toEqual(option.values);
        expect(field?.required).toBe(option.required);
      }
    }
  });

  it("resolves every command error and action through the catalogs", () => {
    const actionSet = new Set(ACTIONS);
    for (const command of COMMANDS) {
      for (const code of command.errors) {
        expect(ERRORS[code], `${command.name} ${code}`).toBeDefined();
      }
      for (const action of command.actions) {
        expect(actionSet.has(action), `${command.name} ${action}`).toBe(true);
      }
    }
    expect(Object.keys(ERRORS).length).toBe(51);
    expect(ACTIONS.length).toBe(15);
  });

  it("carries one stable contract hash", () => {
    expect(CONTRACT_HASH).toMatch(/^sha256:[0-9a-f]{64}$/);
  });

  it("keeps interactive chart markers out of an image-role svg", () => {
    const surface = readFileSync(
      fileURLToPath(new URL("./SimulationChartSurface.svelte", import.meta.url)),
      "utf8",
    );
    expect(surface).not.toContain('role="img"');
    expect(surface).toContain('role="group"');
    expect(surface).toContain('role="button"');
    const chart = readFileSync(
      fileURLToPath(new URL("./SimulationChart.svelte", import.meta.url)),
      "utf8",
    );
    expect(chart).toContain('role="group" aria-label="Mark classes"');
  });

  it("refuses an invented error code in a client error string", () => {
    const files = sourceFiles(fileURLToPath(new URL("../", import.meta.url)));
    const invented: string[] = [];
    for (const file of files) {
      const text = readFileSync(file, "utf8");
      const pattern = /\berror\s*[:=]\s*["`]([a-z][a-z0-9_]*\.[a-z][a-z0-9_]*):/g;
      for (const match of text.matchAll(pattern)) {
        const code = match[1]!;
        if (ERRORS[code] === undefined) {
          invented.push(`${file}: ${code}`);
        }
      }
    }
    expect(invented).toEqual([]);
  });
});

function sourceFiles(directory: string): string[] {
  const found: string[] = [];
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) {
      if (entry.name === "generated") {
        continue;
      }
      found.push(...sourceFiles(path));
    } else if (entry.name.endsWith(".ts") || entry.name.endsWith(".svelte")) {
      found.push(path);
    }
  }
  return found;
}
