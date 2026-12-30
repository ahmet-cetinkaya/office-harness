// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  LATEST_RELEASE_API_URL,
  SUPPORT_LABEL,
} from "../src/modules/about/models/project-links";
import {
  navigationRow,
  openAgentTab,
  openView,
  shownView,
} from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  item,
  JUMP_KEY,
  officeScene,
  openWindow,
  organizationTree,
  shortList,
  statusBar,
} from "./support/window-fixtures";
import { installMockCore } from "./support/mock-core";

const NAVIGATION_ORDER = [
  "Office",
  "Organization",
  "Needs you",
  "Tasks",
  "Memory",
  "Templates",
  "Temps",
  "Schedules",
  "Notifications",
  "Settings",
  "About",
];

const AGENTS = [agent("agent-ada", "Ada"), agent("agent-bo", "Bo")];

test.beforeEach(async ({ page }) => {
  await openWindow(page);
});

test("the window has the navigation, main, agent, and status landmarks", async ({
  page,
}) => {
  await expect(
    page.getByRole("navigation", { name: "Navigation" }),
  ).toBeVisible();
  await expect(page.getByRole("main")).toHaveCount(1);
  await expect(
    page.getByRole("complementary", { name: "Agent" }),
  ).toBeVisible();
  await expect(page.getByRole("contentinfo")).toBeVisible();
});

test("a navigation row shows its view and adds its tab, and a tab closes", async ({
  page,
}) => {
  const tabs = page.getByRole("list", { name: "Open views" });
  await expect(tabs.getByRole("listitem")).toHaveText([/^Office/]);

  await page
    .getByRole("navigation")
    .getByRole("link", { name: "Templates" })
    .click();
  await expect(tabs.getByRole("listitem")).toHaveText([
    /^Office/,
    /^Templates/,
  ]);
  await expect(
    tabs.getByRole("button", { name: "Templates", exact: true }),
  ).toHaveAttribute("aria-current", "page");

  await page.getByRole("button", { name: "Close Templates" }).click();
  await expect(
    tabs.getByRole("button", { name: "Office", exact: true }),
  ).toHaveAttribute("aria-current", "page");
  await expect(page.getByRole("button", { name: /^Close Office/ })).toHaveCount(
    0,
  );
});

test("a middle click closes a tab that is not shown and ignores Office", async ({
  page,
}) => {
  const tabs = page.getByRole("list", { name: "Open views" });
  const navigation = page.getByRole("navigation");
  await navigation.getByRole("link", { name: "Templates" }).click();
  await navigation.getByRole("link", { name: "Tasks" }).click();
  await expect(tabs.getByRole("listitem")).toHaveText([
    /^Office/,
    /^Tasks/,
    /^Templates/,
  ]);

  await tabs
    .getByRole("button", { name: "Templates", exact: true })
    .click({ button: "middle" });
  await expect(tabs.getByRole("listitem")).toHaveText([/^Office/, /^Tasks/]);
  await expect(
    tabs.getByRole("button", { name: "Tasks", exact: true }),
  ).toHaveAttribute("aria-current", "page");

  await tabs
    .getByRole("button", { name: "Office", exact: true })
    .click({ button: "middle" });
  await expect(tabs.getByRole("listitem")).toHaveText([/^Office/, /^Tasks/]);

  await tabs
    .getByRole("button", { name: "Tasks", exact: true })
    .click({ button: "middle" });
  await expect(tabs.getByRole("listitem")).toHaveText([/^Office/]);
});

test("the middle button press on a tab has its default blocked, so no selection paste or autoscroll starts", async ({
  page,
}) => {
  const tab = page
    .getByRole("list", { name: "Open views" })
    .getByRole("button", { name: "Office", exact: true });
  // A listener on the document runs after the tab's own handler.
  const wasPrevented = await tab.evaluate((element) => {
    const result: Record<string, boolean> = {};
    for (const button of [0, 1]) {
      const record = (event: MouseEvent): void => {
        result[button] = event.defaultPrevented;
      };
      document.addEventListener("mousedown", record, { once: true });
      element.dispatchEvent(
        new MouseEvent("mousedown", {
          button,
          bubbles: true,
          cancelable: true,
        }),
      );
    }
    return result;
  });
  expect(wasPrevented).toEqual({ 0: false, 1: true });
});

test("the navigation counts and the status bar show as text", async ({
  page,
}) => {
  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await expect(
    navigation.getByRole("link", { name: "Organization 0" }),
  ).toBeVisible();
  const status = page.getByRole("contentinfo");
  await expect(status).toContainText("0 agents");
  await expect(status).toContainText("Needs you: 0");
  await expect(status).toContainText("Office hold: off");
});

const VIEWS_WITH_A_HEADING = [
  "Needs you",
  "Templates",
  "Temps",
  "Schedules",
  "Notifications",
  "Settings",
];

