// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import {
  AGENT_BASE_HOSTILE,
  AGENT_BASE_MISSING,
  AGENT_COMPARE,
  AGENT_COMPARE_EMPTY,
  AGENT_COMPARE_ERROR,
  AGENT_COMPARE_MANY,
  AGENT_COMPARE_MORE,
  AGENT_COMPARE_NET_ZERO,
  AGENT_COMPARE_OTHER_TIP,
  AGENT_NO_COMMIT,
  AGENT_NO_SHARED_HISTORY,
  COMPARE_ERROR_TEXT,
  HOSTILE_BASE_IMAGE,
  SCRIPT_FLAG,
} from "./support/file-fixture";
import { installMockCore } from "./support/mock-core";
import { openFilesAction, openView } from "./support/navigation";
import { agentTreeRow } from "./support/window-fixtures";

const SERIOUS_IMPACTS = ["serious", "critical"];
const DESKTOP = { width: 1280, height: 720 };
const ZOOMED_200_PERCENT = { width: 640, height: 720 };
/** The size that the app opens with; the agent region stands beside the parts. */
const FIRST_SIZE = { width: 1100, height: 720 };
const WIDE = { width: 1600, height: 900 };
const FILE_VIEW_PARTS = "File view parts";
const SINCE_LAST_COMMIT = "Since last commit";
const AGAINST_BASE = "Against base";
/** Long enough for a loading text to show. */
const SLOW_OFFICE_MS = 800;

interface ViewOptions {
  hasWorktree?: boolean;
  fileViewDelayMs?: number;
}

function agent(id: string, hasWorktree = true): Agent {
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
    worktree: hasWorktree
      ? {
          repository: "/work/repository",
          base: "main",
          branch: "agent/ada",
          folder: "/work/ada",
        }
      : null,
  };
}

/** Opens the Files tab of the selected agent, by keyboard. */
async function openFileView(
  page: Page,
  agentId: string,
  { hasWorktree = true, fileViewDelayMs = 0 }: ViewOptions = {},
): Promise<Locator> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [agent(agentId, hasWorktree)], fileViewDelayMs },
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

function partTab(page: Page, name: string): Locator {
  return page
    .getByRole("tablist", { name: FILE_VIEW_PARTS })
    .getByRole("tab", { name, exact: true });
}

/** The status text of a state; the announcer's empty status is left out. */
function stateText(fileView: Locator): Locator {
  return fileView.getByRole("status").filter({ hasText: /\S/ });
}

function choice(page: Page, name: string): Locator {
  return page.getByRole("radio", { name, exact: true });
}

