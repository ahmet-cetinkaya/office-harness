// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import {
  AGENT_CLEAN,
  AGENT_NOT_REPOSITORY,
  HOSTILE_COMMIT_IMAGE,
  HOSTILE_FILE_IMAGE,
  REMOTE_SITE,
  SCRIPT_FLAG,
  SEEDED_COMMIT_COUNT,
} from "./support/file-fixture";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { applyAppPolicy } from "./support/app-policy";
import { openFilesAction, openView } from "./support/navigation";
import { agentTreeRow } from "./support/window-fixtures";

const SERIOUS_IMPACTS = ["serious", "critical"];
const DESKTOP = { width: 1280, height: 720 };
const ZOOMED_200_PERCENT = { width: 640, height: 720 };
const FIRST_PAGE = 50;
const SLOW_OFFICE_MS = 800;

function agent(id = "agent-ada"): Agent {
  return {
    id,
    name: "Ada",
    command: "claude",
    working_folder: "/work/ada",
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 1_700_000_000_000,
    last_line: null,
  };
}

const FILE_VIEW_PARTS = "File view parts";

/** A tab of the file view's own tab list, not of the agent region's. */
function partTab(page: Page, name: string): Locator {
  return page
    .getByRole("tablist", { name: FILE_VIEW_PARTS })
    .getByRole("tab", { name, exact: true });
}

/** Opens the Files tab of the selected agent, by keyboard. */
async function openFileView(
  page: Page,
  agentId = "agent-ada",
  office: OfficeSeed = {},
): Promise<Locator> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [agent(agentId)], ...office },
  });
  await page.setViewportSize(DESKTOP);
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openFilesAction(page);
  const fileView = page.getByRole("region", { name: "Files" });
  await expect(fileView).toBeVisible();
  return fileView;
}

/** Shows the workspace tab again after a file tab took its place. */
async function showWorkspaceTab(page: Page): Promise<void> {
  await page
    .getByRole("list", { name: "Open views" })
    .getByRole("button", { name: "Ada files, no project", exact: true })
    .click();
}

/** The middle region, where a file tab shows its file. */
function fileTab(page: Page): Locator {
  return page.locator('main[data-region="middle"]');
}

/** The view tab of a file, by the accessible name that holds its agent. */
function fileTabButton(page: Page, path: string): Locator {
  return page
    .getByRole("list", { name: "Open views" })
    .getByRole("button", { name: `${path} of Ada`, exact: true });
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

/** The tree box takes more than this share of the Files region. */
const MIN_TREE_SHARE = 0.3;

function treeItem(page: Page, path: string): Locator {
  return page
    .getByRole("region", { name: "Files" })
    .locator(`[role="treeitem"][data-path="${path}"]`);
}

async function openTreeItem(page: Page, path: string): Promise<void> {
  await treeItem(page, path).focus();
  await page.keyboard.press("Enter");
}

async function openTab(page: Page, name: string): Promise<void> {
  await page.getByRole("tab", { name, exact: true }).click();
}

async function sentFields(
  page: Page,
  kind: string,
): Promise<Record<string, unknown>[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) => call.command === "send_request" && call.args.kind === kind,
    )
    .map((call) => call.args.fields as Record<string, unknown>);
}

async function lastRevealFlag(page: Page, path: string): Promise<unknown> {
  const reads = await sentFields(page, "agent.files.read");
  return reads.filter((fields) => fields.path === path).at(-1)?.reveal;
}

/** Whether the file view sticks out of the viewport or scrolls sideways. */
async function overflowsSideways(fileView: Locator): Promise<boolean> {
  return fileView.evaluate((element) => {
    const box = element.getBoundingClientRect();
    return (
      element.scrollWidth > element.clientWidth ||
      box.left < 0 ||
      box.right > window.innerWidth
    );
  });
}

