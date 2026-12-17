// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import { REPOSITORY_URL } from "../src/modules/about/models/project-links";
import { installMockCore } from "./support/mock-core";
import { openView } from "./support/navigation";

const ERROR_NAME = "The office did not load.";
const REPORT_BUTTON = "Report this problem";
const REPOSITORY_NEW_ISSUE = `${REPOSITORY_URL}/issues/new`;

/** An office whose tree read fails, so the Organization view shows an error display. */
async function openErrorDisplay(
  page: Page,
  mock: { linkOpenFailure?: { code: string; message: string } } = {},
): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [],
      projects: [{ id: "project-site", name: "Site", folder: "/work/site" }],
    },
    hierarchyTreeFailure: {
      code: "internal",
      message: "the tree read broke at /home/someone/secret",
    },
    ...mock,
  });
  await page.goto("/");
  await openView(page, "Organization");
  await expect(page.getByText(ERROR_NAME)).toBeVisible();
}

async function openReportWindow(page: Page) {
  await page.getByRole("button", { name: REPORT_BUTTON }).first().click();
  const report = page.getByRole("dialog", { name: REPORT_BUTTON });
  await expect(report).toBeVisible();
  await expect(report.getByLabel("Body")).toBeVisible();
  return report;
}

async function openedLinks(page: Page): Promise<string[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter((call) => call.command === "open_repository_link")
    .map((call) => String(call.args.url));
}

test("an error display has a Report button after its message that opens the Report window within 1 second", async ({
  page,
}) => {
  await openErrorDisplay(page);
  const started = Date.now();
  const report = await openReportWindow(page);
  expect(Date.now() - started).toBeLessThan(1_000);
  await expect(report).toContainText("public on GitHub");
  await expect(report.getByLabel("Title")).toHaveValue(ERROR_NAME);
  const body = await report.getByLabel("Body").inputValue();
  expect(body).toContain("### Context");
  expect(body).toContain("### Details");
  expect(body).toContain("### Checklist");
  expect(body).not.toContain("the tree read broke");
  expect(body).not.toContain("/home/someone");
  // Nothing leaves the computer before the person selects the button.
  expect(await openedLinks(page)).toEqual([]);
});

test("the Report button does not change what a screen reader announces for the error", async ({
  page,
}) => {
  await openErrorDisplay(page);
  const alert = page.getByRole("alert").filter({ hasText: ERROR_NAME });
  await expect(alert).not.toContainText(REPORT_BUTTON);
});

test("Copy puts the shown text on the clipboard and says so", async ({
  page,
}) => {
  await openErrorDisplay(page);
  const report = await openReportWindow(page);
  await report.getByRole("button", { name: "Copy" }).click();
  await expect(report.getByRole("status")).toHaveText("Copied.");
  const title = await report.getByLabel("Title").inputValue();
  const body = await report.getByLabel("Body").inputValue();
  expect(await page.evaluate(() => window.__mockCore.readClipboard())).toBe(
    `${title}\n\n${body}`,
  );
});

test("Open GitHub issue opens the new-issue page, keeps the window open, and says what to do if the page shows no text", async ({
  page,
}) => {
  await openErrorDisplay(page);
  const report = await openReportWindow(page);
  await report.getByRole("button", { name: "Open GitHub issue" }).click();
  await expect.poll(() => openedLinks(page)).toHaveLength(1);
  const [link] = await openedLinks(page);
  expect(
    link.startsWith(`${REPOSITORY_NEW_ISSUE}?template=bug_report.md`),
  ).toBe(true);
  expect(link.length).toBeLessThanOrEqual(8_000);
  await expect(report.getByRole("status")).toContainText(
    "The browser opened. If the page shows no text, select Copy",
  );
  await expect(report).toBeVisible();
});

test("a browser that cannot open keeps the window and says so", async ({
  page,
}) => {
  await openErrorDisplay(page, {
    linkOpenFailure: { code: "internal", message: "no browser" },
  });
  const report = await openReportWindow(page);
  await report.getByRole("button", { name: "Open GitHub issue" }).click();
  await expect(report.getByRole("status")).toHaveText(
    "Could not open the browser. Select Copy and paste the text into a new issue on GitHub.",
  );
  await expect(report).toBeVisible();
});

test("a copy that fails shows the fallback text", async ({ page }) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [],
      projects: [{ id: "project-site", name: "Site", folder: "/work/site" }],
    },
    hierarchyTreeFailure: { code: "internal", message: "broke" },
    clipboardRefused: true,
  });
  await page.goto("/");
  await openView(page, "Organization");
  const report = await openReportWindow(page);
  await report.getByRole("button", { name: "Copy" }).click();
  await expect(report.getByRole("status")).toHaveText(
    "Could not copy. Select the text and copy it by hand.",
  );
});

test("Close and Escape close only the Report window and focus returns to the Report button", async ({
  page,
}) => {
  await openErrorDisplay(page);
  const button = page.getByRole("button", { name: REPORT_BUTTON }).first();
  const report = await openReportWindow(page);
  // The dialog frame has its own close icon; the footer button is the last.
  await report.getByRole("button", { name: "Close" }).last().click();
  await expect(report).toHaveCount(0);
  await expect(button).toBeFocused();
  await button.click();
  await expect(report).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(report).toHaveCount(0);
  await expect(button).toBeFocused();
});
