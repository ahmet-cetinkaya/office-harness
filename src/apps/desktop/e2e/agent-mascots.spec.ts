// SPDX-License-Identifier: AGPL-3.0-or-later

// The Office mascots in every small icon of an agent (0076): the Organization
// rows, the agent and archived headers, and both Needs you lists show the
// mascot that the desk of the Office view draws, also while the scene is
// Unavailable.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { deskOf, EYE_SHAPES, pushStatus } from "./support/building-fixtures";
import {
  checkedUnavailable,
  MOCK_APP_VERSION,
  storedOfficeView,
  type OfficeSeed,
  type SeededArchivedAgent,
} from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  item,
  ITEM_UPDATE_BUDGET_MS,
  openWindow,
  organizationTree,
  shortList,
} from "./support/window-fixtures";

interface Kind {
  id: string;
  name: string;
  command: string;
  status: string;
  mascot: string;
}

/** One agent of each kind, each with a status of its own and its expected mascot. */
const KINDS: readonly Kind[] = [
  kind("claude", "Cleo", "claude", "working"),
  kind("codex", "Cody", "codex --model m1", "waiting_for_input"),
  kind("gemini", "Gem", "/usr/bin/gemini", "failed"),
  kind("opencode", "Opal", "opencode", "stopped"),
  kind("pi", "Pia", "pi", "asleep"),
  kind("general", "Gus", "bash", "starting"),
];
const ARCHIVED_NAME = "Arlo";
const ARCHIVED_ID = "agent-arlo";
const FADED_OPACITY = "0.55";
const ROW_ICON_PX = 20;
const HEADER_ICON_PX = 18;

function kind(
  mascotKind: string,
  name: string,
  command: string,
  status: string,
): Kind {
  return {
    id: `agent-${name.toLowerCase()}`,
    name,
    command,
    status,
    mascot: `${mascotKind}:chosen`,
  };
}

const TREE: HierarchyTree = {
  ceo: null,
  teams: [],
  unassigned: KINDS.map(({ id }) => ({ id, role: null })),
};

const ARCHIVED: SeededArchivedAgent = {
  ...agent(ARCHIVED_ID, ARCHIVED_NAME, "stopped", { command: "codex" }),
  archive: {
    at: Date.UTC(2026, 11, 12),
    by: "user",
    set_id: "set-arlo",
    last_place: {
      role: null,
      parent_id: null,
      parent_name: null,
      team_id: null,
      team_name: null,
      project_id: null,
    },
  },
};

function office(extra: OfficeSeed = {}): OfficeSeed {
  return {
    agents: KINDS.map(({ id, name, status, command }) =>
      agent(id, name, status, { command }),
    ),
    hierarchy: TREE,
    archivedAgents: [ARCHIVED],
    needsYou: KINDS.map(({ id }, index) =>
      item(id, "waiting_for_input", (index + 1) * 60_000),
    ),
    ...extra,
  };
}

/** Opens the window with the scene stored as Unavailable (0070/D8). */
async function openUnavailable(page: Page): Promise<void> {
  await openWindow(
    page,
    office({
      lastView: storedOfficeView(
        checkedUnavailable("cannot_start", MOCK_APP_VERSION),
      ),
    }),
  );
}

const characterOf = (place: Locator): Locator => place.locator(".character");
const needsYouSection = (page: Page): Locator =>
  page.getByRole("region", { name: /^Needs you/ });
const archivedGroup = (page: Page): Locator =>
  organizationTree(page).getByRole("treeitem", { name: /^Archived,/ });

async function openArchivedGroup(page: Page): Promise<void> {
  await archivedGroup(page).focus();
  await page.keyboard.press("Enter");
  await expect(archivedGroup(page)).toHaveAttribute("aria-expanded", "true");
}

/** The mascot, the eyes, and the fade that an icon shows. */
async function expectMascot(
  icon: Locator,
  mascot: string,
  status: string,
): Promise<void> {
  await expect(icon).toHaveAttribute("data-mascot", mascot);
  await expect(icon.locator("[data-shape]")).toHaveAttribute(
    "data-shape",
    EYE_SHAPES[status],
  );
  await expect(icon).toHaveAttribute(
    "data-faded",
    String(status === "stopped"),
  );
  await expect(icon.locator("img.mascot")).toHaveCount(1);
  await expect
    .poll(() =>
      icon
        .locator("img.mascot")
        .evaluate((image: HTMLImageElement) => image.naturalWidth),
    )
    .toBeGreaterThan(0);
}

/** The width and height of an icon, in CSS px. */
async function sizeOf(icon: Locator): Promise<[number, number]> {
  const box = await icon.boundingBox();
  return [Math.round(box?.width ?? 0), Math.round(box?.height ?? 0)];
}

