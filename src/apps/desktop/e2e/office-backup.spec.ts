// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import { installMockCore, type OfficeBackupOptions } from "./support/mock-core";
import { openView } from "./support/navigation";

const SERIOUS_IMPACTS = ["serious", "critical"];
/** A 1280 by 720 window at 200% zoom. */
const ZOOMED = { width: 640, height: 360 };
const SAVED_NAME = "office-backup.json";
const IMPORTED_NAME = "Imported Ada";
const LONG_TEXT = "a-long-folder-name-".repeat(12);

const COUNTS = {
  projects: 1,
  agents: 1,
  teams: 0,
  templates: 0,
  schedules: 1,
  cards: 0,
  tasks: 0,
  task_sessions: 0,
  memory_entries: 12,
};

function importedAgent(): Agent {
  return {
    id: "agent-imported",
    name: IMPORTED_NAME,
    command: "claude",
    working_folder: "/work/office",
    project_id: null,
    machine_id: "machine",
    status: "stopped",
    created_at: 1_700_000_000_000,
    last_line: null,
  };
}

const PREVIEW = {
  counts: {
    teams: 0,
    cards: 0,
    tasks: 0,
    task_sessions: 0,
    memory_entries: 12,
  },
  memory: { pinned_titles: ["Port of the test server"] },
  projects: [{ name: "Site", folder: `/work/${LONG_TEXT}` }],
  agents: Array.from({ length: 12 }, (_, index) => ({
    name: `Agent ${index + 1}`,
    command: "claude",
    working_folder: `/work/${LONG_TEXT}`,
    flags: ["--verbose"],
    env_names: ["API_KEY"],
    startup_prompt: "Read the board first.",
    holds: [],
    worktree_branch: null,
  })),
  schedules: [{ name: "Daily", text: "Report", target: { agent: "Agent 1" } }],
  templates: [],
  settings: [
    { key: "idle_sleep_minutes", value: "10" },
    { key: "agents_manage_schedules", value: "off" },
  ],
  warnings: [],
};

const RESULT = {
  counts: COUNTS,
  placeholders_nameless: 0,
  environment_variables_without_value: [
    { agent: IMPORTED_NAME, names: ["API_KEY"] },
  ],
  schedules_off: [],
  memory: { pinned_titles: ["Port of the test server"] },
  links_not_carried: { cards: [], task_sessions: [], schedules: [] },
  agents_held: [],
  holds_in_force: true,
  secrets_not_carried: true,
  card_data_not_carried: ["comments", "activity", "attachments"],
  left_to_do: ["Start the agents you need."],
};

async function openSettings(
  page: Page,
  officeBackup: OfficeBackupOptions = {},
): Promise<Locator> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {},
    officeBackup: {
      preview: PREVIEW,
      result: RESULT,
      importedAgents: [importedAgent()],
      ...officeBackup,
    },
  });
  await page.goto("/");
  await openView(page, "Settings");
  const section = page.getByRole("region", { name: "Office backup" });
  await expect(section).toBeVisible();
  return section;
}

/** Puts the focus on the button with the keyboard's Enter, as a person would. */
async function pressButton(scope: Locator | Page, name: string): Promise<void> {
  const button = scope.getByRole("button", { name, exact: true });
  await button.focus();
  await expect(button).toBeFocused();
  await button.press("Enter");
}

async function sentKinds(page: Page): Promise<string[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls.map((call) =>
    call.command === "send_request" ? String(call.args.kind) : call.command,
  );
}