/** Opens the Changes part and picks Against base with the keyboard. */
async function openAgainstBase(
  page: Page,
  agentId: string,
  options: ViewOptions = {},
): Promise<Locator> {
  const fileView = await openFileView(page, agentId, options);
  await partTab(page, "Changes").click();
  await choice(page, SINCE_LAST_COMMIT).focus();
  await page.keyboard.press("ArrowRight");
  await expect(choice(page, AGAINST_BASE)).toBeChecked();
  return fileView;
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

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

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

test.describe("the choice", () => {
  test("is offered for an agent with a worktree and opens on Since last commit", async ({
    page,
  }) => {
    const fileView = await openFileView(page, AGENT_COMPARE);
    await partTab(page, "Changes").click();
    const group = fileView.getByRole("radiogroup");
    await expect(group).toHaveAccessibleName(
      `Changes shown: ${SINCE_LAST_COMMIT}`,
    );
    await expect(choice(page, SINCE_LAST_COMMIT)).toBeChecked();
    expect(await sentFields(page, "agent.files.compare")).toEqual([]);
    await expectNoSeriousViolations(page);
  });

  test("is not offered for an agent without a worktree", async ({ page }) => {
    const fileView = await openFileView(page, AGENT_COMPARE, {
      hasWorktree: false,
    });
    await partTab(page, "Changes").click();
    await expect(
      fileView.getByRole("list", { name: "Changed files" }),
    ).toBeVisible();
    await expect(fileView.getByRole("radiogroup")).toHaveCount(0);
  });

  test("moves and selects with Left and Right, and Tab leaves the group", async ({
    page,
  }) => {
    const fileView = await openFileView(page, AGENT_COMPARE);
    await partTab(page, "Changes").click();
    await choice(page, SINCE_LAST_COMMIT).focus();
    await page.keyboard.press("ArrowRight");
    await expect(choice(page, AGAINST_BASE)).toBeFocused();
    await expect(fileView.getByRole("radiogroup")).toHaveAccessibleName(
      `Changes shown: ${AGAINST_BASE}`,
    );
    await page.keyboard.press("ArrowLeft");
    await expect(choice(page, SINCE_LAST_COMMIT)).toBeChecked();
    await page.keyboard.press("Tab");
    await expect(choice(page, SINCE_LAST_COMMIT)).not.toBeFocused();
    await expect(choice(page, AGAINST_BASE)).not.toBeFocused();
  });

  test("opens on Since last commit again after another part", async ({
    page,
  }) => {
    await openAgainstBase(page, AGENT_COMPARE);
    await partTab(page, "History").click();
    await partTab(page, "Changes").click();
    await expect(choice(page, SINCE_LAST_COMMIT)).toBeChecked();
    await expect(
      page.getByRole("list", { name: "Changed files" }),
    ).toBeVisible();
  });

  test("keeps Against base when the open Changes tab is chosen again", async ({
    page,
  }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE);
    await partTab(page, "Changes").focus();
    await page.keyboard.press("Enter");
    await expect(choice(page, AGAINST_BASE)).toBeChecked();
    await expect(
      fileView.getByRole("list", { name: "Files changed against the base" }),
    ).toBeVisible();
  });
});

