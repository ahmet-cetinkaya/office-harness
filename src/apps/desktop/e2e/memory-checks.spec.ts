// SPDX-License-Identifier: AGPL-3.0-or-later

// The daily check, the weekly review, a review by an agent, and the locked
// schedule (0101 US5, US6, FR-008 to FR-010).

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Schedule } from "../src/modules/schedule/models/schedule";
import { chooseOption } from "./support/choice-field";
import {
  installMockMemory,
  type MemoryMockOptions,
} from "./support/mock-memory";
import { openView, shownView } from "./support/navigation";
import {
  agentRegion,
  expectNoViolations,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const SCOPE = { kind: "project", id: SITE.id } as const;
const NARROW_VIEWPORT = { width: 360, height: 800 };
const REVIEW_AGENTS = [
  { agent_id: "agent-bo", name: "Bo", status: "running" },
  { agent_id: "agent-cy", name: "Cy", status: "asleep" },
];

async function openMemory(
  page: Page,
  options: Partial<MemoryMockOptions> = {},
): Promise<void> {
  await installMockMemory(page, {
    memories: [
      { scope: SCOPE, items: [{ item_id: "entry-one", title: "One" }] },
    ],
    reviewAgents: REVIEW_AGENTS,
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
  await expect(checks(page)).toBeVisible();
}

const checks = (page: Page): Locator =>
  agentRegion(page).getByRole("region", { name: "Checks" });
const button = (page: Page, name: string): Locator =>
  checks(page).getByRole("button", { name, exact: true });
const heading = (page: Page): Locator =>
  checks(page).getByRole("heading", { name: "Checks" });

test("a new office has the daily check on and the weekly review off", async ({
  page,
}) => {
  await openMemory(page);

  const daily = checks(page).getByRole("switch", { name: "Daily check" });
  await expect(daily).toBeChecked();
  await expect(checks(page)).toContainText("No check ran yet.");
  await expect(checks(page)).toContainText("Weekly review: Off.");

  await daily.click();
  await expect(checks(page).getByRole("switch")).not.toBeChecked();
  await expect(
    agentRegion(page).getByText("The daily check is off.").first(),
  ).toBeVisible();
});

test("an office without the daily check shows its entries and refuses the switch", async ({
  page,
}) => {
  await openMemory(page, { isWithoutChecks: true });

  await expect(agentRegion(page).getByText("One")).not.toHaveCount(0);
  await expect(checks(page)).toContainText("No check ran yet.");
  await expect(checks(page)).toContainText("Weekly review: Off.");

  await checks(page).getByRole("switch", { name: "Daily check" }).click();
  await expect(checks(page).getByRole("alert")).toContainText(
    "unknown memory request",
  );
  await expect(checks(page).getByRole("switch")).toBeChecked();
});

test("the line of the daily check says what it did not check", async ({
  page,
}) => {
  await openMemory(page, {
    checks: { sources_checked: false, is_near_cap: true },
  });

  await expect(checks(page)).toContainText(
    "The project folder was not found, so the source files were not checked.",
  );
  await expect(checks(page)).toContainText("The memory is nearly full");
});

test("a weekly review is set up, changed, and turned off", async ({ page }) => {
  await openMemory(page);

  await button(page, "Set up weekly review").click();
  const dialog = page.getByRole("dialog", { name: "Weekly review" });
  await expect(dialog.getByRole("button", { name: "Save" })).toBeDisabled();
  await chooseOption(dialog.getByLabel("Agent"), "agent-cy");
  await chooseOption(dialog.getByLabel("Day"), "fri");
  await dialog.getByLabel("Time").fill("25:00");
  await dialog.getByRole("button", { name: "Save" }).click();
  await expect(dialog.getByRole("alert")).toContainText(
    "a time must be hours and minutes",
  );
  await expect(dialog.getByLabel("Time")).toHaveValue("25:00");
  await dialog.getByLabel("Time").fill("14:30");
  await dialog.getByRole("button", { name: "Save" }).click();

  await expect(dialog).toHaveCount(0);
  await expect(checks(page)).toContainText(
    "Weekly review: Cy, every Friday at 14:30.",
  );
  await expect(heading(page)).toBeFocused();

  await button(page, "Change weekly review").click();
  await expect(dialog.getByLabel("Time")).toHaveValue("14:30");
  await page.keyboard.press("Escape");
  await expect(button(page, "Change weekly review")).toBeFocused();

  await button(page, "Turn off weekly review").click();
  await expect(checks(page)).toContainText("Weekly review: Off.");
  await expect(heading(page)).toBeFocused();
});

test("a weekly review that the office switched off says why", async ({
  page,
}) => {
  await openMemory(page, {
    checks: {
      weekly_review: {
        schedule_id: "schedule-review",
        agent_id: "agent-gone",
        agent_name: "Di",
        repeat: { kind: "weekly", days: ["mon"], time: "09:00" },
        is_on: false,
        off_reason: "imported",
      },
    },
  });

  await expect(checks(page)).toContainText(
    "Di, every Monday at 09:00. Switched off by the office: it came in off with an imported office",
  );
  // The agent that is set cannot review now, so the field still names it.
  await button(page, "Change weekly review").click();
  await expect(
    page.getByRole("dialog", { name: "Weekly review" }).getByLabel("Agent"),
  ).toHaveText("Di");
});

test("a weekly review names its agent also when no agent is on offer", async ({
  page,
}) => {
  await openMemory(page, {
    reviewAgents: [],
    checks: {
      weekly_review: {
        schedule_id: "schedule-review",
        agent_id: "agent-gone",
        agent_name: "Di",
        repeat: { kind: "weekly", days: ["mon"], time: "09:00" },
        is_on: true,
        off_reason: null,
      },
    },
  });
  await button(page, "Change weekly review").click();
  await expect(
    page.getByRole("dialog", { name: "Weekly review" }),
  ).toContainText("Agent: Di");
});

test("an agent reviews the memory until the person ends it", async ({
  page,
}) => {
  await openMemory(page);

  await button(page, "Review with an agent").click();
  const dialog = page.getByRole("dialog", { name: "Review with an agent" });
  await expect(dialog).toContainText("The review uses the plan of the agent.");
  await expect(dialog.getByRole("button", { name: "Start" })).toBeDisabled();
  await chooseOption(dialog.getByLabel("Agent"), { label: "Bo (running)" });
  await dialog.getByRole("button", { name: "Start" }).click();

  await expect(dialog).toHaveCount(0);
  await expect(checks(page)).toContainText("Bo reviews this memory since");
  await expect(button(page, "Review with an agent")).toHaveCount(0);

  await button(page, "End review").click();
  await expect(button(page, "Review with an agent")).toBeVisible();
  await expect(heading(page)).toBeFocused();
});

test("without an agent that can read the memory, no review starts", async ({
  page,
}) => {
  await openMemory(page, { reviewAgents: [] });

  await button(page, "Review with an agent").click();
  const dialog = page.getByRole("dialog", { name: "Review with an agent" });
  await expect(dialog).toContainText(
    "No running or asleep agent can read this memory.",
  );
  await expect(dialog.getByRole("button", { name: "Start" })).toBeDisabled();
  await page.keyboard.press("Escape");
  await expect(button(page, "Review with an agent")).toBeFocused();
});

test("a refused start says why and keeps the pick", async ({ page }) => {
  await openMemory(page, { reviewFailure: "the office is on hold" });

  await button(page, "Review with an agent").click();
  const dialog = page.getByRole("dialog", { name: "Review with an agent" });
  await chooseOption(dialog.getByLabel("Agent"), "agent-bo");
  await dialog.getByRole("button", { name: "Start" }).click();

  await expect(dialog.getByRole("alert")).toContainText(
    "the office is on hold",
  );
  await expect(dialog.getByLabel("Agent")).toHaveText("Bo (running)");
});

async function startReview(page: Page): Promise<void> {
  await button(page, "Review with an agent").click();
  const dialog = page.getByRole("dialog", { name: "Review with an agent" });
  await chooseOption(dialog.getByLabel("Agent"), "agent-bo");
  await dialog.getByRole("button", { name: "Start" }).click();
  await expect(button(page, "End review")).toBeVisible();
}

test("the focus stays in the checks when an end is refused or the agent ends the review", async ({
  page,
}) => {
  await openMemory(page, { endFailure: "the disk is full" });
  await startReview(page);

  await button(page, "End review").focus();
  await page.keyboard.press("Enter");
  await expect(checks(page).getByRole("alert")).toContainText(
    "the disk is full",
  );
  await expect(heading(page)).toBeFocused();

  await button(page, "End review").focus();
  await page.evaluate(
    (scope) => window.__mockMemory?.endReviewAsAgent(scope),
    SCOPE,
  );
  await expect(button(page, "Review with an agent")).toBeVisible();
  await expect(heading(page)).toBeFocused();
});

for (const viewport of [null, NARROW_VIEWPORT]) {
  const width = viewport === null ? "a wide" : "a narrow";
  test(`the checks and the review dialog pass the scan in ${width} window`, async ({
    page,
  }) => {
    await openMemory(page);
    if (viewport !== null) await page.setViewportSize(viewport);

    await expectNoViolations(page);
    await button(page, "Review with an agent").click();
    await expect(page.getByRole("dialog").getByLabel("Agent")).toBeVisible();
    await expectNoViolations(page);
  });
}

test("the Schedules view shows the text of a review as fixed", async ({
  page,
}) => {
  const review: Schedule = {
    id: "schedule-review",
    name: "Review of Site",
    text: "Look through the memory and propose changes.",
    target_agent_id: null,
    repeat: { kind: "weekly", days: ["mon"], time: "09:00" },
    on: true,
    next_due: null,
    last_handled_due: null,
    last_missed: null,
    off_reason: null,
    version: 1,
    memory_scope: { ...SCOPE, name: SITE.name },
  };
  await openWindow(page, { projects: [SITE], schedules: [review] });
  await openView(page, "Schedules");
  const view = shownView(page, "Schedules");
  await expect(view).toContainText("the memory of the project Site");

  await view.getByRole("button", { name: "Edit Review of Site" }).click();
  const form = page.getByRole("dialog", { name: "Edit Review of Site" });
  await expect(form).toContainText(review.text);
  await expect(form.getByLabel("Text sent to the target")).toHaveCount(0);
  await expect(form.getByLabel("Target kind")).toHaveCount(0);
  await expect(form.getByLabel("Repeat")).toHaveCount(0);
  await expect(form.getByRole("checkbox")).toHaveCount(1);
  await chooseOption(form.getByLabel("Day"), "wed");
  await expectNoViolations(page);
});
