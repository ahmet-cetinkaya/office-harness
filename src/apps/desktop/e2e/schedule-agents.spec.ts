// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type {
  ChangeRecord,
  Schedule,
} from "../src/modules/schedule/models/schedule";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openView, shownView } from "./support/navigation";

const SERIOUS_IMPACTS = ["serious", "critical"];
const NARROW_VIEWPORT = { width: 360, height: 740 };
const HOUR_MS = 3_600_000;
const SWITCH_NAME = "Agents may manage schedules";
const SWITCH_KEY = "agents_manage_schedules";
const ANA = { kind: "agent", agent_id: "agent-ana", name: "Ana" } as const;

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
    target_agent_id: "agent-bo",
    repeat: { kind: "daily", time: "09:00" },
    on: true,
    next_due: Date.now() + 5 * HOUR_MS,
    last_handled_due: null,
    last_missed: null,
    off_reason: null,
    maker: ANA,
    last_changer: ANA,
    version: 2,
    ...overrides,
  };
}

const CHANGES: ChangeRecord[] = [
  { at: Date.now() - HOUR_MS, changer: ANA, kind: "edited", fields: ["text"] },
  { at: Date.now() - 2 * HOUR_MS, changer: ANA, kind: "made", fields: [] },
];

async function openOffice(page: Page, office: OfficeSeed = {}): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [agent("agent-ana", "Ana"), agent("agent-bo", "Bo")],
      schedules: [schedule()],
      scheduleChanges: { "schedule-1": CHANGES },
      ...office,
    },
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

async function pageOverflow(page: Page): Promise<number> {
  return page.evaluate(
    () =>
      document.documentElement.scrollWidth -
      document.documentElement.clientWidth,
  );
}

test.describe("maker and last changer", () => {
  test("a row names the maker and the last changer as text, in its description too", async ({
    page,
  }) => {
    await openOffice(page, {
      schedules: [schedule({ last_changer: { kind: "office" } })],
    });
    const view = await openSchedules(page);
    const row = view.getByRole("article", { name: /^nightly, on/ });

    await expect(row).toContainText("Made by");
    await expect(row.getByText("Ana", { exact: true }).first()).toBeVisible();
    await expect(row.getByText("the office", { exact: true })).toBeVisible();
    await expect(row).toHaveAccessibleDescription(
      /Made by Ana\. Last changed by the office\./,
    );
  });

  test("a schedule of the person reads as made by the person", async ({
    page,
  }) => {
    await openOffice(page, {
      schedules: [
        schedule({
          maker: { kind: "person" },
          last_changer: { kind: "person" },
        }),
      ],
    });
    const view = await openSchedules(page);

    await expect(view.getByRole("article")).toHaveAccessibleDescription(
      /Made by the person\. Last changed by the person\./,
    );
  });

  test("the history lists each change with who, what, and when", async ({
    page,
  }) => {
    await openOffice(page);
    const view = await openSchedules(page);

    await view.getByRole("button", { name: "History of nightly" }).focus();
    await page.keyboard.press("Enter");
    const dialog = page.getByRole("dialog", { name: "History of nightly" });
    const changes = dialog.getByRole("list", { name: "Changes" });

    await expect(changes.getByRole("listitem")).toHaveCount(2);
    await expect(changes.getByRole("listitem").first()).toContainText(
      "Edited by Ana: text",
    );
    await expect(changes.getByRole("listitem").last()).toContainText(
      "Made by Ana",
    );
    await expectNoSeriousViolations(page);
  });
});

test.describe("off reasons", () => {
  test("an office reason says why, and that only the person switches it on", async ({
    page,
  }) => {
    await openOffice(page, {
      schedules: [
        schedule({ on: false, next_due: null, off_reason: "maker_gone" }),
      ],
    });
    const view = await openSchedules(page);
    const row = view.getByRole("article", { name: /^nightly, off/ });

    await expect(row).toContainText("Switched off by the office");
    await expect(row).toContainText("the agent that made it is gone");
    await expect(row).toContainText("only you can switch it on again");
    await expect(row).toHaveAccessibleDescription(/only you can switch it on/);
  });

  test("the person switches an office-off schedule on by keyboard", async ({
    page,
  }) => {
    await openOffice(page, {
      schedules: [
        schedule({ on: false, next_due: null, off_reason: "agent_switch_off" }),
      ],
    });
    const view = await openSchedules(page);

    await view.getByRole("button", { name: "Switch on nightly" }).focus();
    await page.keyboard.press("Enter");

    const row = view.getByRole("article", { name: /^nightly, on/ });
    await expect(row).toBeVisible();
    await expect(row).not.toContainText("Switched off");
  });

  test("a schedule that the person switched off stays off with its own text", async ({
    page,
  }) => {
    await openOffice(page);
    const view = await openSchedules(page);

    await view.getByRole("button", { name: "Switch off nightly" }).focus();
    await page.keyboard.press("Enter");

    const row = view.getByRole("article", { name: /^nightly, off/ });
    await expect(row).toContainText("Switched off by you");
    await expect(row).toContainText("only you can switch it on again");
  });
});