test.describe("the comparison", () => {
  test("shows the header and the files, and opens a diff", async ({ page }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE);
    const header = fileView.getByRole("list", {
      name: "Comparison with the base",
    });
    await expect(header).toContainText("Base: main");
    await expect(header).toContainText("Tip: agent/ada");
    await expect(header).toContainText("Merge base: aaaaaaa");
    await expect(header).toContainText("Ahead: 3 commits");
    await expect(header).toContainText("Behind: 2 commits");
    const files = fileView.getByRole("list", {
      name: "Files changed against the base",
    });
    await expect(files.getByRole("button")).toHaveCount(7);
    await files.getByRole("button", { name: /src\/main\.txt/ }).click();
    await expect(page.getByRole("region", { name: "Diff" })).toContainText(
      "second line changed",
    );
    expect(await sentFields(page, "agent.files.compare_diff")).toEqual([
      { agent_id: AGENT_COMPARE, path: "src/main.txt", reveal: false },
    ]);
    await expectNoSeriousViolations(page);
  });

  test("shows a count above 10,000 and a merge base that is not unique", async ({
    page,
  }) => {
    const many = await openAgainstBase(page, AGENT_COMPARE_MANY);
    await expect(
      many.getByText("Ahead: more than 10,000 commits"),
    ).toBeVisible();
    await expect(
      many.getByText("Behind: more than 10,000 commits"),
    ).toBeVisible();
  });

  test("names the agent's branch when the tip is another one", async ({
    page,
  }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE_OTHER_TIP);
    await expect(fileView).toContainText("Tip: detached at bbbbbbb");
    await expect(fileView).toContainText("not on the agent's branch agent/ada");
    await expect(fileView).toContainText("more than one merge base exists");
  });

  test("shows the empty state with the base and the tip", async ({ page }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE_EMPTY);
    await expect(stateText(fileView)).toContainText(
      "No change against base: main and agent/ada.",
    );
    await expect(stateText(fileView)).not.toContainText("ahead");
  });

  test("names the commits ahead when no file changed", async ({ page }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE_NET_ZERO);
    await expect(stateText(fileView)).toContainText(
      "2 commits ahead with no net change inside the root",
    );
  });

  test("shows each stopped state with its text and no list", async ({
    page,
  }) => {
    const missing = await openAgainstBase(page, AGENT_BASE_MISSING);
    await expect(stateText(missing)).toHaveText(
      "The base gone-branch cannot be found.",
    );
    await expect(missing.getByRole("list", { name: /Files/ })).toHaveCount(0);
    await expectNoSeriousViolations(page);

    const history = await openAgainstBase(page, AGENT_NO_SHARED_HISTORY);
    await expect(stateText(history)).toContainText(
      "holds no commit that the base and the checkout share",
    );

    const none = await openAgainstBase(page, AGENT_NO_COMMIT);
    await expect(stateText(none)).toHaveText("The checkout has no commit.");
  });

  test("shows the error with its reason and a Refresh that reads again", async ({
    page,
  }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE_ERROR);
    await expect(fileView.getByText(COMPARE_ERROR_TEXT)).toBeVisible();
    const before = (await sentFields(page, "agent.files.compare")).length;
    await fileView.getByRole("button", { name: "Refresh" }).first().click();
    await expect
      .poll(async () => (await sentFields(page, "agent.files.compare")).length)
      .toBeGreaterThan(before);
  });

  test("shows a loading text while the comparison and a diff load", async ({
    page,
  }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE, {
      fileViewDelayMs: SLOW_OFFICE_MS,
    });
    await expect(
      stateText(fileView).filter({
        hasText: "Loading the comparison with the base.",
      }),
    ).toBeVisible();
    await fileView.getByRole("button", { name: /src\/main\.txt/ }).click();
    await expect(
      stateText(fileView).filter({ hasText: "Loading the diff." }),
    ).toBeVisible();
    await expect(page.getByRole("region", { name: "Diff" })).toContainText(
      "second line changed",
    );
  });

  test("names a diff that is too large or binary", async ({ page }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE);
    await fileView.getByRole("button", { name: /huge\.txt/ }).click();
    await expect(stateText(fileView)).toContainText(
      "This change is 2,500,000 bytes. Content over",
    );
    await fileView.getByRole("button", { name: /image\.bin/ }).click();
    await expect(stateText(fileView)).toContainText("Binary file, not shown");
    expect(
      (await sentFields(page, "agent.files.compare_diff")).map(
        (fields) => fields.path,
      ),
    ).toEqual(["huge.txt", "image.bin"]);
  });

  test("tells how many more files are not listed", async ({ page }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE_MORE);
    await expect(fileView.getByText("1 more not shown")).toBeVisible();
  });

  test("says that a file whose content did not change has no change in content", async ({
    page,
  }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE);
    await fileView.getByRole("button", { name: /quiet\.txt/ }).click();
    await expect(fileView.getByText("No change in content.")).toBeVisible();
  });
});

test.describe("secret-looking files", () => {
  const SECRET_NOTICE = "This change may hold a secret.";
  const SECRET_PATH = "notes.txt";
  const SECRET_TEXT = "API_TOKEN";
  const REVEALED_TEXT = "API_TOKEN=abc";

  async function lastDiffFields(
    page: Page,
  ): Promise<Record<string, unknown> | undefined> {
    return (await sentFields(page, "agent.files.compare_diff")).at(-1);
  }

  /** Waits for the secret notice, then checks that no content came and no reveal was asked. */
  async function expectSecretHidden(
    page: Page,
    fileView: Locator,
  ): Promise<void> {
    await expect(
      fileView.getByRole("status").filter({ hasText: SECRET_NOTICE }),
    ).toBeVisible();
    await expect(page.getByText(SECRET_TEXT)).toHaveCount(0);
    expect(await lastDiffFields(page)).toEqual({
      agent_id: AGENT_COMPARE,
      path: SECRET_PATH,
      reveal: false,
    });
  }

  async function reveal(page: Page, fileView: Locator): Promise<void> {
    await fileView.getByRole("button", { name: "Reveal" }).click();
    await expect(page.getByRole("region", { name: "Diff" })).toContainText(
      REVEALED_TEXT,
    );
    expect(await lastDiffFields(page)).toEqual({
      agent_id: AGENT_COMPARE,
      path: SECRET_PATH,
      reveal: true,
    });
  }

  test("send nothing until revealed, and hide again after every change of view", async ({
    page,
  }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE);
    const secret = fileView.getByRole("button", { name: /notes\.txt/ });
    await secret.click();
    await expectSecretHidden(page, fileView);
    await reveal(page, fileView);

    // Another file hides it.
    await fileView.getByRole("button", { name: /quiet\.txt/ }).click();
    await secret.click();
    await expectSecretHidden(page, fileView);

    // Another part hides it.
    await reveal(page, fileView);
    await partTab(page, "History").click();
    await partTab(page, "Changes").click();
    await choice(page, SINCE_LAST_COMMIT).focus();
    await page.keyboard.press("ArrowRight");
    await secret.click();
    await expectSecretHidden(page, fileView);

    // Another choice hides it.
    await reveal(page, fileView);
    await choice(page, AGAINST_BASE).focus();
    await page.keyboard.press("ArrowLeft");
    await page.keyboard.press("ArrowRight");
    await expect(page.getByText(SECRET_TEXT)).toHaveCount(0);
    await secret.click();
    await expectSecretHidden(page, fileView);

    // Refresh hides it and keeps the choice.
    await reveal(page, fileView);
    await fileView.getByRole("button", { name: "Refresh" }).first().click();
    await expect(page.getByText(SECRET_TEXT)).toHaveCount(0);
    await expect(choice(page, AGAINST_BASE)).toBeChecked();
    await secret.click();
    await expectSecretHidden(page, fileView);
  });
});

