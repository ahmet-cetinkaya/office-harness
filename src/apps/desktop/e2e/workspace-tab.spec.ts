// SPDX-License-Identifier: AGPL-3.0-or-later

// The workspace tab of 0091 (phase 1): the file view of one agent in the
// middle region while the agent's terminal stays live, and a Changes part that
// follows the agent's writes by itself.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { ChangedFile } from "../src/modules/files/models/file-view";
import {
  attachRequests,
  countRequests,
  sentTerminalInputs,
} from "./support/mock-core";
import { openFilesAction, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  openWindow,
  terminalInput,
} from "./support/window-fixtures";

const DESKTOP = { width: 1440, height: 900 };
const ONE_REGION = { width: 800, height: 900 };
// Terminal frames carry the agent id as a UUID.
const ADA = "11111111-2222-4333-8444-555555555555";
const BO = "agent-bo";
const TAB_NAME = "Ada files, no project";
const SCREEN_TEXT = "build finished, waiting for the next task";
const TYPED_TEXT = "abcdefghij0123456789";
const CHANGES_REQUEST = "agent.files.changes";
/** The status line of the Changes part; the time follows after white space. */
const UPDATED_LINE = /^Updated\s/;
/** SC-002: a write of the agent shows within this time. */
const LIVE_BUDGET_MS = 4_000;
const WRITE_COUNT = 10;
/** SC-003: the delay of one load, and the wait that follows it (twice that). */
const SLOW_LOAD_MS = 8_000;
const SLOW_WAIT_MS = 16_000;
const SLOW_TEST_TIMEOUT_MS = 90_000;
/** More than the 2 second interval of a live load. */
const QUIET_MS = 4_500;

const MAIN_PATH = "src/main.txt";

function mainDiff(newLine: string): string {
  return [
    "@@ -1,3 +1,4 @@",
    " first line",
    "-second line",
    `+${newLine}`,
    "+inserted line",
    " third line",
    "",
  ].join("\n");
}

const SCROLL_PATH = "scroll.txt";
const SCROLL_LINE_COUNT = 150;
const SCROLL_TOP = 1_500;

/** A diff of two hunks: a small one that changes, and a long one to scroll in. */
function scrollDiff(newLine: string): string {
  const context = Array.from(
    { length: SCROLL_LINE_COUNT },
    (_, index) => ` context ${100 + index}`,
  );
  return [
    "@@ -1,2 +1,2 @@",
    "-old a",
    `+${newLine}`,
    `@@ -100,${SCROLL_LINE_COUNT} +100,${SCROLL_LINE_COUNT} @@`,
    ...context,
    "",
  ].join("\n");
}

function untracked(path: string): ChangedFile {
  return { path, kind: "untracked", old_path: null, secret: false };
}

async function openWorkspace(
  page: Page,
  viewport = DESKTOP,
  withBo = false,
): Promise<void> {
  await page.setViewportSize(viewport);
  await openWindow(page, {
    agents: [agent(ADA, "Ada"), ...(withBo ? [agent(BO, "Bo")] : [])],
    snapshots: { [ADA]: SCREEN_TEXT },
  });
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openFilesAction(page);
}

const workspaceTabs = (page: Page): Locator =>
  page.getByRole("list", { name: "Open views" }).locator("[data-file-tab]");
const workspaceTab = (page: Page): Locator =>
  page
    .getByRole("list", { name: "Open views" })
    .getByRole("button", { name: TAB_NAME, exact: true });
const workspaceMain = (page: Page): Locator =>
  page.getByRole("main", { name: TAB_NAME });
const fileView = (page: Page): Locator =>
  workspaceMain(page).getByRole("region", { name: "Files" });
const terminalOf = (page: Page): Locator =>
  agentRegion(page).getByRole("group", { name: "Live terminal of Ada" });
const screenOf = (page: Page): Locator =>
  agentRegion(page).locator(".xterm-accessibility-tree");
const treeItem = (page: Page, path: string): Locator =>
  fileView(page).locator(`[role="treeitem"][data-path="${path}"]`);
const changedFiles = (page: Page): Locator =>
  page.getByRole("list", { name: "Changed files" });
const diffRegion = (page: Page): Locator =>
  page.getByRole("region", { name: "Diff" });

async function showChangesPart(page: Page): Promise<void> {
  await page
    .getByRole("tablist", { name: "File view parts" })
    .getByRole("tab", { name: "Changes", exact: true })
    .click();
}

async function openChange(page: Page, path: string): Promise<void> {
  await changedFiles(page)
    .getByRole("button", { name: new RegExp(path.replace(".", "\\.")) })
    .click();
}

async function setChanges(
  page: Page,
  files: ChangedFile[],
  diffs: Record<string, string> = {},
): Promise<void> {
  await page.evaluate(
    ([nextFiles, nextDiffs]) =>
      window.__mockCore.setChanges(
        nextFiles as ChangedFile[],
        nextDiffs as Record<string, string>,
      ),
    [files, diffs],
  );
}

function modified(path: string): ChangedFile {
  return { path, kind: "modified", old_path: null, secret: false };
}

