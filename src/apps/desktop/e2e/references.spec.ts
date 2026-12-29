// SPDX-License-Identifier: AGPL-3.0-or-later

// The references of 0091 (phase 2): line selection by pointer and by keyboard,
// the tray of an agent, Send through the queue and how it ends, the stale mark
// and the question at Send, and the refusals that the tray shows.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { ChangedFile } from "../src/modules/files/models/file-view";
import { countRequests, sentTerminalInputs } from "./support/mock-core";
import { openAgentTab, openFilesAction, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  openWindow,
} from "./support/window-fixtures";

const DESKTOP = { width: 1440, height: 900 };
/** A small desktop window: a long file that is still at its top fills only a part of it. */
const SMALL_DESKTOP = { width: 1100, height: 720 };
const PHONE = { width: 360, height: 800 };
const ADA = "11111111-2222-4333-8444-555555555555";
const TAB_NAME = "Ada files, no project";
const SEND_REQUEST = "agent.references.send";
const CHANGES_REQUEST = "agent.files.changes";
const SCREEN_TEXT = "build finished, waiting for the next task";

const LINE_COUNT = 12;
const LONG_FILE_LINES = 200;
/** More lines than the window shows at once. */
const SCREEN_OF_LINES = 60;
const TRAY_LIMIT = 50;
const NOTE_LIMIT = 300;
const MESSAGE_LIMIT = 8_192;
const QUEUE_LIMIT = 20;
/** The tray checks every 5 seconds after the last pass ended; a pass takes a moment more. */
const STALE_BUDGET_MS = 7_000;
/** A write of the agent shows in a live load within this time (0091/SC-002). */
const LIVE_BUDGET_MS = 4_000;
/** More than the 2 second interval of a live load. */
const QUIET_MS = 4_500;
const FULL_COMMIT_ID = /^[0-9a-f]{40}$/;
const OTHER_COMMIT_ID = "f".repeat(40);
const LONG_TEST_TIMEOUT_MS = 60_000;

const STALE_MARK = "changed since taken";
const PAUSE_TEXT = "Updates pause while lines are selected";
const NOT_SUBMITTED_TEXT =
  "The text is in the terminal input line and was not sent.";
const WITHDRAWN_REASON = "withdrawn by the person";
const NOT_RUNNING_TEXT = "The agent does not run";

function numberedLines(prefix: string, count = LINE_COUNT): string {
  return `${Array.from({ length: count }, (_, index) => `${prefix} ${index + 1}`).join("\n")}\n`;
}

interface OpenOptions {
  status?: string;
}

async function openWorkspace(
  page: Page,
  { status = "working" }: OpenOptions = {},
): Promise<void> {
  await page.setViewportSize(DESKTOP);
  await openWindow(page, {
    agents: [agent(ADA, "Ada", status)],
    snapshots: { [ADA]: SCREEN_TEXT },
  });
  await page.evaluate(
    ([notes, hostile, main]) => {
      window.__mockCore.writeFile("notes.txt", notes);
      window.__mockCore.writeFile("hostile.txt", hostile);
      window.__mockCore.writeFile("src/main.txt", main);
    },
    [
      numberedLines("note"),
      numberedLines("hostile"),
      numberedLines("main"),
    ] as const,
  );
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openFilesAction(page);
}

/** Records each text that a polite live region gets. */
async function recordSpoken(page: Page): Promise<void> {
  await page.evaluate(() => {
    const spoken: string[] = [];
    (window as unknown as { referencesSpoken: string[] }).referencesSpoken =
      spoken;
    new MutationObserver((records) => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          const text = node.textContent ?? "";
          const region = (node as Element).parentElement;
          if (region?.getAttribute("aria-live") === "polite" && text !== "") {
            spoken.push(text);
          }
        }
      }
    }).observe(document.body, { childList: true, subtree: true });
  });
}

const spokenTexts = (page: Page): Promise<string[]> =>
  page.evaluate(
    () =>
      (window as unknown as { referencesSpoken: string[] }).referencesSpoken,
  );

const workspaceTab = (page: Page): Locator =>
  page
    .getByRole("list", { name: "Open views" })
    .getByRole("button", { name: TAB_NAME, exact: true });
const fileView = (page: Page): Locator =>
  page.getByRole("main", { name: TAB_NAME }).getByRole("region", {
    name: "Files",
  });
const treeItem = (page: Page, path: string): Locator =>
  fileView(page).locator(`[role="treeitem"][data-path="${path}"]`);
const fileContent = (page: Page): Locator =>
  page.getByRole("region", { name: "File content" });
const diffRegion = (page: Page): Locator =>
  page.getByRole("region", { name: "Diff" });
const changedFiles = (page: Page): Locator =>
  page.getByRole("list", { name: "Changed files" });
const trayList = (page: Page): Locator =>
  page.getByRole("list", { name: "References of Ada" });
const trayItems = (page: Page): Locator =>
  trayList(page).locator("[data-reference-id]");
const sendButton = (page: Page): Locator =>
  agentRegion(page).getByRole("button", { name: "Send", exact: true });
const messageField = (page: Page): Locator =>
  agentRegion(page).getByLabel("Message to the agent");
const numberCell = (region: Locator, row: number): Locator =>
  region.locator(`tr[data-row-index="${row}"] [data-number]`).first();
const addReferenceButton = (page: Page): Locator =>
  page.getByRole("button", { name: "Add reference" });