for (const name of VIEWS_WITH_A_HEADING) {
  test(`the ${name} view shows in the middle region and takes focus at its heading`, async ({
    page,
  }) => {
    await openView(page, name);

    const view = shownView(page, name);
    await expect(view).toBeVisible();
    await expect(view.getByRole("heading", { level: 1 }).first()).toBeFocused();
    await expect(view.getByRole("heading", { level: 1 })).toHaveCount(1);
  });
}

test("the Tasks and Organization views name themselves as their tab and region do (0031/FR-003)", async ({
  page,
}) => {
  await openView(page, "Tasks");
  await expect(
    shownView(page, "Tasks").getByRole("heading", { name: "Tasks", level: 1 }),
  ).toBeVisible();

  await openView(page, "Organization");
  await expect(
    shownView(page, "Organization").getByRole("heading", {
      name: "Organization",
      level: 1,
    }),
  ).toBeVisible();
});

test("the Office and Organization views each have one h1", async ({ page }) => {
  await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);

  await openView(page, "Organization");
  await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);
});

test.describe("one region at a time", () => {
  const ONE_REGION_VIEWPORT = { width: 800, height: 900 };

  test.beforeEach(async ({ page }) => {
    await page.setViewportSize(ONE_REGION_VIEWPORT);
    await openWindow(page, {
      agents: AGENTS,
      notifications: [
        {
          id: "notification-1",
          agent_id: "agent-bo",
          agent_name: "Bo",
          event: "exited",
          created_at: 1_700_000_000_000,
          read_at: null,
        },
      ],
    });
  });

  test("the page keeps one main landmark while the agent region shows", async ({
    page,
  }) => {
    await expect(page.getByRole("main")).toHaveCount(1);

    await page.getByRole("button", { name: /^Ada,/ }).click();
    await expect(page.getByRole("main", { name: "Agent" })).toBeVisible();
    await expect(page.getByRole("main")).toHaveCount(1);

    await page.getByRole("button", { name: "Back" }).click();
    await expect(page.getByRole("main", { name: "Office" })).toBeVisible();
    await expectNoViolations(page);
  });

  test("opening a notification shows its agent in full (0033/FR-004)", async ({
    page,
  }) => {
    await openView(page, "Notifications");
    await shownView(page, "Notifications")
      .getByRole("button", { name: "Bo, exited" })
      .click();

    await expect(page.getByRole("main", { name: "Agent" })).toBeVisible();
    await expect(
      page.getByRole("main", { name: "Agent" }).getByRole("heading", {
        name: "Bo",
      }),
    ).toBeVisible();
  });
});

test("the Settings view holds its cards in five groups, with no open form, and showing it changes nothing (0049/SC-003, 0071)", async ({
  page,
}) => {
  await openView(page, "Settings");

  const groups = {
    Safety: ["Office hold", "Schedules made by agents", "Limits"],
    Agents: [
      "Setup guide",
      "CEO guide",
      "Agent language",
      "Idle sleep",
      "Status from CLI hooks",
      "Worktree dependencies",
      "Search by meaning",
    ],
    "Editor and terminal": ["Code editor", "Terminal appearance", "Shortcuts"],
    Appearance: ["App icon color"],
    Security: ["Secrets", "Office token"],
  };
  const view = page.getByRole("region", { name: "Settings", exact: true });
  await expect(view.getByRole("heading", { level: 2 })).toHaveText(
    Object.keys(groups),
  );
  for (const [group, cards] of Object.entries(groups)) {
    const region = view.getByRole("region", { name: group, exact: true });
    for (const card of cards) {
      await expect(
        region.getByRole("region", { name: card, exact: true }),
      ).toBeVisible();
    }
  }
  for (const label of ["Name", "Value", "Font family"]) {
    await expect(page.getByLabel(label, { exact: true })).toHaveCount(0);
  }
  await expect(page.getByLabel(/^New value of/)).toHaveCount(0);
  await expect(
    page.getByRole("switch", { name: "Status from CLI hooks" }),
  ).toBeChecked();
  await expect(
    page.getByRole("switch", { name: "Worktree dependencies" }),
  ).toBeChecked();
  const settings = await page.evaluate(() => window.__mockCore.settings);
  expect(settings.filter((setting) => setting.key !== "last_view")).toEqual([]);
});

test("showing every view makes no request outside the local preview but the About release check (0031/PB-8, 0042/FR-012)", async ({
  context,
  baseURL,
}) => {
  // The window the beforeEach opened has already loaded, so this test opens
  // its own and listens before the first navigation.
  const freshPage = await context.newPage();
  const origin = new URL(baseURL ?? "").origin;
  const foreign: string[] = [];
  freshPage.on("request", (request) => {
    const url = request.url();
    if (!url.startsWith(origin) && !/^(data|blob|about):/.test(url)) {
      foreign.push(url);
    }
  });
  await openWindow(freshPage);

  for (const name of NAVIGATION_ORDER) {
    await openView(freshPage, name);
  }

  // The About view asks for the latest release once, the only outside request.
  expect(foreign).toEqual([LATEST_RELEASE_API_URL]);
});

