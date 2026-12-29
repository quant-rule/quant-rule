import { expect, test } from "@playwright/test";
import type { Page } from "@playwright/test";

import { installFixture } from "./fixtures";
import { openScreen } from "./navigation";

function watchMutations(page: Page): string[] {
  const calls: string[] = [];
  page.on("request", (request) => {
    if (["POST", "PUT", "PATCH", "DELETE"].includes(request.method())) {
      calls.push(`${request.method()} ${new URL(request.url()).pathname}`);
    }
  });
  return calls;
}

test("an unreachable gateway disables mutation controls and sends no write", async ({
  page,
}) => {
  await installFixture(page, { unreachable: true });
  const mutations = watchMutations(page);
  await page.goto("/#/datasets");

  const upload = page.getByTestId("dataset-upload").getByRole("button", { name: "Upload" });
  await expect(upload).toBeDisabled();

  await openScreen(page, "Configs");
  await expect(
    page.getByTestId("config-upload").getByRole("button", { name: "Upload" }),
  ).toBeDisabled();
  await expect(page.getByTestId("run-submit-selected")).toBeDisabled();

  await openScreen(page, "Research");
  await expect(page.getByRole("button", { name: "Validate preflight" })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Create pre-registration" })).toBeDisabled();
  expect(mutations).toEqual([]);
});

test("an unauthorized gateway disables mutation controls and sends no write", async ({
  page,
}) => {
  await installFixture(page, {
    token: "qr_browser_token_0123456789abcdef",
  });
  const mutations = watchMutations(page);
  await page.goto("/#/datasets");

  const upload = page.getByTestId("dataset-upload").getByRole("button", { name: "Upload" });
  await expect(upload).toBeDisabled();

  await openScreen(page, "Simulation");
  await expect(page.getByTestId("sim-create-submit")).toBeDisabled();
  await expect(page.getByRole("button", { name: "Create simulation" })).toBeDisabled();
  expect(mutations).toEqual([]);
});
