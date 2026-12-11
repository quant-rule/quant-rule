import type { Page } from "@playwright/test";
import { SECTIONS } from "../src/lib/capabilities";

/**
 * Open a screen by its generated label through the hash route.
 *
 * The tests that are not about the tab strip should not have to click through
 * the group tab first: that would display the group's first screen for a frame
 * and fire an extra read. Setting the hash keeps the single-page flow and goes
 * straight to the target screen.
 */
export async function openScreen(page: Page, label: string): Promise<void> {
  const screen = SECTIONS.find((candidate) => candidate.label === label);
  if (screen === undefined) {
    throw new Error(`no screen labelled ${label}`);
  }
  const current = await page.evaluate(() => window.location.hash);
  if (current.split("?")[0] === `#/${screen.id}`) {
    return;
  }
  await page.evaluate((id) => {
    window.location.hash = `#/${id}`;
  }, screen.id);
  await page.waitForFunction(
    (id) => window.location.hash.split("?")[0] === `#/${id}`,
    screen.id,
  );
}