const cursorRow = (region: Locator): Locator =>
  region.locator('tr[data-cursor="true"]');

async function expectCursorAboveBar(
  page: Page,
  region: Locator,
): Promise<void> {
  const barTop = (await addReferenceButton(page).boundingBox())?.y ?? 0;
  await expect
    .poll(async () => {
      const box = await cursorRow(region).boundingBox();
      return (box?.y ?? Infinity) + (box?.height ?? 0);
    })
    .toBeLessThanOrEqual(barTop);
}

/** The last whole row whose number the mouse reaches: neither cut nor under the bar. */
const lastRowUnderPointer = (region: Locator): Promise<number> =>
  region.evaluate((element) => {
    const edge = element.getBoundingClientRect().top + element.clientHeight;
    const reached = [...element.querySelectorAll("tr")].filter((row) => {
      const { bottom } = row.getBoundingClientRect();
      const number = row.querySelector("[data-number]");
      if (number === null || bottom > edge) return false;
      const { x, y, width, height } = number.getBoundingClientRect();
      const hit = document.elementFromPoint(x + width / 2, y + height / 2);
      return hit?.closest("tr") === row;
    });
    return Number(reached.at(-1)?.dataset.rowIndex);
  });

async function middleOf(locator: Locator): Promise<{ x: number; y: number }> {
  const box = await locator.boundingBox();
  if (box === null) throw new Error("the element is not drawn");
  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
}

async function openFileTab(page: Page, path: string): Promise<void> {
  await workspaceTab(page).click();
  if (path.includes("/")) {
    await treeItem(page, path.split("/")[0]).focus();
    await page.keyboard.press("ArrowRight");
  }
  await treeItem(page, path).focus();
  await page.keyboard.press("Enter");
  await expect(
    page
      .getByRole("list", { name: "Open views" })
      .getByRole("button", { name: `${path} of Ada`, exact: true }),
  ).toBeVisible();
}

async function openDiff(
  page: Page,
  path = "src/main.txt",
  changes?: { files: ChangedFile[]; diffs: Record<string, string> },
): Promise<void> {
  await workspaceTab(page).click();
  if (changes !== undefined) {
    await page.evaluate(
      ([files, diffs]) =>
        window.__mockCore.setChanges(
          files as ChangedFile[],
          diffs as Record<string, string>,
        ),
      [changes.files, changes.diffs] as const,
    );
  }
  await page
    .getByRole("tablist", { name: "File view parts" })
    .getByRole("tab", { name: "Changes", exact: true })
    .click();
  await changedFiles(page)
    .getByRole("button", { name: new RegExp(path.replace(".", "\\.")) })
    .click();
  await expect(diffRegion(page)).toBeVisible();
}

/** Opens a diff with more lines than its region shows. */
async function openLongDiff(page: Page): Promise<void> {
  const path = "src/main.txt";
  await openWorkspace(page);
  await openDiff(page, path, {
    files: [{ path, kind: "modified", old_path: null, secret: false }],
    diffs: {
      [path]: [
        `@@ -1,${LONG_FILE_LINES} +1,${LONG_FILE_LINES} @@`,
        ...Array.from(
          { length: LONG_FILE_LINES },
          (_, index) => ` line ${index + 1}`,
        ),
        "",
      ].join("\n"),
    },
  });
}

/** Shows another diff and this one again, which ends the line cursor of the table. */
async function reopenDiff(page: Page, path = "src/main.txt"): Promise<void> {
  const open = (name: string) =>
    changedFiles(page)
      .getByRole("button", { name: new RegExp(name.replace(".", "\\.")) })
      .click();
  await open("new.txt");
  await expect(diffRegion(page)).toContainText("brand new line");
  await open(path);
  await expect(diffRegion(page)).toContainText("second line changed");
}

async function showTray(page: Page): Promise<void> {
  const toggle = agentRegion(page).getByRole("button", {
    name: "Show",
    exact: true,
  });
  await toggle.click();
  await expect(trayList(page)).toBeVisible();
}

/** The first line of each tray row: the path, lines, side, and source. */
const traySummaries = (page: Page): Promise<string[]> =>
  trayItems(page).evaluateAll((items) =>
    items.map((item) => item.querySelector("p")?.textContent?.trim() ?? ""),
  );

interface RowSelection {
  /** The row indexes of the first and last selected row, for the pointer. */
  from: number;
  to: number;
  /** The presses of ArrowDown that reach the first selected row. */
  downs: number;
  /** The presses of Shift+ArrowDown that reach the last selected row. */
  extend: number;
}

type InputMode = "pointer" | "keyboard";
const MODES: InputMode[] = ["pointer", "keyboard"];

async function selectRows(
  page: Page,
  region: Locator,
  mode: InputMode,
  rows: RowSelection,
): Promise<void> {
  if (mode === "pointer") {
    await numberCell(region, rows.from).click();
    if (rows.to !== rows.from) {
      await numberCell(region, rows.to).click({ modifiers: ["Shift"] });
    }
    return;
  }
  await region.focus();
  for (let press = 0; press < rows.downs; press += 1) {
    await page.keyboard.press("ArrowDown");
  }
  for (let press = 0; press < rows.extend; press += 1) {
    await page.keyboard.press("Shift+ArrowDown");
  }
  // Space selects the line under the cursor when no Shift key extended one.
  if (rows.extend === 0) await page.keyboard.press("Space");
}