test.describe("opening and closing", () => {
  test("opens from the Files action, shows the header, and leaves when its tab closes", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    await expect(dialog.getByText("/work/ada")).toBeVisible();
    await expect(dialog.getByText(/^Loaded at\s/)).toBeVisible();
    await expect(
      dialog.getByRole("button", { name: "Refresh", exact: true }),
    ).toBeVisible();
    await expect(partTab(page, "Files")).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await expect(treeItem(page, "src")).toBeVisible();
    await expectNoSeriousViolations(page);

    await page
      .getByRole("button", { name: "Close Ada files, no project" })
      .click();
    await expect(dialog).toBeHidden();
  });

  test("moves between the parts with the arrow keys, Home, and End", async ({
    page,
  }) => {
    await openFileView(page);
    await partTab(page, "Files").focus();
    await page.keyboard.press("ArrowRight");
    await expect(page.getByRole("tab", { name: "Changes" })).toBeFocused();
    await expect(page.getByRole("tab", { name: "Changes" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await page.keyboard.press("End");
    await expect(page.getByRole("tab", { name: "History" })).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await expect(partTab(page, "Files")).toBeFocused();
    await page.keyboard.press("ArrowLeft");
    await expect(page.getByRole("tab", { name: "History" })).toBeFocused();
    await page.keyboard.press("Home");
    await expect(partTab(page, "Files")).toBeFocused();
  });
});

test.describe("the tree", () => {
  test("uses the free height of the region and says what an opened folder leaves out", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    const tree = dialog.getByRole("tree", { name: "Files" });
    const treeHeight = (await tree.boundingBox())?.height ?? 0;
    const regionHeight = (await dialog.boundingBox())?.height ?? 0;
    expect(treeHeight).toBeGreaterThan(regionHeight * MIN_TREE_SHARE);

    await expect(dialog.getByText(/more not shown/)).toHaveCount(0);
    await treeItem(page, "src").focus();
    await page.keyboard.press("ArrowRight");

    await expect(dialog.getByText("7 more not shown in src")).toBeVisible();
  });

  test("lists folders first and follows the tree keyboard pattern", async ({
    page,
  }) => {
    await openFileView(page);
    const paths = await page
      .getByRole("region", { name: "Files" })
      .locator('[role="treeitem"]')
      .evaluateAll((items) =>
        items.map((item) => item.getAttribute("data-path")),
      );
    expect(paths.slice(0, 3)).toEqual(["empty", "src", ".env"]);

    await treeItem(page, "empty").focus();
    await page.keyboard.press("ArrowDown");
    await expect(treeItem(page, "src")).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await expect(treeItem(page, "src")).toHaveAttribute(
      "aria-expanded",
      "true",
    );
    await expect(treeItem(page, "src/main.txt")).toBeVisible();
    await page.keyboard.press("ArrowRight");
    await expect(treeItem(page, "src/main.txt")).toBeFocused();
    await page.keyboard.press("ArrowLeft");
    await expect(treeItem(page, "src")).toBeFocused();
    await page.keyboard.press("ArrowLeft");
    await expect(treeItem(page, "src")).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    await page.keyboard.press("End");
    await expect(treeItem(page, "outside-link")).toBeFocused();
    await page.keyboard.press("Home");
    await expect(treeItem(page, "empty")).toBeFocused();

    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await expect(treeItem(page, "src")).toHaveAttribute(
      "aria-expanded",
      "true",
    );
    await openTreeItem(page, "src/main.txt");
    const content = page.getByRole("region", { name: "File content" });
    await expect(content).toContainText("second line");
    await expectNoSeriousViolations(page);
  });
});

test.describe("every visible state", () => {
  test("shows a loading text while the office answers", async ({ page }) => {
    const dialog = await openFileView(page, "agent-ada", {
      fileViewDelayMs: SLOW_OFFICE_MS,
    });
    await expect(
      dialog.getByRole("status").filter({ hasText: "Loading the folder." }),
    ).toBeVisible();
    await expect(treeItem(page, "src")).toBeVisible();
  });

  test("shows an empty folder", async ({ page }) => {
    const dialog = await openFileView(page);
    await openTreeItem(page, "empty");
    await expect(dialog.getByText("This folder is empty.")).toBeVisible();
  });

  test("shows a text file with line numbers, read only", async ({ page }) => {
    await openFileView(page);
    await openTreeItem(page, "src");
    await openTreeItem(page, "src/main.txt");
    const content = page.getByRole("region", { name: "File content" });
    await expect(content.getByRole("row")).toHaveCount(3);
    await expect(
      content.getByRole("row").nth(1).getByRole("rowheader"),
    ).toHaveText("2");
    await expect(content.getByText("second line")).toBeVisible();
    await expect(content.locator("textarea, input")).toHaveCount(0);
  });

  test("shows the size and the limit of a file that is too large", async ({
    page,
  }) => {
    await openFileView(page);
    await openTreeItem(page, "big.log");
    await expect(
      fileTab(page).getByText(/^This file is 1,048,576 bytes/),
    ).toContainText("512 KiB");
    await expect(
      page.getByRole("region", { name: "File content" }),
    ).toHaveCount(0);
  });

  test("says that a binary file is not shown", async ({ page }) => {
    await openFileView(page);
    await openTreeItem(page, "image.bin");
    await expect(
      fileTab(page).getByText("Binary file, not shown"),
    ).toBeVisible();
  });

  test("says that a link points outside and never asks for its target", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    await openTreeItem(page, "outside-link");
    await expect(
      dialog.getByText(/points outside the agent's working folder/),
    ).toBeVisible();
    await openTreeItem(page, "broken-link");
    await expect(dialog.getByText(/missing or forms a loop/)).toBeVisible();
    const reads = await sentFields(page, "agent.files.read");
    expect(reads).toEqual([]);
  });

  test("says that a name that is not valid UTF-8 cannot be opened", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    await openTreeItem(page, "bad-�name.txt");
    await expect(dialog.getByText(/not valid UTF-8/)).toBeVisible();
    expect(await sentFields(page, "agent.files.read")).toEqual([]);
  });

  test("says that a secret-looking file may hold a secret", async ({
    page,
  }) => {
    await openFileView(page);
    await openTreeItem(page, ".env");
    await expect(
      fileTab(page).getByText("This file may hold a secret"),
    ).toBeVisible();
    await expect(
      fileTab(page).getByRole("button", { name: "Reveal" }),
    ).toBeVisible();
    await expect(page.getByText("API_TOKEN")).toHaveCount(0);
  });

  test("says that the folder is not in a git repository", async ({ page }) => {
    const dialog = await openFileView(page, AGENT_NOT_REPOSITORY);
    await openTab(page, "Changes");
    await expect(
      dialog.getByText("This folder is not in a git repository."),
    ).toBeVisible();
    await openTab(page, "History");
    await expect(
      dialog.getByText("This folder is not in a git repository."),
    ).toBeVisible();
  });

  test("says that there is no change and no commit", async ({ page }) => {
    const dialog = await openFileView(page, AGENT_CLEAN);
    await openTab(page, "Changes");
    await expect(
      dialog.getByText("No change since the last commit."),
    ).toBeVisible();
    await openTab(page, "History");
    await expect(dialog.getByText("No commit yet.")).toBeVisible();
  });

  test("shows a diff, and says when a diff is too large or binary", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    await openTab(page, "Changes");
    await page.getByRole("button", { name: /src\/main\.txt/ }).click();
    await expect(page.getByRole("region", { name: "Diff" })).toContainText(
      "second line changed",
    );
    await page.getByRole("button", { name: /huge\.txt/ }).click();
    await expect(dialog.getByText(/2,500,000 bytes/)).toContainText("512 KiB");
    await page.getByRole("button", { name: /image\.bin/ }).click();
    await expect(dialog.getByText("Binary file, not shown")).toBeVisible();
    await page.getByRole("button", { name: /quiet\.txt/ }).click();
    await expect(
      dialog.getByText("This file has no change here."),
    ).toBeVisible();
  });

  test("shows each failure with its reason and a Refresh action", async ({
    page,
  }) => {
    const reason = "the folder does not exist";
    const dialog = await openFileView(page, "agent-ada", {
      refusals: {
        "agent.files.list": { code: "internal", message: reason },
        "agent.files.changes": {
          code: "internal",
          message: "git did not answer in time",
        },
      },
    });
    await expect(dialog.getByRole("alert")).toContainText(reason);
    await expect(
      dialog.getByRole("tabpanel").getByRole("button", { name: "Refresh" }),
    ).toBeVisible();
    await expectNoSeriousViolations(page);

    await openTab(page, "Changes");
    await expect(dialog.getByRole("alert")).toContainText(
      "git did not answer in time",
    );
    const before = (await sentFields(page, "agent.files.changes")).length;
    await dialog
      .getByRole("tabpanel")
      .getByRole("button", { name: "Refresh" })
      .click();
    await expect
      .poll(async () => (await sentFields(page, "agent.files.changes")).length)
      .toBeGreaterThan(before);
  });
});