test("the window is axe clean", async ({ page }) => {
  await expectNoViolations(page);
});

/** The content that proves each view shows, beyond its main landmark. */
function viewContent(page: Page, name: string): Locator {
  if (name === "Office") return officeScene(page);
  if (name === "Organization") return organizationTree(page);
  if (name === "Tasks")
    return page.getByRole("heading", { name: "Tasks", level: 1 });
  return shownView(page, name).getByRole("heading", { level: 1 }).first();
}

test.describe("with agents", () => {
  test.beforeEach(async ({ page }) => {
    await openWindow(page, { agents: AGENTS });
  });

  test("0031/SC-001: each of the 12 views shows with 1 action from the navigation, 12 of 12 with the pointer", async ({
    page,
  }) => {
    for (const name of NAVIGATION_ORDER.slice(1)) {
      await navigationRow(page, name).click();

      await expect(shownView(page, name)).toBeVisible();
      await expect(viewContent(page, name)).toBeVisible();
      await expect(
        page.getByRole("list", { name: "Open views" }).getByRole("button", {
          name,
          exact: true,
        }),
      ).toHaveAttribute("aria-current", "page");
      await navigationRow(page, "Office").click();
      await expect(viewContent(page, "Office")).toBeVisible();
    }
  });

  test("0031/SC-001: each of the 12 views shows with 1 action from the navigation, 12 of 12 with the keyboard", async ({
    page,
  }) => {
    for (const name of NAVIGATION_ORDER.slice(1)) {
      await navigationRow(page, name).focus();
      await page.keyboard.press("Enter");

      await expect(shownView(page, name)).toBeVisible();
      await expect(viewContent(page, name)).toBeVisible();
      await navigationRow(page, "Office").focus();
      await page.keyboard.press("Enter");
      await expect(viewContent(page, "Office")).toBeVisible();
    }
  });

  test("the navigation lists the 11 views in the fixed order, and the Office view shows at the start", async ({
    page,
  }) => {
    const links = page
      .getByRole("navigation", { name: "Navigation" })
      .getByRole("link");
    const rows = links.filter({ hasNotText: SUPPORT_LABEL });

    await expect(rows).toHaveText(
      NAVIGATION_ORDER.map((name) => new RegExp(`^\\s*${name}\\s*\\d*\\s*$`)),
    );
    await expect(links.last()).toHaveText(SUPPORT_LABEL);
    await expect(shownView(page, "Office")).toBeVisible();
    await expect(agentRegion(page).getByText("Select an agent")).toBeVisible();
  });

  test("activating a view tab shows its view, and the Tasks tab closes to the Office view (US2 scenarios 2 and 4)", async ({
    page,
  }) => {
    await openView(page, "Tasks");
    await openView(page, "Templates");
    const tabs = page.getByRole("list", { name: "Open views" });

    await tabs.getByRole("button", { name: "Tasks", exact: true }).click();
    await expect(shownView(page, "Tasks")).toBeVisible();
    await page.getByRole("button", { name: "Close Tasks" }).click();

    await expect(shownView(page, "Office")).toBeVisible();
    await expect(tabs.getByRole("listitem")).toHaveText([
      /^Office/,
      /^Templates/,
    ]);
  });

  test("the Settings tab of an agent shows 0 idle sleep fields, and the Settings view shows the one (0031/SC-008, PB-3)", async ({
    page,
  }) => {
    await page.getByRole("button", { name: /^Ada,/ }).click();
    await openAgentTab(page, "Settings");

    await expect(
      agentRegion(page)
        .getByRole("tabpanel")
        .getByLabel(/idle sleep/i),
    ).toHaveCount(0);
    await expect(
      agentRegion(page)
        .getByRole("tabpanel")
        .getByText(/idle sleep/i),
    ).toHaveCount(0);

    await openView(page, "Settings");

    await expect(
      page.getByRole("region", { name: "Idle sleep", exact: true }),
    ).toBeVisible();
  });

  for (const tab of ["Terminal", "Details", "Settings"] as const) {
    test(`every region is axe clean with the ${tab} tab of an agent`, async ({
      page,
    }) => {
      await page.getByRole("button", { name: /^Ada,/ }).click();
      await openAgentTab(page, tab);
      await expectNoViolations(page);
    });
  }

  for (const name of NAVIGATION_ORDER) {
    test(`every region is axe clean in the ${name} view with an open agent`, async ({
      page,
    }) => {
      await page.getByRole("button", { name: /^Ada,/ }).click();
      await openAgentTab(page, "Settings");
      await navigationRow(page, name).click();
      await expect(shownView(page, name)).toBeVisible();
      await expectNoViolations(page);
    });
  }
});