test.describe("the keyboard", () => {
  test("reaches the choice, the list, a diff, the reveal, and Refresh", async ({
    page,
  }) => {
    const fileView = await openFileView(page, AGENT_COMPARE);
    await partTab(page, "Changes").focus();
    await page.keyboard.press("Enter");
    await choice(page, SINCE_LAST_COMMIT).focus();
    await page.keyboard.press("ArrowRight");
    const row = fileView.getByRole("button", { name: /notes\.txt/ });
    await row.focus();
    await page.keyboard.press("Enter");
    const reveal = fileView.getByRole("button", { name: "Reveal" });
    await reveal.focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("region", { name: "Diff" })).toContainText(
      "API_TOKEN=abc",
    );
    const refresh = fileView.getByRole("button", { name: "Refresh" }).first();
    await refresh.focus();
    await page.keyboard.press("Enter");
    await expect(
      fileView.getByRole("list", { name: "Comparison with the base" }),
    ).toBeVisible();
  });
});

test.describe("hostile text", () => {
  test("shows a hostile base as text with visible symbols and runs nothing", async ({
    page,
  }) => {
    const requests: string[] = [];
    page.on("request", (request) => requests.push(request.url()));
    const fileView = await openAgainstBase(page, AGENT_BASE_HOSTILE);
    const status = stateText(fileView);
    await expect(status).toContainText("<img src=");
    await expect(status).toContainText("␛");
    await expect(status).toContainText("\\u202E");
    expect(await page.evaluate((flag) => flag in window, SCRIPT_FLAG)).toBe(
      false,
    );
    expect(requests.some((url) => url.includes(HOSTILE_BASE_IMAGE))).toBe(
      false,
    );
  });

  test("shows a hostile file name and diff as text", async ({ page }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE);
    await fileView.getByRole("button", { name: /hostile\.txt/ }).click();
    const diff = page.getByRole("region", { name: "Diff" });
    await expect(diff).toContainText("<script>");
    await expect(diff).toContainText("␛");
    await expect(diff).toContainText("\\u202E");
    expect(await page.evaluate((flag) => flag in window, SCRIPT_FLAG)).toBe(
      false,
    );
  });
});

