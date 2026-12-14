// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { SeededArchivedAgent } from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
  agentTreeRow,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };

const RESTORE_DELAY_MS = 300;

const spoken = (page: Page): Locator =>
  page.locator("p.sr-only[aria-live='polite']:not([role='status'])");

const group = (page: Page): Locator =>
  organizationTree(page).getByRole("treeitem", { name: /^Archived,/ });

const dialog = (page: Page, name: string): Locator =>
  page.getByRole("dialog", { name });

const tab = (page: Page, name: string): Locator =>
  agentRegion(page).getByRole("tab", { name });

async function openGroup(page: Page): Promise<void> {
  await group(page).focus();
  await page.keyboard.press("Enter");
  await expect(group(page)).toHaveAttribute("aria-expanded", "true");
}

async function tabTo(page: Page, target: Locator): Promise<void> {
  for (let press = 0; press < 24; press += 1) {
    const position = await target.evaluate((element) => {
      if (element === document.activeElement) return "here";
      const follows =
        document.activeElement?.compareDocumentPosition(element) ?? 0;
      return follows & Node.DOCUMENT_POSITION_PRECEDING ? "before" : "after";
    });
    if (position === "here") return;
    await page.keyboard.press(position === "before" ? "Shift+Tab" : "Tab");
  }
  await expect(target).toBeFocused();
}

async function answerByKeys(
  page: Page,
  box: Locator,
  label: string,
): Promise<void> {
  await tabTo(page, box.getByRole("button", { name: label, exact: true }));
  await page.keyboard.press("Enter");
}

test("0044 review M4: opening an archived agent while an active one is open does not announce it, and archiving the open agent announces it once", async ({
  page,
}) => {
  await openWindow(page, {
    agents: [agent("agent-ada", "Ada"), agent("agent-bob", "Bob")],
    projects: [SITE],
    archivedAgents: [
      {
        ...agent("agent-bob", "Bob", "stopped", { project_id: SITE.id }),
        archive: {
          at: Date.UTC(2026, 11, 12),
          by: "user",
          set_id: "set-bob",
          last_place: {
            role: null,
            parent_id: null,
            parent_name: null,
            team_id: null,
            team_name: null,
            project_id: SITE.id,
          },
        },
      },
    ],
  });
  await openView(page, "Organization");

  // Open active agent Ada
  await agentTreeRow(page, "Ada").click();
  await expect(agentHeading(page)).toHaveText("Ada");

  // Open archived agent Bob while active agent was open
  await openGroup(page);
  await agentTreeRow(page, "Bob").click();
  await expect(agentHeading(page)).toHaveText("Bob");
  await expect(spoken(page)).not.toContainText("Bob was archived.");

  // Now open Ada again and archive Ada from this window
  await agentTreeRow(page, "Ada").click();
  await expect(agentHeading(page)).toHaveText("Ada");
  await tab(page, "Details").click();
  await agentRegion(page).getByRole("button", { name: "Archive" }).click();
  const box = dialog(page, "Archive Ada?");
  await box.getByRole("button", { name: "Archive", exact: true }).click();
  await expect(spoken(page)).toHaveText("Ada was archived.");
});

test("0044 review M5: restore of an archived member whose lead is archived from its Details tab shows the result in the visible office notice", async ({
  page,
}) => {
  const orlaArchived: SeededArchivedAgent = {
    ...agent("agent-orla", "Orla", "stopped", { project_id: SITE.id }),
    archive: {
      at: Date.UTC(2026, 11, 12),
      by: "user",
      set_id: "set-orla",
      last_place: {
        role: "member",
        parent_id: "agent-gone",
        parent_name: "Gil",
        team_id: "team-gone",
        team_name: "Gone",
        project_id: SITE.id,
      },
    },
  };

  await openWindow(page, {
    agents: [agent("agent-ada", "Ada")],
    projects: [SITE],
    archivedAgents: [orlaArchived],
  });
  await openView(page, "Organization");
  await openGroup(page);
  await agentTreeRow(page, "Orla").click();
  await expect(agentHeading(page)).toHaveText("Orla");

  await tab(page, "Details").click();
  await agentRegion(page).getByRole("button", { name: "Restore" }).click();
  const box = dialog(page, "Restore Orla?");
  await box.getByRole("button", { name: "Restore", exact: true }).click();

  const notice = page.getByRole("alert");
  await expect(notice).toContainText("The agent was restored.");
  await expect(notice).toContainText(
    "Orla is now an agent without a role in No team, because its lead is not active.",
  );
});

/** The mock answers at once, so the dialog never shows busy. This holds the
 * restore answer back, so the buttons are disabled while it waits. */
async function answerRestoreSlowly(page: Page): Promise<void> {
  await page.addInitScript((delayMs: number) => {
    type Internals = {
      invoke: (command: string, args?: unknown) => Promise<unknown>;
    };
    let internals: Internals | undefined;
    Object.defineProperty(window, "__TAURI_INTERNALS__", {
      configurable: true,
      get: () => internals,
      set: (installed: Internals) => {
        const invoke = installed.invoke.bind(installed);
        internals = {
          ...installed,
          invoke: async (command, args) => {
            if (JSON.stringify(args ?? null).includes('"agent.restore"')) {
              await new Promise((resolve) => setTimeout(resolve, delayMs));
            }
            return invoke(command, args);
          },
        };
      },
    });
  }, RESTORE_DELAY_MS);
}

test("0044 review M6: after a ceo_exists restore refusal the dialog stays open and focus goes back to Confirm", async ({
  page,
}) => {
  const caiArchived: SeededArchivedAgent = {
    ...agent("agent-cai", "Cai", "stopped", { project_id: SITE.id }),
    archive: {
      at: Date.UTC(2026, 11, 12),
      by: "user",
      set_id: "set-cai",
      last_place: {
        role: "ceo",
        parent_id: null,
        parent_name: null,
        team_id: null,
        team_name: null,
        project_id: SITE.id,
      },
    },
  };

  await answerRestoreSlowly(page);
  await openWindow(page, {
    agents: [agent("agent-ada", "Ada", "working", { project_id: SITE.id })],
    projects: [SITE],
    hierarchy: {
      ceo: { id: "agent-ada", role: "ceo" },
      teams: [],
      unassigned: [],
    },
    archivedAgents: [caiArchived],
  });
  await openView(page, "Organization");
  await openGroup(page);
  await agentTreeRow(page, "Cai").click();
  await expect(agentHeading(page)).toHaveText("Cai");

  await tab(page, "Details").click();
  await agentRegion(page).getByRole("button", { name: "Restore" }).click();
  const box = dialog(page, "Restore Cai?");
  await answerByKeys(page, box, "Restore");
  await expect(box.getByRole("button", { name: "Restoring" })).toBeDisabled();

  await expect(box.getByRole("alert")).toHaveText(
    "The office already has a CEO.",
  );
  await expect(box).toBeVisible();
  await expect(
    box.getByRole("button", { name: "Restore", exact: true }),
  ).toBeFocused();
});