async function addSelection(page: Page, mode: InputMode): Promise<void> {
  if (mode === "pointer") {
    await page.getByRole("button", { name: "Add reference" }).click();
    return;
  }
  await page.keyboard.press("ControlOrMeta+Shift+R");
}

async function takeLines(
  page: Page,
  region: Locator,
  mode: InputMode,
  rows: RowSelection,
): Promise<void> {
  await selectRows(page, region, mode, rows);
  await addSelection(page, mode);
}

/** Two references of notes.txt, lines 2 to 3 and lines 6 to 7, in the tray of Ada. */
async function fillTray(page: Page): Promise<string[]> {
  await openFileTab(page, "notes.txt");
  const region = fileContent(page);
  await takeLines(page, region, "pointer", {
    from: 1,
    to: 2,
    downs: 0,
    extend: 0,
  });
  await takeLines(page, region, "pointer", {
    from: 5,
    to: 6,
    downs: 0,
    extend: 0,
  });
  await expect(
    agentRegion(page).getByText("2 references", { exact: true }),
  ).toBeVisible();
  await showTray(page);
  const summaries = await traySummaries(page);
  expect(summaries).toEqual([
    "notes.txt, lines 2 to 3",
    "notes.txt, lines 6 to 7",
  ]);
  return summaries;
}

interface SentReference {
  path: string;
  side: string;
  source: string;
  first: number;
  last: number;
  note: string | null;
  commit: string | null;
}

interface SentRequest {
  agent_id: string;
  message: string | null;
  references: SentReference[];
}

async function sentRequests(page: Page): Promise<SentRequest[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) =>
        call.command === "send_request" && call.args.kind === SEND_REQUEST,
    )
    .map((call) => call.args.fields as SentRequest);
}

const settle = (
  page: Page,
  outcome: string,
  reason: string | null = null,
): Promise<void> =>
  page.evaluate(
    ([id, ended, why]) =>
      window.__mockCore.references.settle(id as string, ended as string, why),
    [ADA, outcome, reason] as const,
  );

const waitingText = (page: Page, text: string | RegExp): Locator =>
  agentRegion(page).getByText(text);

const MAIN_ADDED: RowSelection = { from: 3, to: 4, downs: 3, extend: 1 };
const MAIN_REMOVED: RowSelection = { from: 2, to: 2, downs: 2, extend: 0 };
const MAIN_MIXED: RowSelection = { from: 2, to: 4, downs: 2, extend: 2 };