test("0076/SC-001: 6 kinds show the desk's mascot in 6 of 6 rows, agent headers, and Needs you entries", async ({
  page,
}) => {
  await openWindow(page, office());
  for (const { id, mascot } of KINDS) {
    await expect(deskOf(page, id).locator("[data-scene-art]")).toHaveAttribute(
      "data-mascot",
      mascot,
    );
  }

  await openView(page, "Organization");
  for (const { name, mascot, status } of KINDS) {
    const entry = shortList(page).getByRole("listitem").filter({
      hasText: name,
    });
    await expectMascot(characterOf(entry), mascot, status);
  }

  await openView(page, /^Needs you/);
  await expect(needsYouSection(page)).toBeVisible();
  for (const { name, mascot, status } of KINDS) {
    const entry = needsYouSection(page)
      .getByRole("listitem")
      .filter({ hasText: name });
    await expectMascot(characterOf(entry), mascot, status);
  }
  // Opening an agent answers its Needs you entry, so the rows come last.
  await openView(page, "Organization");
  for (const { name, mascot, status } of KINDS) {
    const row = agentTreeRow(page, name);
    await expectMascot(characterOf(row), mascot, status);
    expect(await sizeOf(characterOf(row))).toEqual([ROW_ICON_PX, ROW_ICON_PX]);

    await row.click();
    await expect(agentHeading(page)).toHaveText(name);
    const header = characterOf(agentRegion(page).locator("header").first());
    await expectMascot(header, mascot, status);
    expect(await sizeOf(header)).toEqual([HEADER_ICON_PX, HEADER_ICON_PX]);
  }
});

test("0076/SC-002: no small icon of an agent shows the flat 0032 character while the mascots load", async ({
  page,
}) => {
  await openWindow(page, office());
  await openView(page, "Organization");
  await openArchivedGroup(page);
  await agentTreeRow(page, ARCHIVED_NAME).click();
  await expect(agentHeading(page)).toHaveText(ARCHIVED_NAME);
  const archivedHeader = characterOf(
    agentRegion(page).getByRole("group", {
      name: `Archived agent ${ARCHIVED_NAME}`,
    }),
  );
  await expectMascot(archivedHeader, "codex:chosen", "stopped");

  const icons = page.locator(".character");
  // The rows, the archived row and header, and the Waiting on you entries.
  await expect
    .poll(() => icons.count())
    .toBeGreaterThanOrEqual(2 * KINDS.length + 2);
  const looks = await icons.evaluateAll((elements) =>
    elements.map((element) => element.getAttribute("data-mascot") ?? ""),
  );
  expect(looks.filter((look) => !/:(chosen|kind)$/.test(look))).toEqual([]);
});

test("0076/SC-003: with the scene Unavailable, 6 of 6 rows show their mascots", async ({
  page,
}) => {
  await openUnavailable(page);
  await openView(page, "Organization");
  for (const { name, mascot, status } of KINDS) {
    await expectMascot(characterOf(agentTreeRow(page, name)), mascot, status);
  }
});

test("0076/SC-004: a status change shows the new eyes within 2 s on 5 of 5 rows, and an archived row is faded", async ({
  page,
}) => {
  await openUnavailable(page);
  await openView(page, "Organization");
  const changed = KINDS.slice(0, 5);
  for (const { id } of changed) await pushStatus(page, id, "failed");
  for (const { name, mascot } of changed) {
    const icon = characterOf(agentTreeRow(page, name));
    await expect(icon.locator("[data-shape]")).toHaveAttribute(
      "data-shape",
      EYE_SHAPES.failed,
      { timeout: ITEM_UPDATE_BUDGET_MS },
    );
    await expect(icon).toHaveAttribute("data-mascot", mascot);
  }

  await openArchivedGroup(page);
  const archived = characterOf(agentTreeRow(page, ARCHIVED_NAME));
  await expectMascot(archived, "codex:chosen", "stopped");
  await expect(archived).toHaveCSS("opacity", FADED_OPACITY);
});

test("0076/D3: a faded opencode mascot stays opaque and fades only its eyes, as the scene does", async ({
  page,
}) => {
  await openUnavailable(page);
  await openView(page, "Organization");
  const opal = characterOf(agentTreeRow(page, "Opal"));
  await expect(opal).toHaveAttribute("data-faded", "true");
  await expect(opal).toHaveCSS("opacity", "1");
  await expect(opal.locator(".eyes")).toHaveCSS("opacity", FADED_OPACITY);
});

test("0076/SC-006: axe finds 0 serious or critical violations with the tree open, and the icons add no name or image role", async ({
  page,
}) => {
  await openWindow(page, office());
  await openView(page, "Organization");
  await openArchivedGroup(page);
  await expect(agentTreeRow(page, ARCHIVED_NAME)).toBeVisible();

  for (const { name, status } of KINDS) {
    const row = agentTreeRow(page, name);
    await expect(characterOf(row)).toHaveAttribute("aria-hidden", "true");
    await expect(row.getByRole("img")).toHaveCount(0);
    await expect(row).not.toHaveAccessibleName(/mascot|character|claude|pi:/i);
    await expect(row).toHaveAccessibleName(
      new RegExp(`^${name},.*${status.replaceAll("_", " ")}`),
    );
  }
  await expectNoViolations(page);
});
