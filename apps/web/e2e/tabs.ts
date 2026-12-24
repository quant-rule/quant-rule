import { expect, type Locator, type Page } from "@playwright/test";

export interface TabSpec {
  readonly id: string;
  readonly name: string;
}

async function expectActivePanel(
  page: Page,
  list: Locator,
  panelPrefix: string,
): Promise<string> {
  const active = list.locator('[role="tab"][aria-selected="true"]');
  await expect(active).toHaveCount(1);
  const id = await active.getAttribute("id");
  expect(id).not.toBeNull();
  const tabId = id!.replace(/^tab-/, "");
  await expect(active).toHaveAttribute("aria-controls", `${panelPrefix}-${tabId}`);
  await expect(active).toHaveAttribute("tabindex", "0");
  const panel = page.locator(`[id="${panelPrefix}-${tabId}"]`);
  await expect(panel).toHaveCount(1);
  await expect(panel).toHaveAttribute("role", "tabpanel");
  await expect(panel).toHaveAttribute("aria-labelledby", id!);
  return tabId;
}

/**
 * Assert the shared tab pattern and exercise its keyboard controls.
 *
 * Every tab names its own panel, only the selected tab is in the tab order,
 * the rendered panel is labelled by the selected tab, and Arrow/Home/End move
 * both focus and selection.
 */
export async function expectTablist(
  page: Page,
  label: string,
  tabs: readonly TabSpec[],
  panelPrefix: string,
  initialId: string,
): Promise<Locator> {
  const list = page.getByRole("tablist", { name: label });
  await expect(list).toBeVisible();
  const buttons = list.getByRole("tab");
  await expect(buttons).toHaveCount(tabs.length);
  expect(await buttons.allInnerTexts()).toEqual(tabs.map((tab) => tab.name));

  const ids = await buttons.evaluateAll((nodes) => nodes.map((node) => node.id));
  expect(new Set(ids).size).toBe(tabs.length);
  for (const [index, tab] of tabs.entries()) {
    const button = buttons.nth(index);
    await expect(button).toHaveAttribute("id", `tab-${tab.id}`);
    await expect(button).toHaveAttribute("aria-controls", `${panelPrefix}-${tab.id}`);
    await expect(button).toHaveAttribute(
      "tabindex",
      tab.id === initialId ? "0" : "-1",
    );
  }
  expect(await expectActivePanel(page, list, panelPrefix)).toBe(initialId);

  const start = tabs.findIndex((tab) => tab.id === initialId);
  const count = tabs.length;
  await list.getByRole("tab", { name: tabs[start]!.name }).focus();
  const steps: readonly [string, number][] = [
    ["ArrowRight", (start + 1) % count],
    ["ArrowLeft", start],
    ["End", count - 1],
    ["Home", 0],
  ];
  for (const [key, nextIndex] of steps) {
    await page.keyboard.press(key);
    const expected = tabs[nextIndex]!;
    const button = list.getByRole("tab", { name: expected.name });
    await expect(button).toBeFocused();
    await expect(button).toHaveAttribute("aria-selected", "true");
    await expect(button).toHaveAttribute("aria-controls", `${panelPrefix}-${expected.id}`);
    for (const [index, tab] of tabs.entries()) {
      await expect(list.getByRole("tab", { name: tab.name })).toHaveAttribute(
        "tabindex",
        index === nextIndex ? "0" : "-1",
      );
    }
    await expectActivePanel(page, list, panelPrefix);
  }
  return list;
}
