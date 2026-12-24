// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type {
  RunRecord,
  Schedule,
} from "../src/modules/schedule/models/schedule";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openView, shownView } from "./support/navigation";
import { chooseOption } from "./support/choice-field";

const SERIOUS_IMPACTS = ["serious", "critical"];
const NARROW_VIEWPORT = { width: 360, height: 740 };
const FOCUS_OUTLINE_WIDTH = "2px";
const HOUR_MS = 3_600_000;
const SCHEDULE_CAP_REFUSAL =
  "the office already has 1 schedules, the schedule cap";

function agent(id: string, name: string): Agent {
  return {
    id,
    name,
    command: "claude",
    working_folder: "/work/repo",
    project_id: null,
    machine_id: "machine",
    status: "idle",
    created_at: 1_700_000_000_000,
    last_line: null,
  } as Agent;
}

function schedule(overrides: Partial<Schedule> = {}): Schedule {
  return {
    id: "schedule-1",
    name: "nightly",
    text: "run the tests",
    target_agent_id: "agent-ana",
    repeat: { kind: "daily", time: "09:00" },
    on: true,
    next_due: Date.now() + 5 * HOUR_MS,
    last_handled_due: null,
    last_missed: null,
    off_reason: null,
    ...overrides,
  };
}

function run(overrides: Partial<RunRecord> = {}): RunRecord {
  return {
    id: 1,
    schedule_id: "schedule-1",
    due: Date.now() - HOUR_MS,
    started: Date.now() - HOUR_MS,
    via: "due",
    result: "submitted",
    reason: null,
    ...overrides,
  };
}

const AGENTS = [agent("agent-ana", "Ana"), agent("agent-bo", "Bo")];
const TEAM_OF_ANA: OfficeSeed = {
  hierarchy: {
    ceo: null,
    teams: [
      {
        id: "team-core",
        name: "Core",
        project_id: null,
        created_at: 1_700_000_000_000,
        lead: { id: "agent-ana", role: "lead" },
        members: [{ id: "agent-bo", role: "member" }],
      },
    ],
    unassigned: [],
  },
};

function tempSchedule(overrides: Partial<Schedule> = {}): Schedule {
  return schedule({
    name: "sweeper",
    target_kind: "new_temp",
    target_agent_id: null,
    parent_agent_id: "agent-ana",
    cli_command: "claude",
    working_folder: "/work/repo",
    own_worktree: true,
    last_temp: null,
    ...overrides,
  });
}

async function openOffice(page: Page, office: OfficeSeed = {}): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: AGENTS, ...office },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await expect(
    page.getByRole("button", { name: "New agent" }).first(),
  ).toBeVisible();
}