test.describe("reflow", () => {
  const diff = (page: Page) => page.getByRole("region", { name: "Diff" });

  /** The line may need a scroll up or down, and it fits between the sides of the diff. */
  async function expectReadableDiff(page: Page): Promise<void> {
    const text = diff(page).getByText("second line changed");
    await text.scrollIntoViewIfNeeded();
    await expect(text).toBeInViewport();
    const [textBox, diffBox] = await Promise.all([
      text.boundingBox(),
      diff(page).boundingBox(),
    ]);
    expect(textBox!.x).toBeGreaterThanOrEqual(diffBox!.x);
    expect(textBox!.x + textBox!.width).toBeLessThanOrEqual(
      diffBox!.x + diffBox!.width,
    );
  }

  for (const { name, list } of [
    { name: SINCE_LAST_COMMIT, list: "Changed files" },
    { name: AGAINST_BASE, list: "Files changed against the base" },
  ]) {
    test(`shows the text of a change beside an agent at the first size of the window: ${name}`, async ({
      page,
    }) => {
      await openFileView(page, AGENT_COMPARE);
      await page.setViewportSize(FIRST_SIZE);
      await partTab(page, "Changes").click();
      await choice(page, name).click();

      await page
        .getByRole("list", { name: list })
        .getByRole("button", { name: /src\/main\.txt/ })
        .click();

      await expectReadableDiff(page);
    });
  }

  for (const { name, list } of [
    { name: SINCE_LAST_COMMIT, list: "Changed files" },
    { name: AGAINST_BASE, list: "Files changed against the base" },
  ]) {
    test(`keeps the lines of the diff in place when the agent changes more files: ${name}`, async ({
      page,
    }) => {
      const changeFiles = (paths: string[]) =>
        page.evaluate(
          ([agentId, names]) => {
            const files = names.map((path) => ({
              path,
              kind: "modified" as const,
              old_path: null,
              secret: false,
            }));
            window.__mockCore.setChanges(files);
            window.__mockCore.setComparedFiles(agentId, files);
          },
          [AGENT_COMPARE, paths] as const,
        );
      const openPath = "src/main.txt";
      await openFileView(page, AGENT_COMPARE);
      await page.setViewportSize(FIRST_SIZE);
      await changeFiles([openPath]);
      await partTab(page, "Changes").click();
      await choice(page, name).click();
      const rows = page.getByRole("list", { name: list }).getByRole("button");
      await rows.click();
      const line = diff(page).getByText("first line");
      await expect(line).toBeVisible();
      const place = await line.boundingBox();

      await changeFiles(["src/first.txt", openPath, "src/second.txt"]);

      await expect(rows).toHaveCount(3);
      expect(await line.boundingBox()).toEqual(place);
    });
  }

  test("shows the text of a commit beside an agent at the first size of the window", async ({
    page,
  }) => {
    await openFileView(page, AGENT_COMPARE);
    await page.setViewportSize(FIRST_SIZE);
    await partTab(page, "History").click();
    await page
      .getByRole("list", { name: "Commits" })
      .getByRole("button")
      .nth(1)
      .click();
    await page
      .getByRole("region", { name: "Commit details" })
      .getByRole("button", { name: /src\/main\.txt/ })
      .click();

    await expectReadableDiff(page);
  });

  test("keeps the list beside the diff where the part is wide", async ({
    page,
  }) => {
    await openFileView(page, AGENT_COMPARE);
    await page.setViewportSize(WIDE);
    await partTab(page, "Changes").click();
    const list = page.getByRole("list", { name: "Changed files" });
    await list.getByRole("button", { name: /src\/main\.txt/ }).click();
    await expect(diff(page)).toBeVisible();

    const [listBox, diffBox] = await Promise.all([
      list.boundingBox(),
      diff(page).boundingBox(),
    ]);
    expect(diffBox!.x).toBeGreaterThan(listBox!.x + listBox!.width);
    expect(diffBox!.width).toBeGreaterThan(listBox!.width);
  });

  test("hides no text of the header or the list at 200 percent zoom", async ({
    page,
  }) => {
    const fileView = await openAgainstBase(page, AGENT_COMPARE);
    await page.setViewportSize(ZOOMED_200_PERCENT);
    expect(await overflowsSideways(fileView)).toBe(false);
    await expect(fileView.getByText("Ahead: 3 commits")).toBeVisible();
    await expect(
      fileView.getByRole("button", { name: /src\/main\.txt/ }),
    ).toBeVisible();
    await fileView.getByRole("button", { name: /src\/main\.txt/ }).click();
    await expect(page.getByRole("region", { name: "Diff" })).toBeVisible();
    expect(await overflowsSideways(fileView)).toBe(false);
  });
});