test.describe("reveal", () => {
  test("keeps a reveal while its tab stays open and drops it when the tab closes", async ({
    page,
  }) => {
    await openFileView(page);
    await openTreeItem(page, ".env");
    expect(await lastRevealFlag(page, ".env")).toBe(false);
    await expect(page.getByText("API_TOKEN")).toHaveCount(0);

    await fileTab(page).getByRole("button", { name: "Reveal" }).click();
    await expect(page.getByText("API_TOKEN=abc")).toBeVisible();
    expect(await lastRevealFlag(page, ".env")).toBe(true);

    await showWorkspaceTab(page);
    await openTreeItem(page, "notes.txt");
    await expect(fileTab(page).getByText("plain notes")).toBeVisible();
    await expect(page.getByText("API_TOKEN")).toHaveCount(0);
    expect(await lastRevealFlag(page, "notes.txt")).toBe(false);

    await fileTabButton(page, ".env").click();
    await expect(page.getByText("API_TOKEN=abc")).toBeVisible();
    expect(await lastRevealFlag(page, ".env")).toBe(true);

    await page
      .getByRole("button", { name: "Close .env of Ada", exact: true })
      .click();
    await showWorkspaceTab(page);
    await openTreeItem(page, ".env");
    await expect(
      fileTab(page).getByText("This file may hold a secret"),
    ).toBeVisible();
    await expect(page.getByText("API_TOKEN")).toHaveCount(0);
    expect(await lastRevealFlag(page, ".env")).toBe(false);
  });

  test("treats a rename of a secret-looking file as secret until revealed", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    await openTab(page, "Changes");
    await page.getByRole("button", { name: /notes\.txt/ }).click();
    await expect(
      dialog.getByText("This change may hold a secret"),
    ).toBeVisible();
    await expect(page.getByText("API_TOKEN")).toHaveCount(0);
    const asked = await sentFields(page, "agent.files.diff");
    expect(asked.at(-1)).toMatchObject({
      path: "notes.txt",
      old_path: ".env",
      reveal: false,
    });

    await dialog.getByRole("button", { name: "Reveal" }).click();
    await expect(page.getByRole("region", { name: "Diff" })).toContainText(
      "API_TOKEN=abc",
    );
    expect((await sentFields(page, "agent.files.diff")).at(-1)).toMatchObject({
      reveal: true,
    });
  });

  test("moves focus to the diff when Enter on Reveal shows it", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    await openTab(page, "Changes");
    await page.getByRole("button", { name: /notes\.txt/ }).click();
    await dialog.getByRole("button", { name: "Reveal" }).focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("region", { name: "Diff" })).toBeFocused();
  });

  test("leaves focus alone when another file opens while a reveal loads", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    await openTab(page, "Changes");
    await page.getByRole("button", { name: /notes\.txt/ }).click();
    await page.evaluate(
      (ms) => window.__mockCore.delayFileView(ms),
      SLOW_OFFICE_MS,
    );
    await dialog.getByRole("button", { name: "Reveal" }).focus();
    await page.keyboard.press("Enter");
    await expect(dialog.getByText("Loading the diff.")).toBeVisible();

    const other = page.getByRole("button", { name: /new\.txt/ });
    await other.click();
    await expect(page.getByRole("region", { name: "Diff" })).toContainText(
      "brand new line",
    );
    await expect(page.getByRole("region", { name: "Diff" })).not.toBeFocused();
    await expect(other).toBeFocused();
  });
});