test.describe("US3 and SC-004: take line references", () => {
  for (const mode of MODES) {
    test(`a plain text file, by ${mode}`, async ({ page }) => {
      await openWorkspace(page);
      await recordSpoken(page);
      await openFileTab(page, "notes.txt");

      await takeLines(page, fileContent(page), mode, {
        from: 1,
        to: 3,
        downs: 2,
        extend: 2,
      });

      expect(await spokenTexts(page)).toContain(
        "Reference added, 1 in the tray of Ada",
      );
      await expect(
        agentRegion(page).getByText("1 reference", { exact: true }),
      ).toBeVisible();
      await showTray(page);
      expect(await traySummaries(page)).toEqual(["notes.txt, lines 2 to 4"]);
    });

    test(`a markdown file in Source, by ${mode}`, async ({ page }) => {
      await openWorkspace(page);
      await openFileTab(page, "doc.md");
      await expect(fileContent(page)).toHaveCount(0);

      await page.getByRole("radio", { name: "Source" }).click();
      await expect(fileContent(page)).toBeVisible();
      await takeLines(page, fileContent(page), mode, {
        from: 0,
        to: 2,
        downs: 1,
        extend: 2,
      });

      await showTray(page);
      expect(await traySummaries(page)).toEqual(["doc.md, lines 1 to 3"]);
    });

    test(`an added, a removed, and a mixed selection of a diff, by ${mode}`, async ({
      page,
    }) => {
      await openWorkspace(page);
      await openDiff(page);
      const region = diffRegion(page);

      await takeLines(page, region, mode, MAIN_ADDED);
      await reopenDiff(page);
      await takeLines(page, region, mode, MAIN_REMOVED);
      await reopenDiff(page);
      await takeLines(page, region, mode, MAIN_MIXED);

      await showTray(page);
      expect(await traySummaries(page)).toEqual([
        "src/main.txt, lines 2 to 3, since the last commit",
        "src/main.txt, line 2, old side, since the last commit",
        "src/main.txt, lines 2 to 3, since the last commit",
        "src/main.txt, line 2, old side, since the last commit",
      ]);
    });

    test(`a hunk header, by ${mode}`, async ({ page }) => {
      await openWorkspace(page);
      await openDiff(page);
      const addHunk = diffRegion(page)
        .getByRole("button", { name: "Add hunk" })
        .first();

      if (mode === "pointer") {
        await addHunk.click();
      } else {
        await addHunk.focus();
        await page.keyboard.press("Enter");
      }

      await showTray(page);
      expect(await traySummaries(page)).toEqual([
        "src/main.txt, lines 1 to 4, since the last commit",
      ]);
    });
  }

  test("a drag over the line numbers selects the lines between", async ({
    page,
  }) => {
    await openWorkspace(page);
    await openFileTab(page, "notes.txt");
    const region = fileContent(page);

    await numberCell(region, 2).hover();
    await page.mouse.down();
    await numberCell(region, 4).hover();
    await page.mouse.up();
    await page.getByRole("button", { name: "Add reference" }).click();

    await showTray(page);
    expect(await traySummaries(page)).toEqual(["notes.txt, lines 3 to 5"]);
  });

  for (const size of [DESKTOP, PHONE]) {
    for (const { name, open, region, rows, expected } of [
      {
        name: "a file tab",
        open: (page: Page) => openFileTab(page, "notes.txt"),
        region: fileContent,
        rows: [2, 4],
        expected: "Lines 3 to 5 selected",
      },
      {
        name: "a diff",
        open: (page: Page) => openDiff(page),
        region: diffRegion,
        rows: [MAIN_MIXED.from, MAIN_MIXED.to],
        expected: "New lines 2 to 3 and old line 2 selected",
      },
    ]) {
      test(`the first press in ${name} moves no line, so a drag takes the lines under the mouse, ${size.width} by ${size.height}`, async ({
        page,
      }) => {
        await openWorkspace(page);
        await open(page);
        await page.setViewportSize(size);
        const [from, to] = rows.map((row) => numberCell(region(page), row));
        await to.scrollIntoViewIfNeeded();
        const start = await middleOf(from);
        const end = await middleOf(to);

        await page.mouse.move(start.x, start.y);
        await page.mouse.down();
        await expect(addReferenceButton(page)).toBeInViewport({ ratio: 1 });
        expect(await middleOf(from)).toEqual(start);
        await page.mouse.move(end.x, end.y, { steps: 5 });
        await page.mouse.up();

        await expect(
          page.getByRole("status").filter({ hasText: "selected" }),
        ).toHaveText(expected);
      });
    }
  }

  for (const size of [DESKTOP, PHONE]) {
    test(`the bar of a selection is in view in a long file, ${size.width} by ${size.height}`, async ({
      page,
    }) => {
      await openWorkspace(page);
      await page.evaluate(
        (text) => window.__mockCore.writeFile("notes.txt", text),
        numberedLines("note", LONG_FILE_LINES),
      );
      await openFileTab(page, "notes.txt");
      await page.setViewportSize(size);
      const region = fileContent(page);
      const cell = numberCell(region, LONG_FILE_LINES / 2);
      await cell.scrollIntoViewIfNeeded();
      const start = await middleOf(cell);

      await page.mouse.move(start.x, start.y);
      await page.mouse.down();
      await page.mouse.up();

      await expect(addReferenceButton(page)).toBeInViewport({ ratio: 1 });
      expect(await middleOf(cell)).toEqual(start);

      // The bar covers no line that the keys reach.
      for (let press = 0; press < SCREEN_OF_LINES; press += 1) {
        await page.keyboard.press("Shift+ArrowDown");
      }
      await expectCursorAboveBar(page, region);
    });
  }

  for (const size of [SMALL_DESKTOP, PHONE]) {
    test(`a press and Add reference move no line of a long file at its top, ${size.width} by ${size.height}`, async ({
      page,
    }) => {
      await openWorkspace(page);
      await page.evaluate(
        (text) => window.__mockCore.writeFile("notes.txt", text),
        numberedLines("note", LONG_FILE_LINES),
      );
      await openFileTab(page, "notes.txt");
      await page.setViewportSize(size);
      const cell = numberCell(fileContent(page), 4);
      await expect(cell).toBeInViewport({ ratio: 1 });
      const start = await middleOf(cell);

      await page.mouse.move(start.x, start.y);
      await page.mouse.down();
      await expect(addReferenceButton(page)).toBeInViewport({ ratio: 1 });
      expect(await middleOf(cell)).toEqual(start);
      await page.mouse.up();

      await addReferenceButton(page).click();
      await expect(addReferenceButton(page)).toHaveCount(0);
      await expect(fileContent(page)).toBeFocused();
      expect(await middleOf(cell)).toEqual(start);
    });

    test(`a drag to the last line in view of a long diff ends at that line, ${size.width} by ${size.height}`, async ({
      page,
    }) => {
      await openLongDiff(page);
      await page.setViewportSize(size);
      const region = diffRegion(page);
      await region.scrollIntoViewIfNeeded();
      const lastRow = await lastRowUnderPointer(region);
      const start = await middleOf(numberCell(region, Math.floor(lastRow / 2)));
      const end = await middleOf(numberCell(region, lastRow));

      await page.mouse.move(start.x, start.y);
      await page.mouse.down();
      await expect(addReferenceButton(page)).toBeInViewport({ ratio: 1 });
      await page.mouse.move(end.x, end.y, { steps: 5 });
      for (let move = 1; move <= 5; move += 1) {
        await page.mouse.move(end.x + move, end.y);
      }
      await page.mouse.up();

      await expect(cursorRow(region)).toHaveAttribute(
        "data-row-index",
        String(lastRow),
      );
    });

    test(`the bar covers no line that the keys reach in a long diff, ${size.width} by ${size.height}`, async ({
      page,
    }) => {
      await openLongDiff(page);
      await page.setViewportSize(size);
      const region = diffRegion(page);
      await numberCell(region, 1).click();

      for (let press = 0; press < SCREEN_OF_LINES; press += 1) {
        await page.keyboard.press("Shift+ArrowDown");
      }

      await expectCursorAboveBar(page, region);
    });
  }

  test("the names of the parts stay in place from one part to the next", async ({
    page,
  }) => {
    await openWorkspace(page);
    await workspaceTab(page).click();
    const parts = page.getByRole("tablist", { name: "File view parts" });
    await expect(treeItem(page, "notes.txt")).toBeVisible();
    const place = await parts.boundingBox();

    for (const name of ["Changes", "History", "Files"]) {
      const part = parts.getByRole("tab", { name, exact: true });
      await part.click();
      await expect(part).toHaveAttribute("aria-selected", "true");
      expect(await parts.boundingBox()).toEqual(place);
    }
  });

  test("S4: the tray moves, notes, and removes references", async ({
    page,
  }) => {
    await openWorkspace(page);
    await fillTray(page);
    await openFileTab(page, "notes.txt");
    await takeLines(page, fileContent(page), "pointer", {
      from: 8,
      to: 9,
      downs: 0,
      extend: 0,
    });
    await expect(trayItems(page)).toHaveCount(3);

    await trayList(page)
      .getByRole("button", { name: "Move up, notes.txt, lines 9 to 10" })
      .click();
    await trayList(page)
      .getByRole("button", { name: "Move up, notes.txt, lines 9 to 10" })
      .click();
    await trayList(page)
      .getByRole("button", { name: "Edit note, notes.txt, lines 9 to 10" })
      .click();
    await agentRegion(page).getByLabel("Note", { exact: true }).fill("why");
    await page.keyboard.press("Enter");
    await trayList(page)
      .getByRole("button", { name: "Remove, notes.txt, lines 2 to 3" })
      .click();

    expect(await traySummaries(page)).toEqual([
      "notes.txt, lines 9 to 10",
      "notes.txt, lines 6 to 7",
    ]);
    await expect(trayItems(page).first()).toContainText("Note: why");
  });

  test("the selection stays across a live load of the file tab", async ({
    page,
  }) => {
    await openWorkspace(page);
    await openFileTab(page, "notes.txt");
    const region = fileContent(page);
    await numberCell(region, 1).click();
    await numberCell(region, 2).click({ modifiers: ["Shift"] });
    await expect(
      page.getByRole("button", { name: "Add reference" }),
    ).toBeVisible();

    await page.evaluate(() =>
      window.__mockCore.writeFile("notes.txt", "changed on disk\n".repeat(12)),
    );

    await expect(region.getByText("changed on disk").first()).toBeVisible({
      timeout: LIVE_BUDGET_MS,
    });
    await expect(
      page.getByRole("button", { name: "Add reference" }),
    ).toBeVisible();
    await expect(region.locator('tr[data-selected="true"]')).toHaveCount(2);
  });
});

