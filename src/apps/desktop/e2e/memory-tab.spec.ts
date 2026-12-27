// SPDX-License-Identifier: AGPL-3.0-or-later

// Reading, changing, and deciding in the Memory tab (0101 US1 to US3, FR-001
// to FR-003).

import { expect, test, type Locator, type Page } from "@playwright/test";
import { chooseOption } from "./support/choice-field";
import {
  installMockMemory,
  type MemoryItemSeed,
  type MemoryMockOptions,
} from "./support/mock-memory";
import { openView } from "./support/navigation";
import {
  agentRegion,
  expectNoViolations,
  ITEM_UPDATE_BUDGET_MS,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const SCOPE = { kind: "project", id: SITE.id } as const;
const ACTIVE_CAP = 200;
const TEXT_MAX_LENGTH = 2000;
/** Search, two buttons, three filters, and the switch come before the rows. */
const MOST_TAB_STOPS_TO_ROW = 10;
const NARROW_VIEWPORT = { width: 360, height: 800 };

const PORT: MemoryItemSeed = {
  item_id: "entry-port",
  title: "Port of the test server",
  text: "The test server listens on 4100.",
  source: "docs/test.md",
};
const BUILD: MemoryItemSeed = {
  item_id: "entry-build",
  title: "Build command",
  text: "Run make all.",
  kind: "how-to",
};

const proposal = (
  itemId: string,
  entry: MemoryItemSeed,
  fields: Partial<MemoryItemSeed>,
): MemoryItemSeed => ({
  ...entry,
  item_id: itemId,
  entry_id: entry.item_id,
  proposal_id: itemId,
  item_kind: "change",
  state: "proposed",
  base_version: 1,
  marks: ["waiting"],
  ...fields,
});
const PORT_CHANGE = proposal("change-port", PORT, {
  text: "The test server listens on 4200.",
});
const BUILD_REMOVAL = proposal("removal-build", BUILD, {
  item_kind: "removal",
  reason: "The make file is gone.",
});
const NEW_ENTRY: MemoryItemSeed = {
  item_id: "entry-proposed",
  title: "Deploy on Friday",
  item_kind: "proposed_entry",
  state: "proposed",
  marks: ["waiting"],
};

async function openMemory(
  page: Page,
  items: MemoryItemSeed[],
  options: Partial<MemoryMockOptions> = {},
): Promise<void> {
  await installMockMemory(page, {
    memories: [{ scope: SCOPE, items }],
    ...options,
  });
  await openWindow(page, {
    projects: [SITE],
    hierarchy: { ceo: null, teams: [], unassigned: [] },
  });
  await openView(page, "Organization");
  await organizationTree(page)
    .getByRole("treeitem", { name: /^Project Site,/ })
    .click();
  await page.locator("#place-tab-memory").click();
}

const button = (page: Page, name: string): Locator =>
  agentRegion(page).getByRole("button", { name, exact: true });
const rows = (page: Page): Locator =>
  agentRegion(page).locator("[data-memory-item]");
const row = (page: Page, itemId: string): Locator =>
  agentRegion(page).locator(`[data-memory-item="${itemId}"]`);
const heading = (page: Page, name: string): Locator =>
  agentRegion(page).getByRole("heading", { name, exact: true });
const field = (page: Page, name: string): Locator =>
  agentRegion(page).getByRole("textbox", { name, exact: true });
const search = (page: Page): Locator =>
  agentRegion(page).getByRole("searchbox", { name: "Search memory" });

const keptItems = (page: Page) =>
  page.evaluate((scope) => window.__mockMemory?.items(scope) ?? [], SCOPE);
const changeAsAgent = (page: Page, entryId: string, text: string) =>
  page.evaluate(
    ([scope, id, next]) => window.__mockMemory?.changeAsAgent(scope, id, next),
    [SCOPE, entryId, text] as const,
  );

test("the list shows the newest change first, and each entry with its marks as words (0101/FR-001)", async ({
  page,
}) => {
  await openMemory(page, [
    {
      ...PORT,
      marks: ["pinned", "needs_look"],
      flags: [{ reason: "source_gone", other_entry_id: null, found_at: 1 }],
    },
    PORT_CHANGE,
    { ...BUILD, marks: ["new"] },
  ]);

  await expect(rows(page)).toHaveText([
    /Build command\s*new.*how-to, Bo \(agent\)/s,
    /Port of the test server\s*waiting.*change, fact, Bo \(agent\)/s,
    /Port of the test server\s*pinned\s*needs a look.*source file does not exist any more/s,
  ]);
  await button(page, "Waiting 1").click();
  await expect(rows(page)).toHaveCount(1);
  await button(page, "Needs a look 1").click();
  await expect(row(page, PORT.item_id)).toBeVisible();
  await expect(rows(page)).toHaveCount(1);
  await expectNoViolations(page);
});

test("the search looks in titles and texts, and names archived entries that match", async ({
  page,
}) => {
  await openMemory(page, [
    PORT,
    { item_id: "entry-in-text", title: "Notes", text: "Port 4100 is free" },
    BUILD,
    { item_id: "entry-old", title: "Old port", state: "archived" },
  ]);

  await search(page).fill("PORT 4100");
  await expect(rows(page)).toHaveCount(2);
  await search(page).fill("port");
  await expect(rows(page)).toContainText(["Port of the test server", "Notes"]);
  await expect(agentRegion(page).getByText("2 entries found")).toBeVisible();

  await search(page).fill("old");
  await expect(agentRegion(page)).toContainText("No entry matches.");
  await expect(agentRegion(page)).toContainText(
    "1 entry that is archived or rejected matches.",
  );
  await agentRegion(page)
    .getByRole("checkbox", {
      name: "Show archived (1 of 200) and rejected (0 of 200)",
    })
    .check();
  await expect(rows(page)).toHaveText([/Old port\s*archived/s]);

  await search(page).fill("nothing like this");
  await button(page, "Clear search and filter").click();
  await expect(search(page)).toBeFocused();
  await expect(rows(page)).toHaveCount(4);
});

test("a named entry among 200 opens with the keyboard alone, and focus comes back to it (0101/SC-002)", async ({
  page,
}) => {
  await openMemory(
    page,
    Array.from({ length: ACTIVE_CAP }, (_, index) => ({
      item_id: `entry-${index}`,
      title: `Entry number ${index}.`,
    })),
  );
  await expect(rows(page)).toHaveCount(ACTIVE_CAP);
  await page.locator("#place-tab-memory").focus();

  await page.keyboard.press("Tab");
  if (!(await search(page).evaluate((box) => box === document.activeElement))) {
    await page.keyboard.press("Tab");
  }
  await expect(search(page)).toBeFocused();
  await page.keyboard.type("number 137.");
  await expect(rows(page)).toHaveCount(1);
  for (let step = 0; step < MOST_TAB_STOPS_TO_ROW; step += 1) {
    const isOnRow = await row(page, "entry-137").evaluate(
      (shown) => shown === document.activeElement,
    );
    if (isOnRow) break;
    await page.keyboard.press("Tab");
  }
  await expect(row(page, "entry-137")).toBeFocused();
  await page.keyboard.press("Enter");

  await expect(heading(page, "Entry number 137.")).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(button(page, "Back to the list")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(row(page, "entry-137")).toBeFocused();
});

test("the person adds an entry and edits it, and the earlier version stays in the history (0101/FR-002)", async ({
  page,
}) => {
  await openMemory(page, []);
  await expect(agentRegion(page)).toContainText("No entries yet.");

  await button(page, "Add entry").click();
  await expect(field(page, "Title")).toBeVisible();
  await expectNoViolations(page);
  await field(page, "Title").fill("Reply language");
  await field(page, "Text").fill("Answer in English.");
  await chooseOption(agentRegion(page).getByLabel("Kind"), {
    label: "decision",
  });
  await button(page, "Add entry").click();
  await expect(agentRegion(page)).toContainText("The entry was added.");
  await expect(button(page, "Add entry")).toBeFocused();
  await expect(rows(page)).toHaveText([/Reply language.*decision, you/s]);

  await rows(page).click();
  await button(page, "Edit").click();
  await field(page, "Text").fill("Answer in Turkish.");
  await button(page, "Save").click();

  await expect(heading(page, "Reply language")).toBeFocused();
  await expect(agentRegion(page)).toContainText("Answer in Turkish.");
  const history = agentRegion(page).getByRole("region", { name: "History" });
  await expect(history.getByRole("listitem")).toHaveCount(2);
  await history
    .getByRole("listitem")
    .filter({ hasText: "Version 1," })
    .getByRole("button", { name: "Show" })
    .click();
  await expect(history).toContainText("Answer in English.");
});

test("a refused save keeps the typed text and changes nothing (0101/SC-004)", async ({
  page,
}) => {
  await openMemory(page, [PORT, BUILD]);
  const before = await keptItems(page);
  const longText = "a".repeat(TEXT_MAX_LENGTH + 1);

  await button(page, "Add entry").click();
  await field(page, "Title").fill("port of the TEST server");
  await field(page, "Text").fill("Another port.");
  await button(page, "Add entry").click();
  await expect(field(page, "Title")).toHaveAccessibleDescription(
    /an active entry has this title/,
  );
  await expect(field(page, "Text")).toHaveValue("Another port.");

  await field(page, "Title").fill("A long one");
  await field(page, "Text").fill(longText);
  await button(page, "Add entry").click();
  await expect(field(page, "Text")).toHaveAccessibleDescription(
    /more than 2000 characters/,
  );
  await expect(field(page, "Text")).toHaveValue(longText);
  expect(await keptItems(page)).toEqual(before);
});

test("the 201st active entry is refused with the reason (0101/SC-004)", async ({
  page,
}) => {
  await openMemory(
    page,
    Array.from({ length: ACTIVE_CAP }, (_, index) => ({
      item_id: `entry-${index}`,
      title: `Entry ${index}`,
    })),
  );

  await button(page, "Add entry").click();
  await field(page, "Title").fill("One more");
  await field(page, "Text").fill("Too many.");
  await button(page, "Add entry").click();

  await expect(agentRegion(page)).toContainText("at most 200 active entries");
  await expect(field(page, "Title")).toHaveValue("One more");
  expect(await keptItems(page)).toHaveLength(ACTIVE_CAP);
});

test("an entry that an agent changed meanwhile shows beside the typed text, and the second save goes through (0101/FR-002)", async ({
  page,
}) => {
  await openMemory(page, [PORT]);
  await row(page, PORT.item_id).click();
  await button(page, "Edit").click();
  await field(page, "Text").fill("My own text.");
  await changeAsAgent(page, PORT.item_id, "The text of the agent.");

  await button(page, "Save").click();
  const newer = agentRegion(page).getByRole("region", {
    name: "The entry now",
  });
  await expect(newer).toContainText("The text of the agent.");
  await expect(field(page, "Text")).toHaveValue("My own text.");
  await expectNoViolations(page);

  await button(page, "Save").click();
  await expect(heading(page, PORT.title)).toBeFocused();
  const [entry] = await keptItems(page);
  expect(entry).toMatchObject({ text: "My own text.", version: 3 });
});

test("pin, confirm, archive, and restore say what they did (0101/FR-002)", async ({
  page,
}) => {
  await openMemory(page, [
    {
      ...PORT,
      marks: ["needs_look"],
      flags: [{ reason: "not_read", other_entry_id: null, found_at: 1 }],
    },
  ]);
  await row(page, PORT.item_id).click();
  const region = agentRegion(page);
  await expect(region).toContainText("Not read or confirmed for 90 days");

  await button(page, "Confirm").click();
  await expect(region).toContainText("confirmed as still right");
  await expect(region).not.toContainText("Not read or confirmed for 90 days");
  await button(page, "Pin").click();
  await expect(region).toContainText("fact, active, pinned");
  await button(page, "Archive").click();
  await expect(region).toContainText("fact, archived");
  await expect(button(page, "Edit")).toHaveCount(0);
  await button(page, "Restore").click();
  await expect(region).toContainText("fact, active");
  await expect(region).not.toContainText("pinned");
});

test("the delete question names the entry, and Cancel keeps it (0101/FR-002)", async ({
  page,
}) => {
  await openMemory(page, [PORT, BUILD]);
  await row(page, BUILD.item_id).click();
  await button(page, "Delete permanently").click();
  const dialog = page.getByRole("dialog", {
    name: "Delete this entry permanently?",
  });
  await expect(dialog).toContainText("Build command");
  await expect(dialog.getByRole("button", { name: "Cancel" })).toBeFocused();
  await expectNoViolations(page);
  await dialog.getByRole("button", { name: "Cancel" }).click();
  expect(await keptItems(page)).toHaveLength(2);

  await button(page, "Delete permanently").click();
  await dialog.getByRole("button", { name: "Delete permanently" }).click();
  await expect(agentRegion(page)).toContainText("The entry was deleted.");
  await expect(row(page, PORT.item_id)).toBeFocused();
  await expect(rows(page)).toHaveCount(1);
});

test("a delete takes no version that came after the question (0101/FR-002)", async ({
  page,
}) => {
  await openMemory(page, [PORT]);
  await row(page, PORT.item_id).click();
  await button(page, "Delete permanently").click();
  const dialog = page.getByRole("dialog", {
    name: "Delete this entry permanently?",
  });
  await changeAsAgent(page, PORT.item_id, "The text of the agent.");
  await expect(agentRegion(page)).toContainText("The text of the agent.");

  const confirm = dialog.getByRole("button", { name: "Delete permanently" });
  await confirm.click();
  await expect(dialog.getByRole("alert")).toContainText("the entry changed");
  // The refusal does not make the question take the newer version.
  await confirm.click();
  await expect(dialog.getByRole("alert")).toContainText("the entry changed");
  expect(await keptItems(page)).toHaveLength(1);

  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(agentRegion(page)).toContainText("The text of the agent.");
});

test("a change shows both versions, and the approved one becomes the entry (0101/FR-003, SC-003)", async ({
  page,
}) => {
  await openMemory(page, [PORT, PORT_CHANGE]);
  await row(page, PORT_CHANGE.item_id).click();
  const waiting = agentRegion(page).getByRole("region", {
    name: "Waiting: Bo (agent) proposes a change",
  });
  await expect(waiting).toContainText("listens on 4100");
  await expect(waiting).toContainText(/listens on 4200\.\s*changed/);
  await expect(waiting.getByText("changed", { exact: true })).toHaveCount(1);
  await expectNoViolations(page);

  await waiting.getByRole("button", { name: "Approve", exact: true }).click();

  await expect(agentRegion(page)).toContainText("The change was approved.");
  await expect(waiting).toHaveCount(0);
  expect(await keptItems(page)).toMatchObject([
    { text: "The test server listens on 4200.", version: 2, state: "active" },
  ]);
});

test("new entries, removals, and changes end as the person decides (0101/SC-003)", async ({
  page,
}) => {
  const secondEntry = { ...NEW_ENTRY, item_id: "entry-second", title: "Two" };
  const portRemoval = proposal("removal-port", PORT, {
    item_kind: "removal",
    reason: "Wrong.",
  });
  await openMemory(page, [
    PORT,
    BUILD,
    NEW_ENTRY,
    secondEntry,
    BUILD_REMOVAL,
    portRemoval,
  ]);
  const decide = async (itemId: string, decision: string) => {
    await row(page, itemId).click();
    await button(page, decision).click();
    await expect(button(page, decision)).toHaveCount(0);
    await button(page, "Back to the list").click();
  };

  await decide(NEW_ENTRY.item_id, "Approve");
  await decide(secondEntry.item_id, "Reject");
  await row(page, BUILD_REMOVAL.item_id).click();
  await expect(agentRegion(page)).toContainText(
    "Reason: The make file is gone.",
  );
  await expect(button(page, "Edit then approve")).toHaveCount(0);
  await button(page, "Back to the list").click();
  await decide(BUILD_REMOVAL.item_id, "Approve");
  await decide(portRemoval.item_id, "Reject");

  await expect(button(page, "Waiting 0")).toBeVisible();
  const states = (await keptItems(page)).map(
    ({ item_id, state }) => [item_id, state] as const,
  );
  expect(Object.fromEntries(states)).toEqual({
    [PORT.item_id]: "active",
    [BUILD.item_id]: "archived",
    [NEW_ENTRY.item_id]: "active",
    [secondEntry.item_id]: "rejected",
    [portRemoval.item_id]: "rejected",
  });

  // A rejected proposal still says what it was, but offers nothing to do.
  await row(page, PORT.item_id).click();
  const rejected = agentRegion(page).getByRole("region", {
    name: "Rejected proposals",
  });
  await expect(rejected).toContainText("proposed to remove this entry");
  await expect(rejected).toContainText("Reason: ");
  await expect(rejected.getByRole("button")).toHaveCount(0);
});

test("an outdated change cannot be approved as it is, but after an edit it can (0101/FR-003)", async ({
  page,
}) => {
  await openMemory(page, [PORT, PORT_CHANGE]);
  await row(page, PORT_CHANGE.item_id).click();
  await expect(button(page, "Approve")).toBeEnabled();
  await changeAsAgent(page, PORT.item_id, "Listens on 4300.");

  await expect(button(page, "Approve")).toBeDisabled({
    timeout: ITEM_UPDATE_BUDGET_MS,
  });
  await expect(button(page, "Approve")).toHaveAccessibleDescription(
    /The entry changed after this proposal/,
  );
  await button(page, "Edit then approve").click();
  await expect(field(page, "Text")).toHaveValue(
    "The test server listens on 4200.",
  );
  await field(page, "Text").fill("Listens on 4400.");
  await button(page, "Approve").click();

  await expect(heading(page, PORT.title)).toBeFocused();
  // Version 3 has the words of the agent.
  expect(await keptItems(page)).toMatchObject([
    { text: "Listens on 4400.", author: { kind: "person" }, version: 4 },
  ]);
});

test("a text of an agent shows as plain text", async ({ page }) => {
  await openMemory(page, [
    { ...PORT, text: '<img src="x" alt="made">[link](https://example.org)' },
  ]);
  await row(page, PORT.item_id).click();

  await expect(agentRegion(page)).toContainText('<img src="x" alt="made">');
  await expect(
    agentRegion(page).getByRole("img", { name: "made" }),
  ).toHaveCount(0);
  await expect(agentRegion(page).getByRole("link")).toHaveCount(0);
});

test("a failed reading says why and is never an empty list", async ({
  page,
}) => {
  await openMemory(page, [PORT], { listFailure: "the office is busy" });
  await expect(agentRegion(page)).toContainText(
    "The memory could not be loaded.",
  );
  await expect(agentRegion(page)).toContainText("the office is busy");
  await expect(agentRegion(page)).not.toContainText("No entries yet");

  await page.evaluate(() => window.__mockMemory?.repairList());
  await button(page, "Try again").click();
  await expect(row(page, PORT.item_id)).toBeVisible();
});

test("an entry deleted elsewhere closes, but the typed text of an edit stays", async ({
  page,
}) => {
  await openMemory(page, [PORT, BUILD]);
  const deleteElsewhere = (entryId: string) =>
    page.evaluate(
      ([scope, id]) => window.__mockMemory?.deleteElsewhere(scope, id),
      [SCOPE, entryId] as const,
    );
  await row(page, BUILD.item_id).click();
  await deleteElsewhere(BUILD.item_id);
  await expect(agentRegion(page)).toContainText("This entry was deleted.");
  await expect(button(page, "Edit")).toHaveCount(0);
  await button(page, "Back to the list").click();
  await expect(row(page, PORT.item_id)).toBeFocused();

  await row(page, PORT.item_id).click();
  await button(page, "Edit").click();
  await field(page, "Text").fill("My own text.");
  await deleteElsewhere(PORT.item_id);
  await expect(agentRegion(page)).toContainText("This entry was deleted.");
  await expect(field(page, "Text")).toHaveValue("My own text.");
});

test("a narrow window shows an open change without a sideways scroll (0101/SC-010)", async ({
  page,
}) => {
  await page.setViewportSize(NARROW_VIEWPORT);
  await openMemory(page, [
    { ...PORT, title: "W".repeat(120) },
    { ...PORT_CHANGE, text: "/a/long/path".repeat(30) },
  ]);
  await expectNoViolations(page);
  await page.locator('[data-memory-item="change-port"]').click();
  await expect(page.getByRole("button", { name: "Reject" })).toBeVisible();

  const isWider = await page.evaluate(
    () => document.documentElement.scrollWidth > window.innerWidth,
  );
  expect(isWider).toBe(false);
  await expectNoViolations(page);
});
