import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const enabled = process.env.QR_E2E_ACCOUNTS === "1";
const baseURL = `http://localhost:${process.env.QR_ACCOUNTS_PORT ?? "8081"}`;
const mailpit = process.env.QR_MAILPIT_URL ?? "http://localhost:8025";

async function codeFor(request: APIRequestContext, email: string): Promise<string> {
  for (let attempt = 0; attempt < 30; attempt += 1) {
    const listing = await request.get(`${mailpit}/api/v1/messages?limit=50`);
    const body = (await listing.json()) as {
      messages?: Array<{ ID: string; To?: Array<{ Address: string }> }>;
    };
    const message = body.messages?.find((row) =>
      row.To?.some((to) => to.Address === email),
    );
    if (message !== undefined) {
      const detail = await request.get(`${mailpit}/api/v1/message/${message.ID}`);
      const text = ((await detail.json()) as { Text?: string }).Text ?? "";
      const match = /Code:\s*([A-Z0-9-]+)/.exec(text);
      if (match) {
        return match[1];
      }
    }
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  throw new Error(`no sign-in code for ${email}`);
}

async function signIn(
  page: Page,
  request: APIRequestContext,
  email: string,
): Promise<void> {
  await page.goto(baseURL);
  await expect(page.getByTestId("auth-login")).toBeVisible();
  await page.getByLabel("Email address").fill(email);
  await page.getByRole("button", { name: "Send sign-in link" }).click();
  await expect(page.getByTestId("auth-verify")).toBeVisible();
  const code = await codeFor(request, email);
  await page.getByLabel("Sign-in code").fill(code);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByTestId("profile-use")).toBeVisible();
}

test("two browser contexts keep Alice and Bob in their own profiles", async ({
  browser,
  request,
}) => {
  test.skip(!enabled, "set QR_E2E_ACCOUNTS=1 and run make accounts-seed first");
  const aliceContext = await browser.newContext();
  const bobContext = await browser.newContext();
  try {
    const alice = await aliceContext.newPage();
    const bob = await bobContext.newPage();
    await signIn(alice, request, "alice@quantrule.test");
    await signIn(bob, request, "bob@quantrule.test");

    await expect(alice.getByTestId("profile-use")).toContainText("alice-research");
    await expect(alice.getByTestId("profile-use")).not.toContainText("bob-research");
    await expect(bob.getByTestId("profile-use")).toContainText("bob-research");
    await expect(bob.getByTestId("profile-use")).not.toContainText("alice-research");
  } finally {
    await aliceContext.close();
    await bobContext.close();
  }
});