test.describe("US2/S3: the live diff pauses while lines are selected", () => {
  const files: ChangedFile[] = [
    { path: "src/main.txt", kind: "modified", old_path: null, secret: false },
  ];
  const diffOf = (line: string): string =>
    ["@@ -1,2 +1,2 @@", " first", "-old", `+${line}`, ""].join("\n");

  test("nothing loads while a line is selected, and the diff follows after the selection ends", async ({
    page,
  }) => {
    test.setTimeout(LONG_TEST_TIMEOUT_MS);
    await openWorkspace(page);
    await openDiff(page, "src/main.txt", {
      files,
      diffs: { "src/main.txt": diffOf("write 0") },
    });
    await expect(diffRegion(page)).toContainText("write 0");
    await numberCell(diffRegion(page), 1).click();
    await expect(page.getByText(PAUSE_TEXT)).toBeVisible();
    // A load that began before the press may still end.
    await page.waitForTimeout(500);
    const before = await countRequests(page, CHANGES_REQUEST);

    await page.evaluate(
      (text) =>
        window.__mockCore.setChanges(
          [
            {
              path: "src/main.txt",
              kind: "modified",
              old_path: null,
              secret: false,
            },
          ],
          { "src/main.txt": text },
        ),
      diffOf("write 1"),
    );
    await page.waitForTimeout(QUIET_MS);

    expect(await countRequests(page, CHANGES_REQUEST)).toBe(before);
    await expect(diffRegion(page)).not.toContainText("write 1");

    await page.keyboard.press("Escape");

    await expect(diffRegion(page)).toContainText("write 1", {
      timeout: LIVE_BUDGET_MS,
    });
    await expect(page.getByText(PAUSE_TEXT)).toHaveCount(0);
  });
});