test.describe("US1: files beside the terminal", () => {
  test("S1: Files shows the workspace tab on its Files part and the terminal stays as it was", async ({
    page,
  }) => {
    await page.setViewportSize(DESKTOP);
    await openWindow(page, {
      agents: [agent(ADA, "Ada")],
      snapshots: { [ADA]: SCREEN_TEXT },
    });
    await openView(page, "Organization");
    await agentTreeRow(page, "Ada").click();
    await expect(screenOf(page)).toContainText(SCREEN_TEXT);

    await openFilesAction(page);

    await expect(workspaceTab(page)).toHaveAttribute("aria-current", "page");
    await expect(workspaceTab(page)).toContainText("Ada files");
    await expect(fileView(page)).toBeVisible();
    await expect(
      page
        .getByRole("tablist", { name: "File view parts" })
        .getByRole("tab", { name: "Files", exact: true }),
    ).toHaveAttribute("aria-selected", "true");
    await expect(treeItem(page, "src")).toBeVisible();
    await expect(
      agentRegion(page).getByRole("tab", { name: "Terminal" }),
    ).toHaveAttribute("aria-selected", "true");
    await expect(screenOf(page)).toContainText(SCREEN_TEXT);
    expect(await attachRequests(page)).toBe(1);
  });

  test("S2 and SC-001: 20 typed characters reach the CLI with one attach and an unchanged tab", async ({
    page,
  }) => {
    await openWorkspace(page);
    await expect.poll(() => attachRequests(page)).toBe(1);
    const tabsBefore = await workspaceTabs(page).allInnerTexts();

    await terminalInput(page, "Ada").focus();
    await page.keyboard.type(TYPED_TEXT);

    // One request is in flight at a time, so fast typing may share a request.
    await expect
      .poll(async () => (await sentTerminalInputs(page)).join(""))
      .toBe(TYPED_TEXT);
    expect(await attachRequests(page)).toBe(1);
    expect(await workspaceTabs(page).allInnerTexts()).toEqual(tabsBefore);
    await expect(workspaceTab(page)).toHaveAttribute("aria-current", "page");
    await expect(treeItem(page, "src")).toBeVisible();
  });

  test("S3: the workspace tab keeps its agent when another agent is selected", async ({
    page,
  }) => {
    await openWorkspace(page, DESKTOP, true);
    await openView(page, "Organization");
    await agentTreeRow(page, "Bo").click();
    await expect(
      agentRegion(page).getByRole("heading", { name: "Bo", level: 2 }),
    ).toBeVisible();

    await workspaceTab(page).click();

    await expect(workspaceMain(page)).toBeVisible();
    await expect(workspaceTab(page)).toContainText("Ada files");
    await expect(treeItem(page, "src")).toBeVisible();
    await expect(
      agentRegion(page).getByRole("heading", { name: "Bo", level: 2 }),
    ).toBeVisible();
  });

  test("S4: Files again shows the tab of that agent and opens no second one", async ({
    page,
  }) => {
    await openWorkspace(page);
    await expect(workspaceTabs(page)).toHaveCount(1);
    await openView(page, "Organization");
    await expect(workspaceMain(page)).toBeHidden();

    await openFilesAction(page);

    await expect(workspaceMain(page)).toBeVisible();
    await expect(workspaceTabs(page)).toHaveCount(1);
  });

  test("S5: a file of its Files part opens as a file tab of that agent", async ({
    page,
  }) => {
    await openWorkspace(page);

    await treeItem(page, "notes.txt").focus();
    await page.keyboard.press("Enter");

    await expect(
      page
        .getByRole("list", { name: "Open views" })
        .getByRole("button", { name: "notes.txt of Ada", exact: true }),
    ).toBeVisible();
    await expect(workspaceTabs(page)).toHaveCount(2);
    await expect(workspaceTabs(page).first()).toContainText("Ada files");
  });

  test("archiving the agent closes its workspace tab and removes the Files action", async ({
    page,
  }) => {
    await openWorkspace(page);
    await expect(workspaceTabs(page)).toHaveCount(1);

    await page.evaluate(
      (id) => window.__mockCore.archive.archiveElsewhere(id),
      ADA,
    );

    await expect(workspaceTabs(page)).toHaveCount(0);
    await expect(
      agentRegion(page).getByRole("button", { name: "Files of this agent" }),
    ).toHaveCount(0);
  });

  test("the one-region layout shows the tab and the terminal one at a time", async ({
    page,
  }) => {
    await openWorkspace(page, ONE_REGION);

    await expect(workspaceMain(page)).toBeVisible();
    await expect(page.getByRole("main", { name: "Agent" })).toBeHidden();
    await expect(page.getByRole("main")).toHaveCount(1);

    await openView(page, "Organization");
    await agentTreeRow(page, "Ada").click();

    await expect(page.getByRole("main", { name: "Agent" })).toBeVisible();
    await expect(terminalOf(page)).toBeVisible();
    await expect(workspaceMain(page)).toBeHidden();
    await expect(page.getByRole("main")).toHaveCount(1);
  });

  test("a window with a workspace tab shows no new accessibility violation", async ({
    page,
  }) => {
    await openWorkspace(page);
    await expectNoViolations(page);

    await showChangesPart(page);
    await openChange(page, MAIN_PATH);
    await expect(diffRegion(page)).toBeVisible();
    await expectNoViolations(page);
  });
});