test.describe("version conflict", () => {
  const changeFromAnotherWindow = (page: Page): Promise<void> =>
    page.evaluate(() =>
      window.__mockCore.changeScheduleElsewhere("schedule-1"),
    );

  test("a save from a stale form is refused with a plain message and keeps the newer schedule", async ({
    page,
  }) => {
    await openOffice(page);
    const view = await openSchedules(page);
    await view.getByRole("button", { name: "Edit nightly" }).focus();
    await page.keyboard.press("Enter");
    const form = page.getByRole("dialog", { name: "Edit nightly" });
    await form.getByLabel("Text sent to the target").fill("changed text");

    await changeFromAnotherWindow(page);
    await form.getByRole("button", { name: "Save schedule" }).focus();
    await page.keyboard.press("Enter");

    await expect(form.getByRole("alert")).toContainText(
      "This schedule changed since this window read it. Nothing was saved.",
    );
    await page.keyboard.press("Escape");
    await expect(form).toHaveCount(0);
    const row = view.getByRole("article", { name: /^nightly, on/ });
    await expect(row).toContainText("edited in another window");
    await expect(row).not.toContainText("changed text");
  });

  test("the edit sends the version that its form was opened on", async ({
    page,
  }) => {
    await openOffice(page);
    const view = await openSchedules(page);
    await view.getByRole("button", { name: "Edit nightly" }).click();
    const form = page.getByRole("dialog", { name: "Edit nightly" });
    await form.getByLabel("Text sent to the target").fill("run it twice");
    await form.getByRole("button", { name: "Save schedule" }).click();
    await expect(form).toHaveCount(0);

    const calls = await page.evaluate(() => window.__mockCore.calls);
    const saved = calls.find(
      (call) =>
        call.command === "send_request" && call.args.kind === "schedule.save",
    );
    expect(
      (saved?.args.fields as Record<string, unknown>).expected_version,
    ).toBe(2);
  });
});

test.describe("safety settings", () => {
  async function openSafety(page: Page) {
    await openOffice(page);
    await openView(page, "Settings");
    return page.getByRole("region", { name: "Schedules made by agents" });
  }

  test("the switch is on by default, reachable by keyboard, and stores off with a line that says so", async ({
    page,
  }) => {
    const section = await openSafety(page);
    const toggle = section.getByRole("switch", { name: SWITCH_NAME });

    await toggle.focus();
    await expect(toggle).toBeChecked();
    await expect(section).toContainText("On: agents may manage schedules.");
    await expectNoSeriousViolations(page);

    await page.keyboard.press("Space");
    await expect(section).toContainText("Off: agents cannot manage schedules.");
    await section
      .getByRole("button", { name: "Save schedule setting" })
      .focus();
    await page.keyboard.press("Enter");

    await expect(
      section.getByText("The schedule setting was saved."),
    ).toBeVisible();
    const settings = await page.evaluate(() => window.__mockCore.settings);
    expect(settings.filter((item) => item.key === SWITCH_KEY)).toEqual([
      { key: SWITCH_KEY, value: "off" },
    ]);
  });

  test("the two limit rows are labelled, show their defaults, and save", async ({
    page,
  }) => {
    await openSafety(page);
    const limits = page.getByRole("region", { name: "Limits" });
    const changes = limits.getByLabel("Schedule changes by one agent");
    const kept = limits.getByLabel("Schedules kept by one agent");

    await expect(changes).toHaveValue("10");
    await expect(kept).toHaveValue("10");
    await expect(limits).toContainText("A whole number from 1 to 50.");

    await kept.fill("51");
    await limits.getByRole("button", { name: "Save limits" }).click();
    await expect(limits.getByRole("alert")).toContainText(
      "limit_schedules_per_agent is a whole number from 1 to 50",
    );

    await kept.fill("4");
    await changes.fill("6");
    await limits.getByRole("button", { name: "Save limits" }).click();
    await expect(limits.getByText("The limits were saved.")).toBeVisible();
    const settings = await page.evaluate(() => window.__mockCore.settings);
    expect(settings).toContainEqual({
      key: "limit_schedules_per_agent",
      value: "4",
    });
    expect(settings).toContainEqual({
      key: "limit_schedule_changes_per_agent",
      value: "6",
    });
  });
});

test.describe("reflow and contrast", () => {
  test("the list, the history, and the safety view do not scroll sideways at 360 px and pass axe", async ({
    page,
  }) => {
    await page.setViewportSize(NARROW_VIEWPORT);
    await openOffice(page, {
      schedules: [
        schedule({ on: false, next_due: null, off_reason: "out_of_subtree" }),
      ],
    });
    const view = await openSchedules(page);
    expect(await pageOverflow(page)).toBeLessThanOrEqual(0);
    await expectNoSeriousViolations(page);

    await view.getByRole("button", { name: "History of nightly" }).click();
    expect(await pageOverflow(page)).toBeLessThanOrEqual(0);
    await expectNoSeriousViolations(page);
    await page.keyboard.press("Escape");

    await openView(page, "Settings");
    await expect(page.getByRole("switch", { name: SWITCH_NAME })).toBeVisible();
    expect(await pageOverflow(page)).toBeLessThanOrEqual(0);
    await expectNoSeriousViolations(page);
  });
});