test.describe("US4: send the tray", () => {
  test("S1 and SC-006: Send while the agent works keeps the references locked and types nothing until the outcome", async ({
    page,
  }) => {
    await openWorkspace(page);
    await recordSpoken(page);
    await fillTray(page);
    await messageField(page).fill("please look");

    await sendButton(page).click();

    await expect(
      waitingText(page, "Waiting, place 1, the agent works on a turn"),
    ).toBeVisible();
    await expect(sendButton(page)).toHaveCount(0);
    await expect(waitingText(page, "A references message waits")).toBeVisible();
    await expect(page.getByText("Waiting to be sent")).toHaveCount(2);
    await expect(
      trayList(page).getByRole("button", { name: /^Remove, / }),
    ).toHaveCount(0);
    expect(await sentTerminalInputs(page)).toEqual([]);
    const [request] = await sentRequests(page);
    expect(request.message).toBe("please look");
    expect(request.references.map(({ first, last }) => [first, last])).toEqual([
      [2, 3],
      [6, 7],
    ]);

    await settle(page, "submitted");

    await expect(
      agentRegion(page).getByText("2 references", { exact: true }),
    ).toHaveCount(0);
    expect(await spokenTexts(page)).toContain("References sent to Ada");
  });

  test("SC-006: Send while a question shows says why it waits", async ({
    page,
  }) => {
    await openWorkspace(page);
    await fillTray(page);
    await page.evaluate(
      (id) =>
        window.__mockCore.waiting.setHeadReason(id, {
          code: "question_on_screen",
        }),
      ADA,
    );

    await sendButton(page).click();

    await expect(
      waitingText(page, "Waiting, place 1, a question shows on the screen"),
    ).toBeVisible();
    await expect(page.getByText("Waiting to be sent")).toHaveCount(2);
    expect(await sentTerminalInputs(page)).toEqual([]);
  });

  test("S4 and SC-006: Send to an asleep agent offers Send and waits for the wake", async ({
    page,
  }) => {
    await openWorkspace(page, { status: "asleep" });
    await fillTray(page);

    await expect(sendButton(page)).toBeVisible();
    await sendButton(page).click();

    await expect(
      waitingText(page, /^Waiting, place 1, the agent is being woken/),
    ).toBeVisible();
    await expect(page.getByText("Waiting to be sent")).toHaveCount(2);
    expect(await sentTerminalInputs(page)).toEqual([]);
  });

  test("S5: a stopped agent gets no Send, and the tray says why", async ({
    page,
  }) => {
    await openWorkspace(page, { status: "stopped" });
    await fillTray(page);

    await expect(sendButton(page)).toHaveCount(0);
    await expect(waitingText(page, NOT_RUNNING_TEXT)).toBeVisible();
    await expect(trayItems(page)).toHaveCount(2);
  });

  test("S3 and SC-007: a message that was typed and not submitted unlocks the references with its reason", async ({
    page,
  }) => {
    await openWorkspace(page);
    await recordSpoken(page);
    const before = await fillTray(page);
    await sendButton(page).click();
    await expect(page.getByText("Waiting to be sent")).toHaveCount(2);

    await settle(
      page,
      "not_submitted",
      "the text did not show at the input line",
    );

    await expect(agentRegion(page).getByText(NOT_SUBMITTED_TEXT)).toBeVisible();
    expect(await traySummaries(page)).toEqual(before);
    await expect(page.getByText("Waiting to be sent")).toHaveCount(0);
    await expect(sendButton(page)).toBeVisible();
    expect(await spokenTexts(page)).toContain(NOT_SUBMITTED_TEXT);
  });

  test("SC-007: a message that the person withdraws from the waiting list unlocks the references with its reason", async ({
    page,
  }) => {
    await openWorkspace(page);
    await recordSpoken(page);
    const before = await fillTray(page);
    await sendButton(page).click();
    await expect(page.getByText("Waiting to be sent")).toHaveCount(2);

    await openAgentTab(page, "Details");
    await agentRegion(page)
      .getByRole("group", { name: /^Place 1,/ })
      .getByRole("button", { name: /^Withdraw/ })
      .click();
    await page
      .getByRole("dialog")
      .getByRole("button", { name: "Withdraw", exact: true })
      .click();

    const text = `Not sent: ${WITHDRAWN_REASON}`;
    await expect(
      agentRegion(page).getByText(text, { exact: true }),
    ).toBeVisible();
    expect(await traySummaries(page)).toEqual(before);
    await expect(page.getByText("Waiting to be sent")).toHaveCount(0);
    expect(await spokenTexts(page)).toContain(text);
  });

  test("SC-007: a full queue refuses the message and the tray keeps its references", async ({
    page,
  }) => {
    await openWorkspace(page);
    await recordSpoken(page);
    const before = await fillTray(page);
    await page.evaluate(
      ([id, limit]) => {
        for (let index = 0; index < (limit as number); index += 1) {
          window.__mockCore.waiting.add(id as string, {
            text: `wait ${index}`,
          });
        }
      },
      [ADA, QUEUE_LIMIT] as const,
    );

    await sendButton(page).click();

    const text = `Not sent: the queue of Ada is full: ${QUEUE_LIMIT} directives wait`;
    await expect(
      agentRegion(page).getByText(text, { exact: true }),
    ).toBeVisible();
    expect(await traySummaries(page)).toEqual(before);
    await expect(page.getByText("Waiting to be sent")).toHaveCount(0);
    await expect(sendButton(page)).toBeVisible();
    expect(await spokenTexts(page)).toContain(text);
    expect(await sentTerminalInputs(page)).toEqual([]);
  });

  test("a lost connection keeps the tray, and a message whose outcome was missed is unlocked", async ({
    page,
  }) => {
    await openWorkspace(page);
    const before = await fillTray(page);
    await sendButton(page).click();
    await expect(page.getByText("Waiting to be sent")).toHaveCount(2);

    await page.evaluate(() =>
      window.__mockCore.push({ status: "not_reachable" }),
    );
    await expect(agentRegion(page)).toHaveCount(0);
    // The outcome comes while no window listens; the office no longer holds the entry.
    await page.evaluate((id) => window.__mockCore.waiting.take(id), ADA);
    await page.evaluate(() => window.__mockCore.push({ status: "connected" }));

    await expect(
      agentRegion(page).getByText("The outcome is not known"),
    ).toBeVisible();
    await showTray(page);
    expect(await traySummaries(page)).toEqual(before);
    await expect(page.getByText("Waiting to be sent")).toHaveCount(0);
  });

  test("a message whose answer was lost stays locked, so it cannot be sent twice", async ({
    page,
  }) => {
    await openWorkspace(page);
    await fillTray(page);
    await page.evaluate(() => window.__mockCore.references.loseNextAnswer());

    await sendButton(page).click();
    await expect(agentRegion(page)).toHaveCount(0);
    await page.evaluate(() => window.__mockCore.push({ status: "connected" }));

    await expect(waitingText(page, /^Waiting, place 1/)).toBeVisible();
    await expect(sendButton(page)).toHaveCount(0);
    expect(await countRequests(page, SEND_REQUEST)).toBe(1);

    await settle(page, "submitted");
    await expect(
      agentRegion(page).getByText("2 references", { exact: true }),
    ).toHaveCount(0);
  });

  test("the old side of a diff goes with the full id of the last commit", async ({
    page,
  }) => {
    await openWorkspace(page);
    await openDiff(page);
    await takeLines(page, diffRegion(page), "pointer", MAIN_REMOVED);

    await sendButton(page).click();

    await expect
      .poll(() => sentRequests(page).then((list) => list.length))
      .toBe(1);
    const [request] = await sentRequests(page);
    expect(request.references).toHaveLength(1);
    const [old] = request.references;
    expect(old.side).toBe("old");
    expect(old.source).toBe("since_last_commit");
    expect(old.commit).toMatch(FULL_COMMIT_ID);
  });
});