function liveRegion(page: Page, text: string | RegExp): Locator {
  return page.locator('[aria-live="polite"]').filter({ hasText: text });
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

async function expectNoSidewaysScroll(dialog: Locator): Promise<void> {
  const overflow = await dialog.evaluate(
    (element) => element.scrollWidth - element.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
  const pageOverflow = await dialog
    .page()
    .evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(pageOverflow).toBeLessThanOrEqual(0);
}

test.describe("office export (SC-010, PB-5)", () => {
  test("runs with the keyboard alone and names the file and the counts", async ({
    page,
  }) => {
    const section = await openSettings(page);
    await pressButton(section, "Export office");

    const notice = page.getByRole("dialog", { name: "Export office" });
    await expect(notice).toContainText("What the file does not hold");
    await expect(notice).toContainText("secrets and their grants");
    await expectNoSeriousViolations(page);
    await pressButton(notice, "Choose file");

    await expect(notice).toBeHidden();
    const status = `The office was exported to ${SAVED_NAME}`;
    await expect(section).toContainText(status);
    await expect(liveRegion(page, status)).toHaveCount(1);
    await expect(
      section.getByRole("button", { name: "Export office" }),
    ).toBeFocused();
    const kinds = await sentKinds(page);
    expect(kinds).toContain("export_office_file");
    expect(kinds).toContain("office.export.done");
  });

  test("a memory that does not fit is told before the write and after it (0100/FR-008)", async ({
    page,
  }) => {
    const leftOut =
      "The memory of projects and teams is not in the file: it is too large for the file.";
    const section = await openSettings(page, {
      prepared: {
        export_id: "export-1",
        size_bytes: 2048,
        notice: { not_held: [], written_as_is: [] },
        counts: COUNTS,
        memory: { left_out: "too_large" },
      },
    });
    await pressButton(section, "Export office");
    const notice = page.getByRole("dialog", { name: "Export office" });
    await expect(notice).toContainText(leftOut);
    await pressButton(notice, "Choose file");
    await expect(section).toContainText(leftOut);
  });

  test("a cancel of the notice sends cancel and writes no file", async ({
    page,
  }) => {
    const section = await openSettings(page);
    await pressButton(section, "Export office");
    await expect(
      page.getByRole("dialog", { name: "Export office" }),
    ).toBeVisible();
    await page.keyboard.press("Escape");

    await expect(section).toContainText("The export was cancelled.");
    await expect.poll(() => sentKinds(page)).toContain("office.export.cancel");
    expect(await sentKinds(page)).not.toContain("export_office_file");
  });
});

test.describe("office import (SC-010, SC-012, PB-5)", () => {
  test("previews, imports, and shows the imported office with the keyboard alone", async ({
    page,
  }) => {
    const section = await openSettings(page);
    await pressButton(section, "Import office");

    const preview = page.getByRole("dialog", { name: "Import preview" });
    const list = preview.getByRole("list", { name: "What the file holds" });
    await expect(list).toBeVisible();
    // The permission switches show first (SC-012).
    const settings = list
      .getByRole("listitem")
      .filter({ hasText: "Settings that change" })
      .getByRole("listitem");
    await expect(settings.first()).toHaveText(
      "Agents may manage schedules: off",
    );
    await expect(
      list.getByRole("heading", { name: "Agents (12)" }),
    ).toBeVisible();
    await expect(liveRegion(page, "The preview is ready.")).toHaveCount(1);
    await expect(list).toContainText("Port of the test server");
    await expect(list).toContainText("12 memory entries");

    // The list takes the focus and scrolls with the keyboard.
    await list.focus();
    await expect(list).toBeFocused();
    await page.keyboard.press("End");
    await expect
      .poll(() => list.evaluate((element) => element.scrollTop))
      .toBeGreaterThan(0);
    await expectNoSeriousViolations(page);

    await pressButton(preview, "Import this office");
    const result = page.getByRole("dialog", { name: "Office imported" });
    await expect(result).toContainText("Start the agents you need.");
    await expect(result).toContainText("12 memory entries");
    await expect(result).toContainText("Port of the test server");
    await expect(result).toContainText(`${IMPORTED_NAME}: API_KEY`);
    await expect(
      result.getByRole("heading", { name: "Card data that did not come" }),
    ).toBeVisible();
    await expect(result).toContainText("comments, activity, and attachments");
    await expect(liveRegion(page, "The office was imported")).toHaveCount(1);
    await pressButton(result.locator("[data-dialog-footer]"), "Close");

    await expect(
      section.getByRole("button", { name: "Import office" }),
    ).toBeFocused();
    // office.replaced reloads the stores, so this window shows the import.
    await openView(page, "Organization");
    await expect(page.getByText(IMPORTED_NAME).first()).toBeVisible();
  });

  test("the open Settings sections read the imported office (D17)", async ({
    page,
  }) => {
    const section = await openSettings(page, {
      importedSettings: { limit_directives_per_agent: "7" },
    });
    const limit = page.getByLabel("Directives sent by one agent");
    await expect(limit).not.toHaveValue("7");

    await pressButton(section, "Import office");
    const preview = page.getByRole("dialog", { name: "Import preview" });
    await pressButton(preview, "Import this office");
    const result = page.getByRole("dialog", { name: "Office imported" });
    await pressButton(result.locator("[data-dialog-footer]"), "Close");

    // A stale form would write the old limit back on Save.
    await expect(limit).toHaveValue("7");
  });

  test("a cancel of the preview sends cancel and imports nothing", async ({
    page,
  }) => {
    const section = await openSettings(page);
    await pressButton(section, "Import office");
    await expect(
      page.getByRole("dialog", { name: "Import preview" }),
    ).toBeVisible();
    await page.keyboard.press("Escape");

    await expect.poll(() => sentKinds(page)).toContain("office.import.cancel");
    expect(await sentKinds(page)).not.toContain("confirm_office_import");
    await expect(
      section.getByRole("button", { name: "Import office" }),
    ).toBeFocused();
  });

  test("a refused file shows its record, field, and reason", async ({
    page,
  }) => {
    const reason = "agents[2], field command: must not be empty";
    const section = await openSettings(page, {
      previewFailure: {
        code: "refused",
        message: reason,
        fields: { record: "agents[2]", field: "command", reason },
      },
    });
    await pressButton(section, "Import office");

    const refused = page.getByRole("dialog", { name: "Import refused" });
    await expect(refused).toContainText("The file was not imported.");
    await expect(refused).toContainText(reason);
    await page.keyboard.press("Escape");
    await expect(
      section.getByRole("button", { name: "Import office" }),
    ).toBeFocused();
  });

  test("an office that is not empty keeps the preview and names the kinds", async ({
    page,
  }) => {
    const reason = "the office is not empty; it already holds: agents";
    const section = await openSettings(page, {
      confirmFailure: {
        code: "refused",
        message: reason,
        fields: { reason: "office_not_empty", kinds: ["agents"] },
      },
    });
    await pressButton(section, "Import office");
    const preview = page.getByRole("dialog", { name: "Import preview" });
    await pressButton(preview, "Import this office");
    await expect(preview.getByRole("alert")).toContainText(reason);
  });

  test("the dialogs reflow at 200% zoom without hiding text", async ({
    page,
  }) => {
    const section = await openSettings(page);
    await page.setViewportSize(ZOOMED);
    await pressButton(section, "Export office");
    const notice = page.getByRole("dialog", { name: "Export office" });
    await expect(notice).toBeVisible();
    await expectNoSidewaysScroll(notice);
    await page.keyboard.press("Escape");

    await pressButton(section, "Import office");
    const preview = page.getByRole("dialog", { name: "Import preview" });
    await expect(preview).toBeVisible();
    await expectNoSidewaysScroll(preview);
    await expect(
      preview.getByRole("button", { name: "Import this office" }),
    ).toBeInViewport();
  });
});