test.describe("hostile text", () => {
  test("shows a file as text, with control characters as symbols", async ({
    page,
  }) => {
    const requests: string[] = [];
    page.on("request", (request) => requests.push(request.url()));
    await openFileView(page);
    await openTreeItem(page, "hostile.txt");
    const content = page.getByRole("region", { name: "File content" });
    await expect(content).toContainText(`<script>window.${SCRIPT_FLAG} = true`);
    await expect(content).toContainText("<img src=");
    await expect(content).toContainText("␛");
    await expect(content).toContainText("\\u202E");
    await expect(fileTab(page).locator("img, script, a, iframe")).toHaveCount(
      0,
    );
    expect(await page.evaluate((flag) => flag in window, SCRIPT_FLAG)).toBe(
      false,
    );
    expect(requests.some((url) => url.includes(HOSTILE_FILE_IMAGE))).toBe(
      false,
    );
  });

  test("shows a commit message as text, with control characters as symbols", async ({
    page,
  }) => {
    const requests: string[] = [];
    page.on("request", (request) => requests.push(request.url()));
    const dialog = await openFileView(page);
    await openTab(page, "History");
    await dialog
      .getByRole("list", { name: "Commits" })
      .getByRole("button")
      .first()
      .click();
    const details = page.getByRole("region", { name: "Commit details" });
    await expect(details).toContainText(`<script>window.${SCRIPT_FLAG} = true`);
    await expect(details).toContainText("<img src=");
    await expect(details).toContainText("␛");
    await expect(details).toContainText("\\u202E");
    await expect(dialog.locator("img, script, a")).toHaveCount(0);
    expect(await page.evaluate((flag) => flag in window, SCRIPT_FLAG)).toBe(
      false,
    );
    expect(requests.some((url) => url.includes(HOSTILE_COMMIT_IMAGE))).toBe(
      false,
    );
  });
});