test.describe("US5 and SC-008: a reference that changed since it was taken", () => {
  async function takeThreeFiles(page: Page): Promise<void> {
    for (const path of ["notes.txt", "hostile.txt", "src/main.txt"]) {
      await openFileTab(page, path);
      await takeLines(page, fileContent(page), "pointer", {
        from: 2,
        to: 3,
        downs: 0,
        extend: 0,
      });
    }
    await showTray(page);
    await expect(trayItems(page)).toHaveCount(3);
    await expect(page.getByText(STALE_MARK)).toHaveCount(0);
  }

  test("a changed, a deleted, and a shortened file are marked within 5 seconds, and Send asks first", async ({
    page,
  }) => {
    test.setTimeout(LONG_TEST_TIMEOUT_MS);
    await openWorkspace(page);
    await takeThreeFiles(page);

    await page.evaluate((lines) => {
      window.__mockCore.writeFile(
        "notes.txt",
        lines.replace("note 3", "edited"),
      );
      window.__mockCore.writeFile("hostile.txt", null);
      window.__mockCore.writeFile("src/main.txt", "main 1\nmain 2\n");
    }, numberedLines("note"));

    await expect(trayList(page).getByText(STALE_MARK)).toHaveCount(3, {
      timeout: STALE_BUDGET_MS,
    });

    await sendButton(page).click();
    const question = page.getByRole("dialog");
    await expect(question).toContainText(
      "3 references changed since you took them. Send anyway?",
    );
    await question.getByRole("button", { name: "Cancel" }).click();
    await expect(question).toHaveCount(0);
    expect(await countRequests(page, SEND_REQUEST)).toBe(0);

    await sendButton(page).click();
    await question.getByRole("button", { name: "Send anyway" }).click();

    await expect(waitingText(page, /^Waiting, place 1/)).toBeVisible();
    const [request] = await sentRequests(page);
    expect(
      request.references.map(({ path, first, last }) => [path, first, last]),
    ).toEqual([
      ["notes.txt", 3, 4],
      ["hostile.txt", 3, 4],
      ["src/main.txt", 3, 4],
    ]);
  });

  test("an old-side reference is marked when the last commit changed", async ({
    page,
  }) => {
    test.setTimeout(LONG_TEST_TIMEOUT_MS);
    await openWorkspace(page);
    await openDiff(page);
    await takeLines(page, diffRegion(page), "pointer", MAIN_REMOVED);
    await showTray(page);
    await expect(page.getByText(STALE_MARK)).toHaveCount(0);

    await page.evaluate((id) => window.__mockCore.setHead(id), OTHER_COMMIT_ID);

    await expect(trayList(page).getByText(STALE_MARK)).toHaveCount(1, {
      timeout: STALE_BUDGET_MS,
    });
  });
});

