// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import {
  installMockCore,
  type MockCoreOptions,
  type OfficeSeed,
} from "./support/mock-core";
import { openView } from "./support/navigation";
import { expectNoViolations } from "./support/window-fixtures";
import { chooseOption } from "./support/choice-field";

const AGENT_ID = "11111111-2222-4333-8444-555555555555";
const RENDERED_ROWS = ".xterm-rows";
const CURSOR = ".xterm-rows .xterm-cursor";

function runningAgent(): Agent {
  return {
    id: AGENT_ID,
    name: "Ada",
    command: "claude",
    working_folder: "/work/ada",
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 1_700_000_000_000,
    last_line: null,
  };
}

async function openTerminal(
  page: Page,
  office: OfficeSeed = {},
  mockOptions: Partial<MockCoreOptions> = {},
): Promise<void> {
  await installMockCore(page, {
    ...mockOptions,
    initialState: { status: "connected" },
    office: {
      agents: [runningAgent()],
      snapshots: { [AGENT_ID]: "saved output" },
      ...office,
    },
  });
  await page.goto("/");
  await openView(page, "Agents");
  await page.getByRole("button", { name: "Ada, working" }).click();
  await page.locator(".xterm").scrollIntoViewIfNeeded();
  await expect(page.locator(RENDERED_ROWS)).toContainText("saved output");
  await expect(terminalInput(page)).toBeFocused();
}

const terminalInput = (page: Page): Locator =>
  page.getByLabel("Terminal of Ada", { exact: true });

const terminalSection = (page: Page): Locator =>
  page.getByRole("region", { name: "Terminal appearance" });

async function sentInputs(page: Page): Promise<string> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "terminal.input",
    )
    .map((call) => {
      const fields = (call.args.fields ?? {}) as Record<string, unknown>;
      return Buffer.from(String(fields.data), "base64").toString();
    })
    .join("");
}

async function savedAppearances(page: Page): Promise<unknown[]> {
  const settings = await page.evaluate(() => window.__mockCore.settings);
  return settings
    .filter((setting) => setting.key === "terminal_appearance")
    .map((setting) => setting.value);
}

const clipboardText = (page: Page): Promise<string> =>
  page.evaluate(() => window.__mockCore.readClipboard());

async function rowsStyle(page: Page) {
  return page.locator(RENDERED_ROWS).evaluate((rows) => {
    const style = getComputedStyle(rows);
    return { fontSize: style.fontSize, fontFamily: style.fontFamily };
  });
}

test("a saved appearance applies to the open terminal at once and a reset returns the defaults (0038/SC-002)", async ({
  page,
}) => {
  await openTerminal(page);
  expect((await rowsStyle(page)).fontSize).toBe("12px");
  const rowHeight = () =>
    page
      .locator(`${RENDERED_ROWS} > div`)
      .first()
      .evaluate((row) => row.getBoundingClientRect().height);
  const defaultRowHeight = await rowHeight();

  await openView(page, "Settings");
  const section = terminalSection(page);
  await section.getByLabel("Font family").fill("Courier New");
  await section.getByLabel("Text size in pixels").fill("16");
  await section.getByLabel("Line height").fill("1");
  await chooseOption(section.getByLabel("Cursor shape"), "bar");
  await section.getByRole("button", { name: "Save" }).click();

  await expect(section.getByRole("status")).toHaveText(
    "The terminal appearance was saved.",
  );
  expect(await savedAppearances(page)).toEqual([
    '{"font_family":"Courier New","font_size":16,"line_height":1,"cursor_style":"bar"}',
  ]);
  await expect.poll(async () => (await rowsStyle(page)).fontSize).toBe("16px");
  expect((await rowsStyle(page)).fontFamily).toContain("Courier New");
  // 16px on a 1.0 line is shorter than 12px on a 1.5 line.
  expect(await rowHeight()).toBeLessThan(defaultRowHeight);
  await terminalInput(page).focus();
  await expect(page.locator(CURSOR)).toHaveClass(/xterm-cursor-bar/);

  await openView(page, "Settings");
  await section.getByRole("button", { name: "Reset to defaults" }).click();

  await expect(section.getByLabel("Text size in pixels")).toHaveValue("12");
  expect((await savedAppearances(page)).at(-1)).toBe("");
  await expect.poll(async () => (await rowsStyle(page)).fontSize).toBe("12px");
});

test("a stored appearance applies when a terminal opens", async ({ page }) => {
  await openTerminal(page, {
    terminalAppearance: '{"font_size": 20, "cursor_style": "underline"}',
  });

  await expect.poll(async () => (await rowsStyle(page)).fontSize).toBe("20px");
  await expect(page.locator(CURSOR)).toHaveClass(/xterm-cursor-underline/);
});

test("an out-of-range text size is refused before the server and stores nothing", async ({
  page,
}) => {
  await openTerminal(page);
  await openView(page, "Settings");
  const section = terminalSection(page);

  await section.getByLabel("Text size in pixels").fill("40");
  await section.getByRole("button", { name: "Save" }).click();

  await expect(section).toContainText(
    "The text size must be a whole number from 8 to 32.",
  );
  expect(await savedAppearances(page)).toEqual([]);
});

test("Ctrl+Backspace deletes the word before the cursor with ^W (0038/SC-004)", async ({
  page,
}) => {
  await openTerminal(page);

  await page.keyboard.press("Control+Backspace");
  await page.keyboard.press("Control+Delete");

  await expect.poll(() => sentInputs(page)).toBe("\x17\x1bd");
});

test("selection keys select, copy puts the text on the clipboard, and the agent gets none of them (0038/SC-003)", async ({
  page,
}) => {
  await openTerminal(page);

  await page.keyboard.press("Control+Shift+ArrowLeft");
  await page.keyboard.press("Control+Shift+C");
  await expect.poll(() => clipboardText(page)).toBe("output");

  await page.keyboard.press("Shift+ArrowLeft");
  await page.keyboard.press("Control+Shift+C");
  await expect.poll(() => clipboardText(page)).toBe(" output");

  await page.keyboard.press("Shift+Home");
  await page.keyboard.press("Control+Shift+C");
  await expect.poll(() => clipboardText(page)).toBe("saved output");

  expect(await sentInputs(page)).toBe("");
});

test("select all selects the output, and paste sends the clipboard text as typed input (0038/SC-003)", async ({
  page,
}) => {
  await openTerminal(page);

  await page.keyboard.press("Control+Shift+A");
  await page.keyboard.press("Control+Shift+C");
  await expect.poll(() => clipboardText(page)).toContain("saved output");

  await page.evaluate(() => window.__mockCore.writeClipboard("pasted text"));
  await page.keyboard.press("Control+Shift+V");

  await expect.poll(() => sentInputs(page)).toBe("pasted text");
});

test("a refused clipboard shows the problem and sends nothing (0038 edge case)", async ({
  page,
}) => {
  await openTerminal(page, {}, { clipboardRefused: true });

  await page.keyboard.press("Control+Shift+A");
  await page.keyboard.press("Control+Shift+C");
  await expect(
    page.getByText("The clipboard could not be used.", { exact: false }),
  ).toBeVisible();

  await page.keyboard.press("Control+Shift+V");
  expect(await sentInputs(page)).toBe("");
});

test("the Terminal appearance section has no serious accessibility violation (0038/SC-005)", async ({
  page,
}) => {
  await openTerminal(page);
  await openView(page, "Settings");
  await expect(terminalSection(page).getByLabel("Font family")).toBeVisible();

  await expectNoViolations(page);
});
