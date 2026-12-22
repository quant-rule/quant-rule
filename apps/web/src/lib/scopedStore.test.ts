import { describe, expect, it } from "bun:test";

import { createScopedStore } from "./scopedStore";

interface State {
  items: string[];
}

function newStore() {
  let current: State = { items: ["existing"] };
  const scoped = createScopedStore(
    () => current,
    (next) => {
      current = next;
    },
    () => ({ items: ["initial"] }),
  );
  return { scoped, read: () => current };
}

describe("createScopedStore", () => {
  it("resets to a fresh initial snapshot and invalidates older generations", () => {
    const { scoped, read } = newStore();
    const before = scoped.begin();
    expect(scoped.isCurrent(before)).toBe(true);

    scoped.reset();

    expect(read()).toEqual({ items: ["initial"] });
    expect(scoped.generation()).toBe(before + 1);
    expect(scoped.isCurrent(before)).toBe(false);
    expect(scoped.isCurrent(scoped.begin())).toBe(true);
  });

  it("writes within the active generation", () => {
    const { scoped, read } = newStore();
    const at = scoped.begin();
    scoped.write({ items: ["new"] });

    expect(read()).toEqual({ items: ["new"] });
    expect(scoped.read()).toEqual({ items: ["new"] });
    expect(scoped.isCurrent(at)).toBe(true);
  });
});