test.describe("SC-009: refusals", () => {
  test("a note of 301 characters is refused and one of 300 is kept", async ({
    page,
  }) => {
    await openWorkspace(page);
    await fillTray(page);
    const edit = trayList(page).getByRole("button", {
      name: "Edit note, notes.txt, lines 2 to 3",
    });
    const field = agentRegion(page).getByLabel("Note", { exact: true });

    await edit.click();
    await field.fill("x".repeat(NOTE_LIMIT + 1));
    await page.keyboard.press("Enter");

    await expect(
      agentRegion(page).getByText(
        `A note holds at most ${NOTE_LIMIT} characters`,
      ),
    ).toBeVisible();
    await expect(trayItems(page).first()).not.toContainText("Note: x");

    await field.fill("x".repeat(NOTE_LIMIT));
    await page.keyboard.press("Enter");

    await expect(trayItems(page).first()).toContainText("Note: xxx");
  });

  test("a message that starts with ! is refused and nothing is queued or typed", async ({
    page,
  }) => {
    await openWorkspace(page);
    await recordSpoken(page);
    const before = await fillTray(page);
    await messageField(page).fill("!rm -rf");

    await sendButton(page).click();

    const text = "Not sent: The message cannot start with !, / or #.";
    await expect(
      agentRegion(page).getByText(text, { exact: true }),
    ).toBeVisible();
    expect(await traySummaries(page)).toEqual(before);
    await expect(page.getByText("Waiting to be sent")).toHaveCount(0);
    expect(await sentTerminalInputs(page)).toEqual([]);
    expect(await spokenTexts(page)).toContain(text);
  });

  test("a message of 8,193 characters is refused and nothing is typed", async ({
    page,
  }) => {
    await openWorkspace(page);
    await fillTray(page);
    await messageField(page).fill("a".repeat(MESSAGE_LIMIT + 1));

    await sendButton(page).click();

    await expect(
      agentRegion(page).getByText(
        "Not sent: The message is 1 characters too long.",
      ),
    ).toBeVisible();
    await expect(page.getByText("Waiting to be sent")).toHaveCount(0);
    expect(await sentTerminalInputs(page)).toEqual([]);
  });

  test("the 51st reference is refused with a reason, and the tray keeps 50", async ({
    page,
  }) => {
    test.setTimeout(LONG_TEST_TIMEOUT_MS * 2);
    await openWorkspace(page);
    await recordSpoken(page);
    await page.evaluate(
      (text) => window.__mockCore.writeFile("notes.txt", text),
      numberedLines("note", TRAY_LIMIT + 5),
    );
    await openFileTab(page, "notes.txt");
    await expect(fileContent(page)).toContainText("note 55");
    await fileContent(page).focus();

    for (let taken = 0; taken <= TRAY_LIMIT; taken += 1) {
      await page.keyboard.press("ArrowDown");
      await page.keyboard.press("Space");
      await page.keyboard.press("ControlOrMeta+Shift+R");
    }

    await expect(
      agentRegion(page).getByText("50 references", { exact: true }),
    ).toBeVisible();
    await expect(
      agentRegion(page).getByText(`The tray holds ${TRAY_LIMIT} references`),
    ).toBeVisible();
    expect(await spokenTexts(page)).toContain(
      `The tray holds ${TRAY_LIMIT} references`,
    );
  });
});

test.describe("focus and announcements", () => {
  test("the focus goes to the note field, and stays in the agent region through a send", async ({
    page,
  }) => {
    await openWorkspace(page);
    await fillTray(page);
    const edit = trayList(page).getByRole("button", {
      name: "Edit note, notes.txt, lines 2 to 3",
    });
    await edit.focus();
    await page.keyboard.press("Enter");
    await expect(
      agentRegion(page).getByLabel("Note", { exact: true }),
    ).toBeFocused();
    await page.keyboard.press("Escape");

    await messageField(page).focus();
    await page.keyboard.press("Enter");
    await expect(page.getByText("Waiting to be sent")).toHaveCount(2);
    await expect(
      agentRegion(page).getByRole("button", { name: "Hide", exact: true }),
    ).toBeFocused();

    await settle(page, "submitted");
    await expect(page.locator("#agent-heading")).toBeFocused();
  });

  test("F6 reaches the tray bar before the agent tabs", async ({ page }) => {
    await openWorkspace(page);
    await fillTray(page);
    const focusedName = (): Promise<string> =>
      page.evaluate(() => {
        const element = document.activeElement as HTMLElement | null;
        return (
          element?.getAttribute("aria-label") ??
          element?.textContent?.trim() ??
          ""
        );
      });
    const isInAgentRegion = (): Promise<boolean> =>
      page.evaluate(
        () =>
          document.activeElement
            ?.closest("[data-region]")
            ?.getAttribute("data-region") === "agent",
      );

    for (let press = 0; press < 4 && !(await isInAgentRegion()); press += 1) {
      await page.keyboard.press("F6");
    }
    expect(await isInAgentRegion()).toBe(true);

    // F6 puts the focus on the tray bar, not on the agent tabs.
    expect(await focusedName()).toBe("Hide");
    await page.keyboard.press("Tab");
    expect(await focusedName()).toBe("Send");
  });
});

// Chromium never breaks a number cell, so only the style tells here what
// WebKitGTK shows: from line 10 on, a number under its row.
test("a line wider than the view leaves every row one line high, with its number beside it", async ({
  page,
}) => {
  const wideLines = Array.from(
    { length: LINE_COUNT },
    (_, index) => `line ${index + 1} ${"word ".repeat(80)}`,
  );
  const expectOneLineRows = async (region: Locator): Promise<void> => {
    await expect(region).toContainText("line 12 word");
    const rows = region.locator("tr[data-row-index]:has([data-number])");
    const heights = await rows.evaluateAll((all) =>
      all.map((row) => Math.round(row.getBoundingClientRect().height)),
    );
    expect(heights).toHaveLength(LINE_COUNT);
    expect(new Set(heights).size, `${heights}`).toBe(1);
    for (const cell of await region.locator("[data-number]").all()) {
      await expect(cell).toHaveCSS("white-space", "nowrap");
    }
  };
  await openWorkspace(page);
  await page.evaluate(
    (text) => window.__mockCore.writeFile("notes.txt", text),
    `${wideLines.join("\n")}\n`,
  );

  await openFileTab(page, "notes.txt");
  await expectOneLineRows(fileContent(page));

  await openDiff(page, "src/main.txt", {
    files: [
      { path: "src/main.txt", kind: "modified", old_path: null, secret: false },
    ],
    diffs: {
      "src/main.txt": [
        "diff --git a/src/main.txt b/src/main.txt",
        "--- a/src/main.txt",
        "+++ b/src/main.txt",
        `@@ -1,${LINE_COUNT} +1,${LINE_COUNT} @@`,
        ...wideLines.map((line) => ` ${line}`),
        "",
      ].join("\n"),
    },
  });
  await expectOneLineRows(diffRegion(page));
});
