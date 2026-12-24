import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

const enabled = process.env.QR_E2E_ACCOUNTS === "1";
const baseURL = `http://localhost:${process.env.QR_ACCOUNTS_PORT ?? "8081"}`;
const mailpit = process.env.QR_MAILPIT_URL ?? "http://localhost:8025";

interface MailpitMessage {
  ID: string;
  Subject?: string;
  To?: Array<{ Address: string }>;
}

// Both cases sign in as Alice against the same loopback gateway; run them in
// order so the gateway's sign-in cooldown cannot rate-limit the parallel case.
test.describe.configure({ mode: "serial" });

async function messageIds(request: APIRequestContext): Promise<Set<string>> {
  const listing = await request.get(`${mailpit}/api/v1/messages?limit=200`);
  const body = (await listing.json()) as { messages?: MailpitMessage[] };
  return new Set((body.messages ?? []).map((message) => message.ID));
}

async function codeFor(
  request: APIRequestContext,
  email: string,
  beforeIds: ReadonlySet<string>,
): Promise<string> {
  for (let attempt = 0; attempt < 30; attempt += 1) {
    const listing = await request.get(`${mailpit}/api/v1/messages?limit=200`);
    const body = (await listing.json()) as { messages?: MailpitMessage[] };
    const message = body.messages?.find(
      (row) =>
        !beforeIds.has(row.ID) &&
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
  throw new Error(`no new sign-in code for ${email}`);
}

async function signIn(
  page: Page,
  request: APIRequestContext,
  email: string,
): Promise<void> {
  await page.goto(baseURL);
  await expect(page.getByTestId("auth-login")).toBeVisible();
  // A seeded mailbox already holds an earlier sign-in email for Alice. Wait
  // for a message created after this request instead of reusing that code.
  const beforeIds = await messageIds(request);
  await page.getByLabel("Your email address").fill(email);
  await page.getByRole("button", { name: "Send sign-in email" }).click();
  for (let attempt = 0; attempt < 3; attempt += 1) {
    if (await page.getByTestId("auth-verify").isVisible()) break;
    if (!(await page.getByText("auth.rate_limited").isVisible())) break;
    await page.waitForTimeout(1_100);
    await page.getByRole("button", { name: "Send sign-in email" }).click();
  }
  await expect(page.getByTestId("auth-verify")).toBeVisible();
  const code = await codeFor(request, email, beforeIds);
  await page.getByLabel("Verification code").fill(code);
  await page.getByRole("button", { name: "Verify and sign in" }).click();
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

async function messagesFor(
  request: APIRequestContext,
  email: string,
): Promise<MailpitMessage[]> {
  const listing = await request.get(`${mailpit}/api/v1/messages?limit=200`);
  const body = (await listing.json()) as { messages?: MailpitMessage[] };
  return (body.messages ?? []).filter((row) =>
    row.To?.some((to) => to.Address === email),
  );
}

test("Alice previews, sends, and repeats a run-report email through Mailpit", async ({
  page,
  request,
}) => {
  test.skip(!enabled, "set QR_E2E_ACCOUNTS=1 and run make accounts-seed ARGS=--with-runs");
  test.setTimeout(120_000);
  await signIn(page, request, "alice@quantrule.test");
  await page.goto(`${baseURL}/#/runs`);
  await expect(page.getByTestId("run-table")).toBeVisible();
  const open = page.getByRole("button", { name: /^Open sha256:/ }).first();
  await expect(open).toBeVisible();
  await open.click();
  await page.getByTestId("run-report-open").click();
  await expect(page.getByTestId("run-report")).toBeVisible();
  await expect(page.getByTestId("report-email-recipient")).toHaveText("alice@quantrule.test");

  const beforeMessages = await messagesFor(request, "alice@quantrule.test");
  const before = beforeMessages.length;
  const beforeIds = new Set(beforeMessages.map((message) => message.ID));
  await page.getByTestId("run-email-preview").click();
  const dialog = page.getByTestId("report-email-preview-dialog");
  await expect(dialog).toBeVisible();
  await expect(page.getByTestId("email-preview-recipient")).toHaveText("alice@quantrule.test");
  await expect(page.getByTestId("email-preview-attachments")).toContainText("run-report.pdf");
  await expect(page.getByTestId("email-preview-attachment-counts")).toContainText("included");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await page.waitForTimeout(500);
  expect(
    (await messagesFor(request, "alice@quantrule.test")).length,
    "preview must not dispatch a message",
  ).toBe(before);

  await page.getByTestId("report-email").getByRole("button", { name: "Email report to me" }).click();
  const status = page.getByTestId("report-email-status");
  await expect(status).toBeVisible();
  await expect(status).toContainText("alice@quantrule.test");
  const statusText = (await status.textContent()) ?? "";
  if (statusText.includes("Already accepted")) {
    // A repeated full suite against the same database already accepted this
    // run's email. Verify the idempotent response and that no new mail is sent.
    expect(statusText).toContain(
      "Already accepted; no new message sent to alice@quantrule.test",
    );
    await page.waitForTimeout(500);
    expect((await messagesFor(request, "alice@quantrule.test")).length).toBe(before);
    return;
  }
  await expect(status).toContainText(
    "Accepted by the mail transport for alice@quantrule.test",
  );
  await expect(page.getByTestId("report-email-attachment-table")).toContainText("run-report.pdf");

  let sentId: string | null = null;
  for (let attempt = 0; attempt < 40; attempt += 1) {
    const messages = await messagesFor(request, "alice@quantrule.test");
    const fresh = messages.filter((message) => !beforeIds.has(message.ID));
    if (fresh.length > 0) {
      expect(fresh, "one send dispatches one message").toHaveLength(1);
      sentId = fresh[0]!.ID;
      break;
    }
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  expect(sentId, "Mailpit received the document email").not.toBeNull();
  const detail = await request.get(`${mailpit}/api/v1/message/${sentId}`);
  const message = (await detail.json()) as {
    Subject?: string;
    Attachments?: Array<{ FileName?: string; ContentType?: string }>;
  };
  expect(message.Subject ?? "").toContain("QuantRule run");
  expect(
    (message.Attachments ?? []).some(
      (item) => item.FileName === "run-report.pdf" && item.ContentType === "application/pdf",
    ),
  ).toBe(true);
  const countAfterSend = (await messagesFor(request, "alice@quantrule.test")).length;
  expect(countAfterSend).toBe(before + 1);

  await page.getByTestId("report-email").getByRole("button", { name: "Email report to me" }).click();
  await expect(page.getByTestId("report-email-status")).toContainText(
    "Already accepted; no new message sent to alice@quantrule.test",
  );
  await page.waitForTimeout(500);
  expect((await messagesFor(request, "alice@quantrule.test")).length).toBe(countAfterSend);
});