test.describe("edge cases", () => {
  test("the office has no agents: the Office view is empty, the Agents row shows 0, and the region has no Next that needs you", async ({
    page,
  }) => {
    await expect(
      page
        .getByRole("group", { name: "Floor 1 · CEO office" })
        .getByText("The office has no agents yet."),
    ).toBeVisible();
    await expect(navigationRow(page, "Organization 0")).toBeVisible();
    await expect(agentRegion(page).getByText("Select an agent")).toBeVisible();
    await expect(
      agentRegion(page).getByRole("button", { name: "Next that needs you" }),
    ).toHaveCount(0);
  });

  test("Needs you has no items: the list says so, the region offers no Next that needs you, and the jump says so", async ({
    page,
  }) => {
    await openWindow(page, { agents: AGENTS });

    await expect(shortList(page)).toHaveText("No agent needs you");
    await expect(
      agentRegion(page).getByRole("button", { name: "Next that needs you" }),
    ).toHaveCount(0);
    await page.keyboard.press(JUMP_KEY);
    await expect(
      page.locator("p.sr-only[aria-live='polite']:not([role='status'])"),
    ).toHaveText("No agent needs you");
  });

  test("Needs you has items and no agent is selected: the region offers Next that needs you", async ({
    page,
  }) => {
    await openWindow(page, {
      agents: AGENTS,
      needsYou: [item("agent-bo", "bell", 5_000)],
    });

    await expect(
      agentRegion(page).getByRole("button", { name: "Next that needs you" }),
    ).toBeVisible();
  });

  test("a view with a tab shows again by its row, and no second tab is added", async ({
    page,
  }) => {
    await openView(page, "Templates");
    await openView(page, "Office");
    await openView(page, "Templates");
    await openView(page, "Templates");

    await expect(shownView(page, "Templates")).toBeVisible();
    await expect(
      page.getByRole("list", { name: "Open views" }).getByRole("listitem"),
    ).toHaveText([/^Office/, /^Templates/]);
  });

  test("two windows keep their own middle view, view tabs, and selected agent", async ({
    context,
  }) => {
    const first = await context.newPage();
    const second = await context.newPage();
    await openWindow(first, { agents: AGENTS });
    await openWindow(second, { agents: AGENTS });

    await openView(first, "Organization");
    await agentTreeRow(first, "Ada").click();
    await openView(first, "Templates");
    await openView(second, "Organization");
    await agentTreeRow(second, "Bo").click();

    await expect(shownView(first, "Templates")).toBeVisible();
    await expect(agentRegion(first).locator("#agent-heading")).toHaveText(
      /Ada/,
    );
    await expect(shownView(second, "Organization")).toBeVisible();
    await expect(agentRegion(second).locator("#agent-heading")).toHaveText(
      /Bo/,
    );
    await expect(
      second.getByRole("list", { name: "Open views" }).getByRole("listitem"),
    ).toHaveText([/^Office/, /^Organization/]);
    await expect(statusBar(first)).toContainText("2 agents");
  });
});

test.describe("0031 rows closed without the real desktop", () => {
  const WIDE_NAME = "W".repeat(200);

  test("FR-005: an agent name wider than the region is cut with an ellipsis, holds the full name, and adds no sideways scroll", async ({
    page,
  }) => {
    await openWindow(page, { agents: [agent("agent-wide", WIDE_NAME)] });
    await page
      .getByRole("button", { name: new RegExp(`^${WIDE_NAME}`) })
      .click();

    const heading = agentRegion(page).locator("#agent-heading");
    await expect(heading).toHaveText(WIDE_NAME);
    await expect(heading).toHaveAttribute("title", WIDE_NAME);
    const fit = await heading.evaluate((node) => ({
      isCutWithEllipsis:
        getComputedStyle(node).textOverflow === "ellipsis" &&
        node.scrollWidth > node.clientWidth,
      pageOverflow:
        document.documentElement.scrollWidth >
        document.documentElement.clientWidth,
    }));
    expect(fit).toEqual({ isCutWithEllipsis: true, pageOverflow: false });
  });

  test("PB-5: a server that did not accept the app shows its own state and no regions", async ({
    page,
  }) => {
    await installMockCore(page, {
      initialState: { status: "not_authorized" },
    });
    await page.goto("/");

    await expect(
      page.getByRole("heading", { name: "The server did not accept this app" }),
    ).toBeVisible();
    await expect(agentRegion(page)).toHaveCount(0);
    await expect(
      page.getByRole("navigation", { name: "Navigation" }),
    ).toHaveCount(0);
  });
});