test.describe("changes and history", () => {
  test("marks added and removed lines with a sign, numbers, and hidden text", async ({
    page,
  }) => {
    await openFileView(page);
    await openTab(page, "Changes");
    await page.getByRole("button", { name: /src\/main\.txt/ }).click();
    const diff = page.getByRole("region", { name: "Diff" });
    const added = diff
      .getByRole("row")
      .filter({ hasText: "second line changed" });
    await expect(added.locator('td [aria-hidden="true"]')).toHaveText("+");
    await expect(added.locator(".sr-only")).toHaveText("added");
    const removed = diff
      .getByRole("row")
      .filter({ hasText: "second line" })
      .first();
    await expect(removed.locator(".sr-only")).toHaveText("removed");
    await expect(removed.getByRole("rowheader")).toHaveText("2");
    await expect(diff).toContainText("@@ -1,3 +1,4 @@");
    await expect(diff).toContainText("\\ No newline at end of file");
    await expect(
      page.getByRole("button", { name: /renamed notes\.txt/ }),
    ).toContainText("from .env");
    await expect(
      page.getByRole("button", { name: /deleted gone\.txt/ }),
    ).toBeVisible();
    await expect(
      page.getByRole("button", { name: /untracked new\.txt/ }),
    ).toBeVisible();
    await expectNoSeriousViolations(page);
  });

  test("lists 50 commits, then 100, then all 120, and opens a commit and its diff", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    await openTab(page, "History");
    const commits = dialog
      .getByRole("list", { name: "Commits" })
      .getByRole("listitem");
    await expect(commits).toHaveCount(FIRST_PAGE);
    await dialog.getByRole("button", { name: "Show more" }).click();
    await expect(commits).toHaveCount(2 * FIRST_PAGE);
    await dialog.getByRole("button", { name: "Show more" }).click();
    await expect(commits).toHaveCount(SEEDED_COMMIT_COUNT);
    await expect(dialog.getByRole("button", { name: "Show more" })).toHaveCount(
      0,
    );
    expect(
      (await sentFields(page, "agent.files.history")).map(
        (fields) => fields.skip,
      ),
    ).toEqual([0, 50, 100]);

    await commits.nth(1).getByRole("button").click();
    const details = page.getByRole("region", { name: "Commit details" });
    await expect(details).toContainText("Ada Lovelace");
    await expect(details).toContainText(/[0-9a-f]{40}/);
    await details.getByRole("button", { name: /src\/main\.txt/ }).click();
    await expect(page.getByRole("region", { name: "Diff" })).toContainText(
      "second line changed",
    );
    const asked = (await sentFields(page, "agent.files.diff")).at(-1);
    expect(asked?.commit).toMatch(/^[0-9a-f]{40}$/);
    await expectNoSeriousViolations(page);
  });
});

test.describe("reflow", () => {
  test("keeps every part inside the agent region at 200 percent zoom", async ({
    page,
  }) => {
    const dialog = await openFileView(page);
    await page.setViewportSize(ZOOMED_200_PERCENT);
    expect(await overflowsSideways(dialog)).toBe(false);
    await openTab(page, "Changes");
    await page.getByRole("button", { name: /src\/main\.txt/ }).click();
    await expect(page.getByRole("region", { name: "Diff" })).toBeVisible();
    expect(await overflowsSideways(dialog)).toBe(false);
    await openTab(page, "History");
    await expect(dialog.getByRole("list", { name: "Commits" })).toBeVisible();
    expect(await overflowsSideways(dialog)).toBe(false);

    // One region at a time: the file tab takes the window, and its heading
    // takes the focus (0039 A5).
    await partTab(page, "Files").click();
    await openTreeItem(page, "hostile.txt");
    await expect(
      fileTab(page).getByRole("heading", { name: "hostile.txt" }),
    ).toBeFocused();
    await expect(
      page.getByRole("region", { name: "File content" }),
    ).toBeVisible();
    expect(await overflowsSideways(fileTab(page))).toBe(false);
  });
});