async function openSchedules(page: Page) {
  await openView(page, "Schedules");
  const view = shownView(page, "Schedules");
  await expect(view).toBeVisible();
  return view;
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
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

const seeded: OfficeSeed = {
  schedules: [schedule()],
  scheduleRuns: {
    "schedule-1": [
      run({ result: "skipped", reason: "the target was stopped" }),
    ],
  },
};

test.describe("list", () => {
  test("an empty office says no schedules and offers New schedule", async ({
    page,
  }) => {
    await openOffice(page);
    const view = await openSchedules(page);

    await expect(view.getByText("No schedules.")).toBeVisible();
    await expect(
      view.getByRole("button", { name: "New schedule" }),
    ).toBeVisible();
  });

  test("a row shows name, target, repeat, switch as text, next run, and last result", async ({
    page,
  }) => {
    await openOffice(page, seeded);
    const view = await openSchedules(page);
    const row = view.getByRole("article", {
      name: /^nightly, on, next run /,
    });

    await expect(row).toContainText("Ana");
    await expect(row).toContainText("every day at 09:00");
    await expect(row.getByText("on", { exact: true })).toBeVisible();
    await expect(row).toContainText("Skipped, due");
    await expect(row).toHaveAccessibleDescription(
      /"run the tests" to Ana, every day at 09:00\. Last run: Skipped/,
    );
  });

  test("a schedule that the office switched off says why, in text", async ({
    page,
  }) => {
    await openOffice(page, {
      schedules: [
        schedule({ on: false, next_due: null, off_reason: "time_missed" }),
      ],
    });
    const view = await openSchedules(page);
    const row = view.getByRole("article", {
      name: /^nightly, off, next run none/,
    });

    await expect(row).toContainText("Switched off by the office");
    await expect(row).toContainText("time was missed");
  });

  test("the history lists the runs with due time, start, how, result, and reason", async ({
    page,
  }) => {
    await openOffice(page, {
      schedules: [schedule()],
      scheduleRuns: {
        "schedule-1": [
          run({ id: 2, via: "now", result: "refused", reason: "on hold" }),
          run({ id: 1 }),
        ],
      },
    });
    const view = await openSchedules(page);

    await view.getByRole("button", { name: "History of nightly" }).click();
    const history = page.getByRole("dialog", { name: "History of nightly" });

    await expect(history.getByRole("listitem")).toHaveCount(2);
    const newest = history.getByRole("listitem").first();
    await expect(newest).toContainText("Run now");
    await expect(newest).toContainText("Refused");
    await expect(newest).toContainText("on hold");
    await expect(newest).toContainText("Due");
    await expect(newest).toContainText("Started");
    await page.keyboard.press("Escape");
    await expect(history).toHaveCount(0);
  });
});

test.describe("keyboard", () => {
  test("make, switch off, edit, switch on, Run now, cancel and confirm a delete", async ({
    page,
  }) => {
    await openOffice(page);
    const view = await openSchedules(page);

    await view.getByRole("button", { name: "New schedule" }).focus();
    await page.keyboard.press("Enter");
    const form = page.getByRole("dialog", { name: "New schedule" });
    await form.getByLabel("Name", { exact: true }).fill("tidy");
    await form.getByLabel("Text sent to the target").fill("tidy the folder");
    await chooseOption(form.getByLabel("Target", { exact: true }), {
      label: "Bo",
    });
    await form.getByLabel("Time", { exact: true }).fill("07:45");
    await form.getByRole("button", { name: "Save schedule" }).focus();
    await page.keyboard.press("Enter");
    await expect(form).toHaveCount(0);

    const row = view.getByRole("article", { name: /^tidy, on/ });
    await expect(row).toContainText("every day at 07:45");
    const switchButton = row.getByRole("button", { name: "Switch off tidy" });
    await switchButton.focus();
    await expect(switchButton).toHaveCSS("outline-width", FOCUS_OUTLINE_WIDTH);
    await page.keyboard.press("Enter");
    await expect(
      view.getByRole("article", { name: /^tidy, off/ }),
    ).toBeVisible();

    await view.getByRole("button", { name: "Edit tidy" }).focus();
    await page.keyboard.press("Enter");
    const edit = page.getByRole("dialog", { name: "Edit tidy" });
    await expect(edit.getByLabel("Name", { exact: true })).toHaveValue("tidy");
    await edit.getByLabel("Name", { exact: true }).fill("tidy up");
    await edit.getByRole("button", { name: "Save schedule" }).focus();
    await page.keyboard.press("Enter");
    await expect(edit).toHaveCount(0);

    await view.getByRole("button", { name: "Switch on tidy up" }).focus();
    await page.keyboard.press("Enter");
    await expect(
      view.getByRole("article", { name: /^tidy up, on/ }),
    ).toBeVisible();

    await view.getByRole("button", { name: "Run now tidy up" }).focus();
    await page.keyboard.press("Enter");
    await expect
      .poll(async () => (await sentFields(page, "schedule.run_now")).length)
      .toBe(1);

    const remove = view.getByRole("button", { name: "Delete tidy up" });
    await remove.focus();
    await page.keyboard.press("Enter");
    const confirm = page.getByRole("dialog", { name: "Delete tidy up?" });
    await expect(confirm).toContainText("Its history goes");
    await expect(confirm).toContainText("action record");
    await expect(confirm).toContainText("already waiting");
    await expect(confirm.getByRole("button", { name: "Cancel" })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(confirm).toHaveCount(0);
    expect(await sentFields(page, "schedule.delete")).toEqual([]);
    await expect(view.getByRole("article", { name: /^tidy up/ })).toBeVisible();

    await remove.focus();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Shift+Tab");
    await expect(
      confirm.getByRole("button", { name: "Delete schedule" }),
    ).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(view.getByText("No schedules.")).toBeVisible();
  });

  test("Escape closes the form and changes nothing", async ({ page }) => {
    await openOffice(page, seeded);
    const view = await openSchedules(page);

    await view.getByRole("button", { name: "Edit nightly" }).click();
    const form = page.getByRole("dialog", { name: "Edit nightly" });
    await form.getByLabel("Name", { exact: true }).fill("changed");
    await page.keyboard.press("Escape");

    await expect(form).toHaveCount(0);
    await expect(view.getByRole("article", { name: /^nightly/ })).toBeVisible();
    expect(await sentFields(page, "schedule.save")).toEqual([]);
  });
});

test.describe("save refusals", () => {
  test("each failing field shows its rule, from the server", async ({
    page,
  }) => {
    await openOffice(page);
    const view = await openSchedules(page);
    await view.getByRole("button", { name: "New schedule" }).click();
    const form = page.getByRole("dialog", { name: "New schedule" });

    await chooseOption(form.getByLabel("Repeat", { exact: true }), "once");
    await form.getByLabel("Name", { exact: true }).fill("past");
    await form.getByLabel("Text sent to the target").fill("go");
    await form.getByLabel("Date", { exact: true }).fill("2001-01-01");
    await form.getByLabel("Time", { exact: true }).fill("09:00");
    await form.getByRole("button", { name: "Save schedule" }).click();

    const alert = form.getByRole("alert");
    await expect(alert).toContainText(
      "Repeat a once repeat must name a future local time",
    );
    expect(await sentFields(page, "schedule.save")).toHaveLength(1);
  });

  test("a blank name and a bad time are caught before the server, with their rules", async ({
    page,
  }) => {
    await openOffice(page);
    const view = await openSchedules(page);
    await view.getByRole("button", { name: "New schedule" }).click();
    const form = page.getByRole("dialog", { name: "New schedule" });

    await form.getByLabel("Text sent to the target").fill("go");
    await form.getByLabel("Time", { exact: true }).fill("25:99");
    await form.getByRole("button", { name: "Save schedule" }).click();

    const alert = form.getByRole("alert");
    await expect(alert).toContainText("Name must not be blank");
    await expect(alert).toContainText(
      "a time must be hours and minutes, HH:MM",
    );
    await expect(form.getByLabel("Name", { exact: true })).toHaveAttribute(
      "aria-invalid",
      "true",
    );
    expect(await sentFields(page, "schedule.save")).toEqual([]);
  });

  test("a weekly repeat has labelled day checkboxes and needs one", async ({
    page,
  }) => {
    await openOffice(page);
    const view = await openSchedules(page);
    await view.getByRole("button", { name: "New schedule" }).click();
    const form = page.getByRole("dialog", { name: "New schedule" });

    await chooseOption(form.getByLabel("Repeat", { exact: true }), "weekly");
    await form.getByLabel("Name", { exact: true }).fill("weekly");
    await form.getByLabel("Text sent to the target").fill("go");
    await form.getByRole("button", { name: "Save schedule" }).click();
    await expect(form.getByRole("alert")).toContainText(
      "a weekly repeat needs at least one day",
    );

    await form.getByRole("checkbox", { name: "Monday" }).check();
    await form.getByRole("checkbox", { name: "Friday" }).check();
    await form.getByRole("button", { name: "Save schedule" }).click();
    await expect(form).toHaveCount(0);
    await expect(view.getByRole("article", { name: /^weekly/ })).toContainText(
      "every Monday, Friday at 09:00",
    );
  });

  test("the schedule cap refusal shows its text", async ({ page }) => {
    await openOffice(page, {
      schedules: [schedule()],
      limits: { schedule_cap: "1" },
    });
    const view = await openSchedules(page);
    await view.getByRole("button", { name: "New schedule" }).click();
    const form = page.getByRole("dialog", { name: "New schedule" });

    await form.getByLabel("Name", { exact: true }).fill("one more");
    await form.getByLabel("Text sent to the target").fill("go");
    await form.getByRole("button", { name: "Save schedule" }).click();

    await expect(form.getByRole("alert")).toContainText(SCHEDULE_CAP_REFUSAL);
  });

  test("a switch on that the server refuses shows the refusal and keeps the row off", async ({
    page,
  }) => {
    await openOffice(page, {
      schedules: [
        schedule({ on: false, next_due: null, off_reason: "target_deleted" }),
      ],
    });
    const view = await openSchedules(page);

    await view.getByRole("button", { name: "Switch on nightly" }).click();

    await expect(view.getByRole("alert")).toContainText(
      "a switch on is refused",
    );
    await expect(
      view.getByRole("article", { name: /^nightly, off/ }),
    ).toBeVisible();
  });
});

test.describe("events", () => {
  test("a schedule.changed event updates the row and a schedule.removed event drops it", async ({
    page,
  }) => {
    await openOffice(page, seeded);
    const view = await openSchedules(page);

    await page.evaluate(
      (changed) => {
        window.__mockCore.pushEvent({
          type: "schedule.changed",
          schedule: changed,
        });
      },
      schedule({ on: false, next_due: null }),
    );
    await expect(
      view.getByRole("article", { name: /^nightly, off/ }),
    ).toHaveCount(1);
    await expect(view.getByRole("article")).toHaveCount(1);

    await page.evaluate(() => {
      window.__mockCore.pushEvent({
        type: "schedule.removed",
        id: "schedule-1",
      });
    });
    await expect(view.getByText("No schedules.")).toBeVisible();
  });
});

test.describe("notifications", () => {
  test("a schedule row without an agent is plain text and opens the schedules view", async ({
    page,
  }) => {
    await openOffice(page, {
      ...seeded,
      notifications: [
        {
          id: "n-missed",
          agent_id: null,
          agent_name: "2 schedules missed runs",
          event: "schedule",
          detail: null,
          created_at: Date.now(),
          read_at: null,
        },
      ],
    });
    await openView(page, /^Notifications/);
    const list = shownView(page, "Notifications");
    const item = list.getByRole("button", { name: "2 schedules missed runs" });
    await expect(item).toBeVisible();
    await item.click();

    await expect(shownView(page, "Schedules")).toBeVisible();
  });

  test("the schedule that a notification names shows below the header", async ({
    page,
  }) => {
    const names = Array.from({ length: 12 }, (_, index) => `job ${index + 1}`);
    const named = names[5];
    await openOffice(page, {
      agents: AGENTS,
      schedules: names.map((name) => schedule({ id: `id-${name}`, name })),
      notifications: [
        {
          id: "n-missed",
          agent_id: null,
          agent_name: named,
          event: "schedule",
          detail: null,
          created_at: Date.now(),
          read_at: null,
        },
      ],
    });
    await openView(page, /^Notifications/);
    await shownView(page, "Notifications")
      .getByRole("button", { name: named })
      .click();

    const view = shownView(page, "Schedules");
    const header = view.locator("[data-view-header]");
    const row = view.locator(`article[data-name="${named}"]`);
    await expect
      .poll(() =>
        page
          .locator("[data-scroll-area]")
          .evaluate((area) => Math.round(area.scrollTop)),
      )
      .toBeGreaterThan(0);
    const headerBox = (await header.boundingBox())!;
    const headerEnd = headerBox.y + headerBox.height;
    const rowTop = (await row.boundingBox())!.y;
    expect(Math.abs(rowTop - headerEnd)).toBeLessThanOrEqual(1);
  });

  test("a missed-runs row that arrives again with its id is one row", async ({
    page,
  }) => {
    await openOffice(page);
    const push = (text: string) =>
      page.evaluate((agentName) => {
        window.__mockCore.pushEvent({
          type: "notification.created",
          notification: {
            id: "n-missed",
            agent_id: null,
            agent_name: agentName,
            event: "schedule",
            detail: null,
            created_at: Date.now(),
            read_at: null,
          },
        });
      }, text);
    await push("1 schedule missed runs");
    await push("3 schedules missed runs");

    await openView(page, /^Notifications/);
    const list = shownView(page, "Notifications").getByRole("region", {
      name: "Notifications",
    });
    await expect(list.getByRole("listitem")).toHaveCount(1);
    await expect(list).toContainText("3 schedules missed runs");
  });
});

test.describe("limits", () => {
  test("the schedule cap shows its default and refuses 0 and 201", async ({
    page,
  }) => {
    await openOffice(page);
    await openView(page, "Settings");
    const view = page.getByRole("region", { name: "Limits" });
    const cap = view.getByLabel("Schedule cap");
    await expect(cap).toHaveValue("50");

    for (const text of ["0", "201"]) {
      await cap.fill(text);
      await view.getByRole("button", { name: "Save limits" }).click();
      await expect(view.getByRole("alert")).toContainText(
        "schedule_cap is a whole number from 1 to 200",
      );
      await expect(cap).toHaveAttribute("aria-invalid", "true");
    }
    await cap.fill("200");
    await view.getByRole("button", { name: "Save limits" }).click();
    await expect(view.getByText("The limits were saved.")).toBeVisible();
    const saved = await page.evaluate(() => window.__mockCore.settings);
    expect(saved).toContainEqual({ key: "schedule_cap", value: "200" });
  });
});

test.describe("reflow and contrast", () => {
  test("there is no horizontal scroll at 360 px, in the list and in the form", async ({
    page,
  }) => {
    await page.setViewportSize(NARROW_VIEWPORT);
    await openOffice(page, seeded);
    const view = await openSchedules(page);
    const overflow = () =>
      page.evaluate(() => {
        const open = [...document.querySelectorAll("main, view[open]")].pop();
        return {
          page:
            document.documentElement.scrollWidth -
            document.documentElement.clientWidth,
          dialog: (open?.scrollWidth ?? 0) - (open?.clientWidth ?? 0),
        };
      });

    expect((await overflow()).page).toBeLessThanOrEqual(0);
    expect((await overflow()).dialog).toBeLessThanOrEqual(0);
    await view.getByRole("button", { name: "Edit nightly" }).click();
    await chooseOption(page.getByLabel("Repeat", { exact: true }), "weekly");
    expect((await overflow()).page).toBeLessThanOrEqual(0);
    expect((await overflow()).dialog).toBeLessThanOrEqual(0);
  });

  test("an axe scan finds no serious or critical violation in the list, the form, and the history", async ({
    page,
  }) => {
    await openOffice(page, seeded);
    const view = await openSchedules(page);
    await expectNoSeriousViolations(page);

    await view.getByRole("button", { name: "Edit nightly" }).click();
    await expectNoSeriousViolations(page);
    await page.keyboard.press("Escape");

    await view.getByRole("button", { name: "History of nightly" }).click();
    await expectNoSeriousViolations(page);
  });
});

test.describe("new temp target", () => {
  const agentRegion = (page: Page) =>
    page.getByRole("complementary", { name: "Agent" });

  async function openNewForm(page: Page) {
    const view = await openSchedules(page);
    await view.getByRole("button", { name: "New schedule" }).click();
    return { view, form: page.getByRole("dialog", { name: "New schedule" }) };
  }

  test("the keyboard alone makes a new-temp schedule, runs it, and opens its temp", async ({
    page,
  }) => {
    await openOffice(page, TEAM_OF_ANA);
    const view = await openSchedules(page);

    await view.getByRole("button", { name: "New schedule" }).focus();
    await page.keyboard.press("Enter");
    const form = page.getByRole("dialog", { name: "New schedule" });
    await form.getByLabel("Name", { exact: true }).focus();
    await page.keyboard.type("sweeper");
    await page.keyboard.press("Tab");
    await page.keyboard.type("sweep the repository");
    await page.keyboard.press("Tab");
    const kind = form.getByRole("combobox", { name: "Target kind" });
    await expect(kind).toBeFocused();
    await expect(form.getByLabel("Target", { exact: true })).toBeVisible();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await expect(kind).toHaveAttribute("data-value", "new_temp");
    await expect(form.getByLabel("Target", { exact: true })).toHaveCount(0);

    await page.keyboard.press("Tab");
    const parent = form.getByRole("combobox", { name: "Parent" });
    await expect(parent).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(
      page.getByRole("listbox", { name: "Parent" }).getByRole("option"),
    ).toHaveText(["Ana (Core)"]);
    await page.keyboard.press("Escape");
    await expect(parent).toBeFocused();
    await page.keyboard.press("Tab");
    await page.keyboard.type("claude");
    await page.keyboard.press("Tab");
    await page.keyboard.type("/work/repo");
    await page.keyboard.press("Tab");
    await expect(
      form.getByRole("button", { name: "Choose folder for Working folder" }),
    ).toBeFocused();
    await page.keyboard.press("Tab");
    const worktree = form.getByRole("checkbox", { name: "Own worktree" });
    await expect(worktree).toBeFocused();
    await expect(worktree).toBeChecked();
    await page.keyboard.press("Space");
    await expect(worktree).not.toBeChecked();
    await page.keyboard.press("Tab");
    await expect(form.getByLabel("Repeat", { exact: true })).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await expect(form.getByLabel("Hours between runs")).toBeVisible();
    await form.getByRole("button", { name: "Save schedule" }).focus();
    await page.keyboard.press("Enter");
    await expect(form).toHaveCount(0);

    expect(await sentFields(page, "schedule.save")).toEqual([
      {
        name: "sweeper",
        text: "sweep the repository",
        target_kind: "new_temp",
        parent_agent_id: "agent-ana",
        cli_command: "claude",
        working_folder: "/work/repo",
        own_worktree: false,
        repeat: { kind: "every_hours", hours: 6 },
        on: true,
      },
    ]);
    const row = view.getByRole("article", { name: /^sweeper, on/ });
    await expect(row).toContainText("New temp under Ana");

    await row.getByRole("button", { name: "Run now sweeper" }).focus();
    await page.keyboard.press("Enter");
    const open = row.getByRole("button", { name: /^Open sweeper-/ });
    await expect(open).toBeVisible();
    await open.focus();
    await page.keyboard.press("Enter");
    await expect(agentRegion(page)).toContainText(/sweeper-/);
  });

  test("the row opens the finished entry of a temp that ended", async ({
    page,
  }) => {
    await openOffice(page, {
      ...TEAM_OF_ANA,
      schedules: [
        tempSchedule({ last_temp: { id: "agent-gone", name: "Courier" } }),
      ],
      finishedTemps: [
        {
          id: "finished-1",
          agent_id: "agent-gone",
          name: "Courier",
          objective: "sweep",
          creator: "schedule:schedule-1",
          creator_name: "sweeper (schedule, made by the person)",
          creator_label: "sweeper",
          parent_name: "Ana",
          started_at: 1_700_000_000_000,
          ended_at: 1_700_000_600_000,
          reason: "done",
          report: null,
          kept_folder: null,
          kept_branch: null,
          removal_failure: null,
        },
      ],
    });
    const view = await openSchedules(page);
    const row = view.getByRole("article", { name: /^sweeper/ });
    await expect(row).toContainText("Courier");

    const entry = row.getByRole("button", {
      name: "Open finished entry of Courier",
    });
    await entry.focus();
    await page.keyboard.press("Enter");

    const temps = shownView(page, "Temps");
    await expect(temps).toBeVisible();
    await expect(
      temps.getByRole("article", {
        name: "Courier, finished, created by sweeper (schedule, made by the person)",
      }),
    ).toBeVisible();
  });

  test("a last temp with no agent and no finished entry is its name as text", async ({
    page,
  }) => {
    await openOffice(page, {
      ...TEAM_OF_ANA,
      schedules: [
        tempSchedule({ last_temp: { id: "agent-dismissed", name: "Courier" } }),
      ],
    });
    const view = await openSchedules(page);
    const row = view.getByRole("article", { name: /^sweeper/ });
    await expect(row).toContainText("Courier");
    // 0034/FR-008: neither a running temp nor a finished entry, so no control.
    await expect(row.getByRole("button", { name: /Courier/ })).toHaveCount(0);
  });

  test("without a team lead the form says so and Save stays off", async ({
    page,
  }) => {
    await openOffice(page);
    const { form } = await openNewForm(page);

    await chooseOption(
      form.getByLabel("Target kind", { exact: true }),
      "new_temp",
    );

    await expect(
      form.getByText("A new temp needs a team lead as its parent."),
    ).toBeVisible();
    await expect(form.getByLabel("Parent", { exact: true })).toHaveCount(0);
    await expect(
      form.getByRole("button", { name: "Save schedule" }),
    ).toBeDisabled();
    await chooseOption(
      form.getByLabel("Target kind", { exact: true }),
      "agent",
    );
    await expect(
      form.getByRole("button", { name: "Save schedule" }),
    ).toBeEnabled();
  });

  test("each failing field shows its own rule as text", async ({ page }) => {
    await openOffice(page, TEAM_OF_ANA);
    const { form } = await openNewForm(page);
    await chooseOption(
      form.getByLabel("Target kind", { exact: true }),
      "new_temp",
    );
    await form.getByLabel("Name", { exact: true }).fill("sweeper");
    await form.getByLabel("Text sent to the target").fill("go");

    await form.getByRole("button", { name: "Save schedule" }).click();
    const alert = form.getByRole("alert");
    await expect(alert).toContainText("CLI command must not be blank");
    await expect(alert).toContainText("Working folder must not be blank");
    await expect(form.getByLabel("CLI command")).toHaveAttribute(
      "aria-invalid",
      "true",
    );
    expect(await sentFields(page, "schedule.save")).toEqual([]);

    await form.getByLabel("CLI command").fill("rm -rf");
    await form.getByLabel("Working folder").fill("/missing/folder");
    await form.getByRole("button", { name: "Save schedule" }).click();
    await expect(alert).toContainText(
      "CLI command rm is not a CLI program of the office",
    );
    await expect(alert).toContainText(
      "Working folder must be a folder that exists",
    );
    await expect(form.getByLabel("Working folder")).toHaveAttribute(
      "aria-invalid",
      "true",
    );
    expect(await sentFields(page, "schedule.save")).toHaveLength(1);
  });

  test("the history shows the temp of a run and the reason of a skipped or failed run", async ({
    page,
  }) => {
    await openOffice(page, {
      ...TEAM_OF_ANA,
      schedules: [tempSchedule()],
      scheduleRuns: {
        "schedule-1": [
          run({ id: 3, result: "failed", reason: "the folder is gone" }),
          run({ id: 2, result: "skipped", reason: "the parent was stopped" }),
          run({ id: 1, temp: { id: "agent-t1", name: "Courier" } }),
        ],
      },
    });
    const view = await openSchedules(page);
    await view.getByRole("button", { name: "History of sweeper" }).click();
    const items = page
      .getByRole("dialog", { name: "History of sweeper" })
      .getByRole("listitem");

    await expect(items.nth(0)).toContainText("Failed");
    await expect(items.nth(0)).toContainText("the folder is gone");
    await expect(items.nth(1)).toContainText("Skipped");
    await expect(items.nth(1)).toContainText("the parent was stopped");
    await expect(items.nth(2)).toContainText("Courier");
  });

  test("a schedule whose parent was removed says why, in text", async ({
    page,
  }) => {
    await openOffice(page, {
      schedules: [
        tempSchedule({
          on: false,
          next_due: null,
          off_reason: "parent_removed",
          parent_agent_id: "agent-gone",
        }),
      ],
    });
    const view = await openSchedules(page);
    const row = view.getByRole("article", { name: /^sweeper, off/ });

    await expect(row).toContainText("New temp under an agent that is gone");
    await expect(row).toContainText(
      "Switched off by the office: its parent was deleted or removed",
    );
  });

  test("the form has no serious axe violation and no horizontal scroll at 360 px", async ({
    page,
  }) => {
    await page.setViewportSize(NARROW_VIEWPORT);
    await openOffice(page, TEAM_OF_ANA);
    const { form } = await openNewForm(page);
    await chooseOption(
      form.getByLabel("Target kind", { exact: true }),
      "new_temp",
    );

    await expectNoSeriousViolations(page);
    const overflow = await page.evaluate(
      () =>
        document.documentElement.scrollWidth -
        document.documentElement.clientWidth,
    );
    expect(overflow).toBeLessThanOrEqual(0);
    const dialog = await form.evaluate(
      (element) => element.scrollWidth - element.clientWidth,
    );
    expect(dialog).toBeLessThanOrEqual(0);
  });
});