test.describe("US2: the diff follows the agent", () => {
  test("S1 and SC-002: 10 of 10 writes show in the list and the open diff within 4 seconds", async ({
    page,
  }) => {
    test.setTimeout(SLOW_TEST_TIMEOUT_MS * 2);
    await openWorkspace(page);
    const files = [modified(MAIN_PATH)];
    await setChanges(page, files, { [MAIN_PATH]: mainDiff("write 0") });
    await showChangesPart(page);
    await openChange(page, MAIN_PATH);
    await expect(diffRegion(page)).toContainText("write 0");
    await expect(page.getByText(UPDATED_LINE)).toBeVisible();

    const written = [...files];
    for (let index = 1; index <= WRITE_COUNT; index += 1) {
      const path = `live-${index}.txt`;
      written.push(untracked(path));
      await setChanges(page, written, {
        [MAIN_PATH]: mainDiff(`write ${index}`),
      });

      await expect(
        changedFiles(page).getByRole("button", {
          name: new RegExp(`live-${index}\\.txt`),
        }),
      ).toBeVisible({ timeout: LIVE_BUDGET_MS });
      await expect(diffRegion(page)).toContainText(`write ${index}`, {
        timeout: LIVE_BUDGET_MS,
      });
    }
  });

  test("S2: an update of a hunk above keeps the line at the top of the diff", async ({
    page,
  }) => {
    await openWorkspace(page);
    await setChanges(page, [modified(SCROLL_PATH)], {
      [SCROLL_PATH]: scrollDiff("new a"),
    });
    await showChangesPart(page);
    await openChange(page, SCROLL_PATH);
    await expect(diffRegion(page)).toContainText("new a");
    await diffRegion(page).evaluate((element, top) => {
      element.scrollTop = top;
    }, SCROLL_TOP);
    expect(
      await diffRegion(page).evaluate((element) => element.scrollTop),
    ).toBeGreaterThan(0);
    const topRow = () =>
      diffRegion(page).evaluate((element) => {
        const regionTop = element.getBoundingClientRect().top;
        const rows = [...element.querySelectorAll("[data-line-key]")];
        const top = rows.find(
          (row) => row.getBoundingClientRect().bottom > regionTop,
        );
        return top?.textContent?.replace(/\s+/g, " ").trim() ?? null;
      });
    const before = await topRow();
    expect(before).toContain("context");

    await setChanges(page, [modified(SCROLL_PATH)], {
      [SCROLL_PATH]: scrollDiff("new b"),
    });

    await expect(diffRegion(page)).toContainText("new b", {
      timeout: LIVE_BUDGET_MS,
    });
    expect(await topRow()).toBe(before);
  });

  test("S4 and SC-003: after a load of 8 seconds the next starts no sooner than 16 seconds after it ended, and the part says so", async ({
    page,
  }) => {
    test.setTimeout(SLOW_TEST_TIMEOUT_MS);
    await openWorkspace(page);
    await page.evaluate(
      (ms) => window.__mockCore.delayFileView(ms),
      SLOW_LOAD_MS,
    );
    await showChangesPart(page);
    await expect(page.getByText(UPDATED_LINE)).toBeVisible({
      timeout: SLOW_LOAD_MS * 2,
    });
    const endedAt = Date.now();
    expect(await countRequests(page, CHANGES_REQUEST)).toBe(1);
    // The text rounds up, and a load takes a few milliseconds over 8 seconds.
    await expect(page.getByText(/^Updates every 1[67] seconds$/)).toBeVisible();

    const quietUntil = endedAt + SLOW_WAIT_MS - 2_000;
    await page.waitForTimeout(Math.max(0, quietUntil - Date.now()));
    expect(await countRequests(page, CHANGES_REQUEST)).toBe(1);

    await expect
      .poll(() => countRequests(page, CHANGES_REQUEST), { timeout: 10_000 })
      .toBe(2);
  });

  test("a part that does not show loads nothing by itself", async ({
    page,
  }) => {
    await openWorkspace(page);
    await page.waitForTimeout(QUIET_MS);
    expect(await countRequests(page, CHANGES_REQUEST)).toBe(0);
  });

  test("a tab that is hidden loads nothing by itself", async ({ page }) => {
    await openWorkspace(page);
    await showChangesPart(page);
    await expect(page.getByText(UPDATED_LINE)).toBeVisible();
    await expect
      .poll(() => countRequests(page, CHANGES_REQUEST))
      .toBeGreaterThan(1);

    await openView(page, "Organization");
    await expect(workspaceMain(page)).toBeHidden();
    await page.waitForTimeout(500);
    const hidden = await countRequests(page, CHANGES_REQUEST);
    await page.waitForTimeout(QUIET_MS);
    expect(await countRequests(page, CHANGES_REQUEST)).toBe(hidden);
  });
});