const LIVE_LIMIT_MS = 4_000;
const QUIET_MS = 3_000;

async function readCount(page: Page, path: string): Promise<number> {
  const reads = await sentFields(page, "agent.files.read");
  return reads.filter((fields) => fields.path === path).length;
}

test.describe("file types and sizes (0039)", () => {
  test("shows an icon of its type and a readable size on each row", async ({
    page,
  }) => {
    await openFileView(page);
    const types: Record<string, string> = {
      src: "folder",
      "doc.md": "markdown",
      "hostile.html": "html",
      "notes.txt": "text",
      "image.bin": "unknown",
    };
    for (const [path, type] of Object.entries(types)) {
      await expect(
        treeItem(page, path).locator("svg[data-file-type]"),
      ).toHaveAttribute("data-file-type", type);
      await expect(treeItem(page, path).locator("svg")).toHaveAttribute(
        "aria-hidden",
        "true",
      );
    }
    await expect(treeItem(page, "notes.txt")).toContainText("12 B");
    await expect(treeItem(page, "big.log")).toContainText("1.0 MiB");
    await expect(treeItem(page, "notes.txt")).toContainText(", file");
    await expectNoSeriousViolations(page);
  });
});

test.describe("file tabs (0039)", () => {
  test("opens a file in one tab of the middle region and closes it", async ({
    page,
  }) => {
    await openFileView(page);
    await openTreeItem(page, "src");
    await openTreeItem(page, "src/main.txt");
    await expect(
      fileTab(page).getByRole("heading", { name: "main.txt" }),
    ).toBeFocused();
    await expect(fileTabButton(page, "src/main.txt")).toHaveAttribute(
      "aria-current",
      "page",
    );
    await expect(
      fileTab(page).getByRole("heading", { name: "main.txt" }),
    ).toBeVisible();
    await expect(fileTab(page).getByText("second line")).toBeVisible();
    await expect(fileTab(page).getByText(/^Loaded at /)).toBeVisible();

    await showWorkspaceTab(page);
    await treeItem(page, "src/main.txt").click();
    await page.keyboard.press(" ");
    await expect(fileTabButton(page, "src/main.txt")).toHaveCount(1);
    await expectNoSeriousViolations(page);

    await page
      .getByRole("button", { name: "Close src/main.txt of Ada", exact: true })
      .click();
    await expect(fileTabButton(page, "src/main.txt")).toHaveCount(0);
    await expect(fileTab(page).getByText("second line")).toHaveCount(0);
  });

  test("the focus mark of the file name stays off the line below it", async ({
    page,
  }) => {
    await openFileView(page);
    await openTreeItem(page, "notes.txt");
    const name = fileTab(page).getByRole("heading", { name: "notes.txt" });
    await expect(name).toBeFocused();

    const roomBelowMark = await name.evaluate((heading) => {
      const { outlineOffset, outlineWidth } = getComputedStyle(heading);
      const below = heading.nextElementSibling;
      if (below === null) throw new Error("No line stands below the name.");
      const markEnd =
        heading.getBoundingClientRect().bottom +
        parseFloat(outlineOffset) +
        parseFloat(outlineWidth);
      return below.getBoundingClientRect().top - markEnd;
    });

    expect(roomBelowMark).toBeGreaterThanOrEqual(0);
  });

  test("a middle click closes a file tab like its close control", async ({
    page,
  }) => {
    await openFileView(page);
    await openTreeItem(page, "notes.txt");
    await expect(fileTabButton(page, "notes.txt")).toHaveCount(1);

    await fileTabButton(page, "notes.txt").click({ button: "middle" });

    await expect(fileTabButton(page, "notes.txt")).toHaveCount(0);
  });

  test("shows a markdown file rendered", async ({ page }) => {
    await openFileView(page);
    await openTreeItem(page, "doc.md");
    const frame = page.frameLocator('iframe[title="Preview of doc.md"]');
    await expect(
      frame.getByRole("heading", { name: "First heading" }),
    ).toBeVisible();
    await expect(
      frame.getByRole("heading", { name: "Second heading" }),
    ).toBeVisible();
    await expect(frame.getByRole("cell", { name: "cell" })).toBeVisible();
    await expect(frame.locator("pre code")).toHaveText("code block");
    await expect(frame.locator("body")).not.toContainText("# First");
  });

  test("follows the file on disk while its tab shows, and only then", async ({
    page,
  }) => {
    await openFileView(page);
    await openTreeItem(page, "notes.txt");
    await expect(fileTab(page).getByText("plain notes")).toBeVisible();

    await page.evaluate(() =>
      window.__mockCore.writeFile("notes.txt", "changed on disk\n"),
    );
    await expect(fileTab(page).getByText("changed on disk")).toBeVisible({
      timeout: LIVE_LIMIT_MS,
    });

    await page.evaluate(() => window.__mockCore.writeFile("notes.txt", null));
    await expect(fileTab(page).getByRole("alert")).toContainText(
      "no such file",
      { timeout: LIVE_LIMIT_MS },
    );
    await page.evaluate(() =>
      window.__mockCore.writeFile("notes.txt", "back again\n"),
    );
    await expect(fileTab(page).getByText("back again")).toBeVisible({
      timeout: LIVE_LIMIT_MS,
    });

    await openView(page, "Office");
    const before = await readCount(page, "notes.txt");
    await page.waitForTimeout(QUIET_MS);
    expect(await readCount(page, "notes.txt")).toBe(before);
  });

  test("keeps one frame for an html file that refreshes itself", async ({
    page,
  }) => {
    await openFileView(page);
    await page.evaluate(() =>
      window.__mockCore.writeFile(
        "hostile.html",
        '<meta http-equiv="refresh" content="0"><p>Refreshes itself</p>',
      ),
    );
    await openTreeItem(page, "hostile.html");
    const frameElement = fileTab(page).locator(
      'iframe[title="Preview of hostile.html"]',
    );
    const frame = page.frameLocator('iframe[title="Preview of hostile.html"]');
    await expect(frame.getByText("Refreshes itself")).toBeVisible();
    await page.waitForTimeout(QUIET_MS);
    const drawn = await frameElement.elementHandle();

    await page.waitForTimeout(QUIET_MS);

    expect(await drawn?.evaluate((element) => element.isConnected)).toBe(true);
    await expect(frame.getByText("Refreshes itself")).toBeVisible();
  });

  test("keeps the shape of an html file that has links in its head", async ({
    page,
  }) => {
    await openFileView(page);
    await page.evaluate(() =>
      window.__mockCore.writeFile(
        "hostile.html",
        '<!doctype html><html><head><link rel="icon" href="a.png">' +
          "<style>body > main { font-style: italic }</style></head>" +
          '<body><iframe srcdoc="&lt;p&gt;Inner&lt;/p&gt;"></iframe>' +
          "<main>The page</main></body></html>",
      ),
    );
    await openTreeItem(page, "hostile.html");
    const frame = page.frameLocator('iframe[title="Preview of hostile.html"]');

    await expect(frame.getByText("The page")).toHaveCSS("font-style", "italic");
    await expect(frame.locator("link, iframe")).toHaveCount(0);
  });

  test("gives no link of an html file its address back by an animation or a formula (0039/FR-006)", async ({
    page,
  }) => {
    await openFileView(page);
    await page.evaluate(() =>
      window.__mockCore.writeFile(
        "hostile.html",
        '<svg><a id="set"><set attributeName="href" to="https://a.test/"/><text y="20">Set</text></a>' +
          '<a id="animate"><animate attributeName="href" values="https://a.test/;https://b.test/" dur="1s" repeatCount="indefinite"/><text y="40">Animate</text></a></svg>' +
          '<math href="https://a.test/"><mi href="https://a.test/">x</mi></math>',
      ),
    );
    await openTreeItem(page, "hostile.html");
    const frame = page.frameLocator('iframe[title="Preview of hostile.html"]');
    await expect(frame.getByText("Set")).toBeVisible();

    for (const id of ["set", "animate"]) {
      const addressInUse = await frame
        .locator(`#${id}`)
        .evaluate((link) => (link as unknown as SVGAElement).href.animVal);
      expect(addressInUse).toBe("about:blank");
    }
    await expect(frame.locator("math[href], math [href]")).toHaveCount(0);
  });

  test("draws no graphic filter of an html file and keeps its other styles", async ({
    page,
  }) => {
    await openFileView(page);
    await page.evaluate(() =>
      window.__mockCore.writeFile(
        "hostile.html",
        "<style>@layer own{p{filter:blur(1px)!important}}" +
          "p{filter:blur(1px)!important;backdrop-filter:blur(1px);box-shadow:0 0 4px red}" +
          "p::before{content:'+';filter:blur(1px)!important}</style>" +
          '<p>By a sheet</p><div style="filter:blur(1px)">By an attribute</div>' +
          '<svg><filter id="f"></filter><g filter="url(#f)"><text y="20">In a drawing</text></g></svg>' +
          '<section><template shadowrootmode="open"><p>In a shadow root</p></template></section>',
      ),
    );
    await openTreeItem(page, "hostile.html");
    const frame = page.frameLocator('iframe[title="Preview of hostile.html"]');

    const paragraph = frame.getByText("By a sheet");
    await expect(paragraph).toHaveCSS("filter", "none");
    await expect(paragraph).toHaveCSS("backdrop-filter", "none");
    await expect(paragraph).not.toHaveCSS("box-shadow", "none");
    expect(
      await paragraph.evaluate(
        (element) => getComputedStyle(element, "::before").filter,
      ),
    ).toBe("none");
    // Playwright looks into a shadow root, so its text would be found.
    await expect(frame.getByText("In a shadow root")).toHaveCount(0);
    for (const element of [
      frame.getByText("By an attribute"),
      frame.locator("svg g"),
    ]) {
      await expect(element).toHaveCSS("filter", "none");
    }
  });

  for (const [box, element] of [
    ["::details-content", "<details open><summary>s</summary>text</details>"],
    ["::file-selector-button", '<input type="file">'],
  ]) {
    test(`draws no graphic filter in ${box} of an html file`, async ({
      page,
    }) => {
      await openFileView(page);
      await page.evaluate(
        ([box, element]) =>
          window.__mockCore.writeFile(
            "hostile.html",
            `<style>${box}{filter:opacity(0)!important;background:red!important}</style>${element}`,
          ),
        [box, element],
      );
      await openTreeItem(page, "hostile.html");

      const frame = page.frameLocator(
        'iframe[title="Preview of hostile.html"]',
      );
      const filterOfBox = await frame
        .locator("details,input")
        .evaluate((element, box) => getComputedStyle(element, box).filter, box);
      expect(filterOfBox).toBe("none");
    });
  }

  for (const name of ["hostile.html", "doc.md"]) {
    test(`renders ${name} in a frame that runs, loads, submits, and navigates nothing`, async ({
      page,
    }) => {
      // A request that the content policy blocks still raises the request
      // event in some Chromium builds, so only a request that reaches the
      // network, completes, or opens a window counts as a leak.
      const remote: string[] = [];
      await page.route(`${REMOTE_SITE}/**`, (route) => {
        remote.push(route.request().url());
        return route.abort();
      });
      page.on("requestfinished", (request) => {
        if (request.url().startsWith(REMOTE_SITE)) remote.push(request.url());
      });
      page.on("popup", (popup) => remote.push(popup.url()));
      await applyAppPolicy(page);
      await openFileView(page);
      const appUrl = page.url();
      await openTreeItem(page, name);
      const frameElement = fileTab(page).locator(
        `iframe[title="Preview of ${name}"]`,
      );
      await expect(frameElement).toHaveAttribute("sandbox", "");
      const frame = page.frameLocator(`iframe[title="Preview of ${name}"]`);
      await expect(frame.getByText("Styled inline")).toHaveCSS(
        "font-style",
        "italic",
      );
      await expect
        .poll(() =>
          frame
            .getByRole("img", { name: "Embedded" })
            .evaluate((image: HTMLImageElement) => image.naturalWidth),
        )
        .toBe(1);

      await frame.getByRole("button", { name: "Send the form" }).click();
      for (const link of [
        "Leave by link",
        "Leave in the frame",
        "Leave the window",
      ]) {
        await frame.getByRole("link", { name: link }).click();
      }
      await page.waitForTimeout(QUIET_MS);

      expect(remote).toEqual([]);
      expect(page.url()).toBe(appUrl);
      expect(await page.evaluate((flag) => flag in window, SCRIPT_FLAG)).toBe(
        false,
      );
      await expect(frame.getByText("Styled inline")).toBeVisible();
    });
  }
});
