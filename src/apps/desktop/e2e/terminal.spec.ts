// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import {
  agentTreeRow,
  agentTreeRowWithStatus,
} from "./support/window-fixtures";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openView } from "./support/navigation";

const AGENT_ID = "11111111-2222-4333-8444-555555555555";
const KIND_OUTPUT = 2;
const KIND_DROPPED = 3;
const SCREEN = ".xterm-accessibility-tree";
const RENDERED_ROWS = ".xterm-rows";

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
): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [runningAgent()],
      snapshots: { [AGENT_ID]: "saved output" },
      ...office,
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRowWithStatus(page, "Ada", "working").click();
  // The details have one more action button (0016), which can put the
  // terminal below the fold, where xterm pauses its rendering.
  await page.locator(".xterm").scrollIntoViewIfNeeded();
}

async function terminalRequests(page: Page) {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter((call) => call.command === "send_request")
    .map((call) => ({
      kind: String(call.args.kind),
      fields: (call.args.fields ?? {}) as Record<string, unknown>,
    }))
    .filter((request) => request.kind.startsWith("terminal."));
}

async function sentInputs(page: Page): Promise<string[]> {
  const inputs = (await terminalRequests(page)).filter(
    (request) => request.kind === "terminal.input",
  );
  return inputs.map((request) =>
    Buffer.from(String(request.fields.data), "base64").toString(),
  );
}

test("attaching shows the saved output, then live output", async ({ page }) => {
  await openTerminal(page);

  await expect(page.locator(SCREEN)).toContainText("saved output");
  await expect(page.locator(RENDERED_ROWS)).toContainText("saved output");
  const attach = (await terminalRequests(page)).find(
    (request) => request.kind === "terminal.attach",
  );
  expect(attach?.fields.agent_id).toBe(AGENT_ID);
  expect(attach?.fields.cols).toBeGreaterThan(0);

  await page.evaluate(
    ([kind, id]) =>
      window.__mockCore.pushTerminalFrame(
        kind as number,
        id as string,
        "\r\nlive line",
      ),
    [KIND_OUTPUT, AGENT_ID],
  );

  await expect(page.locator(SCREEN)).toContainText("live line");
});

test("typing goes out as terminal.input", async ({ page }) => {
  await openTerminal(page);
  await expect(
    page.getByLabel("Terminal of Ada", { exact: true }),
  ).toBeFocused();

  await page.keyboard.type("hi");
  await page.keyboard.press("Enter");

  // One request is in flight at a time, so fast typing may share a request.
  await expect.poll(async () => (await sentInputs(page)).join("")).toBe("hi\r");
});

test("the focus shortcut leaves the terminal and is the only key held back", async ({
  page,
}) => {
  await openTerminal(page);
  const input = page.getByLabel("Terminal of Ada", { exact: true });
  await expect(input).toBeFocused();
  await expect(page.getByText("Alt+0")).toBeVisible();

  await page.keyboard.press("Alt+0");

  await expect(input).not.toBeFocused();
  await expect(agentTreeRow(page, "Ada")).toBeFocused();
  const sent = (await terminalRequests(page)).filter(
    (request) => request.kind === "terminal.input",
  );
  expect(sent).toEqual([]);
});

test("Shift+Tab goes to the agent and keeps focus in the terminal", async ({
  page,
}) => {
  await openTerminal(page);
  const input = page.getByLabel("Terminal of Ada", { exact: true });
  await expect(input).toBeFocused();

  await page.keyboard.press("Shift+Tab");

  await expect
    .poll(async () => (await sentInputs(page)).join(""))
    .toBe("\u001b[Z");
  await expect(input).toBeFocused();
});

test("queries in live output get no reply from the view", async ({ page }) => {
  await openTerminal(page);
  await expect(page.locator(RENDERED_ROWS)).toContainText("saved output");

  await page.evaluate(
    ([kind, id]) =>
      window.__mockCore.pushTerminalFrame(
        kind as number,
        id as string,
        "\r\nquery\u001b[c\u001b[6n",
      ),
    [KIND_OUTPUT, AGENT_ID],
  );
  await expect(page.locator(RENDERED_ROWS)).toContainText("query");
  await page.keyboard.type("x");

  // Requests keep their order, so a reply to a query would come before "x".
  await expect.poll(() => sentInputs(page)).toEqual(["x"]);
});

test("a stopped agent shows its last output and takes no input", async ({
  page,
}) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [{ ...runningAgent(), status: "stopped" }],
      snapshots: { [AGENT_ID]: "saved output" },
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRowWithStatus(page, "Ada", "stopped").click();
  // As in openTerminal: below the fold xterm pauses its rendering, and the
  // rows stay blank on a short viewport.
  await page.locator(".xterm").scrollIntoViewIfNeeded();

  await expect(page.locator(RENDERED_ROWS)).toContainText("saved output");
  await page.getByLabel("Terminal of Ada", { exact: true }).press("x");
  expect(await sentInputs(page)).toEqual([]);
});

test("a stopped agent that never ran says so instead of a terminal problem", async ({
  page,
}) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [{ ...runningAgent(), status: "stopped" }],
      neverRunAgentIds: [AGENT_ID],
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRowWithStatus(page, "Ada", "stopped").click();

  await expect(
    page.getByText("The agent has not run yet. Start it to see its terminal."),
  ).toBeVisible();
  await expect(page.getByText("The terminal has a problem.")).toHaveCount(0);
});

test("an agent whose first start failed says so with the reason and offers a start", async ({
  page,
}) => {
  const reason = 'the program "ghost" was not found';
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [{ ...runningAgent(), status: "failed" }],
      neverRunAgentIds: [AGENT_ID],
      actions: [
        {
          id: 1,
          actor: "user",
          agent_id: AGENT_ID,
          action: "start",
          result: reason,
          at: 1,
          detail: null,
        },
      ],
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRowWithStatus(page, "Ada", "failed").click();

  await expect(
    page.getByText(`The last start failed: ${reason}`),
  ).toBeVisible();
  await expect(page.getByText("The agent has not run yet.")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Start agent" })).toBeVisible();
});

test("the terminal of an agent that never ran has a Start button that starts it", async ({
  page,
}) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [{ ...runningAgent(), status: "stopped" }],
      neverRunAgentIds: [AGENT_ID],
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRowWithStatus(page, "Ada", "stopped").click();

  await page.getByRole("button", { name: "Start agent" }).click();

  await expect
    .poll(async () =>
      (await page.evaluate(() => window.__mockCore.calls))
        .filter((call) => call.command === "send_request")
        .map((call) => String(call.args.kind)),
    )
    .toContain("agent.start");
});

test("a resize keeps the last output of a stopped agent without a problem", async ({
  page,
}) => {
  await page.setViewportSize(TALL_WINDOW);
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [{ ...runningAgent(), status: "stopped" }],
      snapshots: { [AGENT_ID]: "saved output" },
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRowWithStatus(page, "Ada", "stopped").click();
  await page.locator(".xterm").scrollIntoViewIfNeeded();
  await expect(page.locator(RENDERED_ROWS)).toContainText("saved output");
  const rowsBefore = await page.locator(`${RENDERED_ROWS} > div`).count();

  await page.setViewportSize(MEDIUM_WINDOW);

  // The terminal refits to the shorter window before the checks below.
  await expect
    .poll(() => page.locator(`${RENDERED_ROWS} > div`).count())
    .toBeLessThan(rowsBefore);
  await expect(
    page.getByText(
      "The agent is stopped. The terminal shows the output of its last session.",
    ),
  ).toBeVisible();
  await expect(page.getByText("The agent has not run yet.")).toHaveCount(0);
  await expect(page.getByText("The terminal has a problem.")).toHaveCount(0);
});

test("Tab moves past the terminal of a stopped agent", async ({ page }) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [{ ...runningAgent(), status: "stopped" }],
      snapshots: { [AGENT_ID]: "saved output" },
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRowWithStatus(page, "Ada", "stopped").click();
  const input = page.getByLabel("Terminal of Ada", { exact: true });
  await input.focus();

  await page.keyboard.press("Tab");

  await expect(input).not.toBeFocused();
});

test("a configured shortcut replaces the default", async ({ page }) => {
  await openTerminal(page, { focusShortcut: "Ctrl+Shift+K" });
  const input = page.getByLabel("Terminal of Ada", { exact: true });
  await expect(input).toBeFocused();
  await expect(page.getByText("Ctrl+Shift+K")).toBeVisible();

  await page.keyboard.press("Control+Shift+K");

  await expect(input).not.toBeFocused();
});

test("dropped output is announced in text", async ({ page }) => {
  await openTerminal(page);
  await expect(page.locator(SCREEN)).toContainText("saved output");

  await page.evaluate(
    ([kind, id]) =>
      window.__mockCore.pushTerminalFrame(kind as number, id as string, ""),
    [KIND_DROPPED, AGENT_ID],
  );

  await expect(page.getByText("Some output was dropped.")).toBeVisible();
});

test("a renamed agent updates the terminal label", async ({ page }) => {
  await openTerminal(page);
  await expect(
    page.getByLabel("Terminal of Ada", { exact: true }),
  ).toBeFocused();

  await page.evaluate(
    (agent) => window.__mockCore.pushEvent({ type: "agent.changed", agent }),
    { ...runningAgent(), name: "Grace" },
  );

  await expect(
    page.getByLabel("Terminal of Grace", { exact: true }),
  ).toHaveCount(1);
});

test("a deleted agent closes the terminal with a message", async ({ page }) => {
  await openTerminal(page);
  await expect(page.locator(SCREEN)).toContainText("saved output");

  await page.evaluate(
    (id) =>
      window.__mockCore.pushEvent({ type: "agent.deleted", agent_id: id }),
    AGENT_ID,
  );

  await expect(page.getByText("The agent was deleted.")).toBeVisible();
  await expect(
    page.getByRole("group", { name: /^Live terminal of / }),
  ).toHaveCount(0);
  await expect
    .poll(async () =>
      (await terminalRequests(page)).some(
        (request) => request.kind === "terminal.detach",
      ),
    )
    .toBe(true);
});

const ONE_COLUMN_HEIGHT = 600;
const ONE_COLUMN_WIDTH = 900;
/** More than the pause after which the terminal fits its rows to the window. */
const REFIT_MS = 250;

const rowCount = (page: Page): Promise<number> =>
  page.locator(`${RENDERED_ROWS} > div`).count();

async function lastSentRows(page: Page): Promise<number> {
  const sizes = (await terminalRequests(page)).filter(({ kind }) =>
    ["terminal.attach", "terminal.resize"].includes(kind),
  );
  return Number(sizes.at(-1)?.fields.rows);
}

/** How far the last row of the terminal ends above what hides it: the edge of
 * the terminal or the status bar of the window. Negative when it is cut. */
function roomBelowLastRow(page: Page): Promise<number> {
  return page.evaluate((rows) => {
    const bottomOf = (selector: string) =>
      document.querySelector(selector)!.getBoundingClientRect().bottom;
    const edge = Math.min(
      bottomOf("[aria-label^='Live terminal of']"),
      document
        .querySelector("footer[data-region='status']")!
        .getBoundingClientRect().top,
    );
    return Math.round(edge - bottomOf(`${rows} > div:last-child`));
  }, RENDERED_ROWS);
}

test("a window that gets lower and goes to one column keeps the input line in view, and one that grows gives the rows back", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 720 });
  await openTerminal(page);
  await expect.poll(() => lastSentRows(page)).toBeGreaterThan(0);
  const rowsBefore = await rowCount(page);

  await page.setViewportSize({
    width: ONE_COLUMN_WIDTH,
    height: ONE_COLUMN_HEIGHT,
  });
  await expect.poll(() => rowCount(page)).toBeLessThan(rowsBefore);
  expect(await roomBelowLastRow(page)).toBeGreaterThanOrEqual(0);
  const rowsWhenLow = await rowCount(page);
  await expect.poll(() => lastSentRows(page)).toBe(rowsWhenLow);

  await page.setViewportSize({ width: ONE_COLUMN_WIDTH, height: 1000 });
  await expect.poll(() => rowCount(page)).toBeGreaterThan(rowsBefore);
  expect(await roomBelowLastRow(page)).toBeGreaterThanOrEqual(0);
  const rowsWhenHigh = await rowCount(page);
  await expect.poll(() => lastSentRows(page)).toBe(rowsWhenHigh);

  await page.setViewportSize({ width: 1100, height: 720 });
  await expect.poll(() => rowCount(page)).toBe(rowsBefore);
  await expect.poll(() => lastSentRows(page)).toBe(rowsBefore);
});

for (const { layout, width, height } of [
  { layout: "one column", width: ONE_COLUMN_WIDTH, height: ONE_COLUMN_HEIGHT },
  { layout: "two columns", width: 1100, height: 720 },
]) {
  test(`no height of the window cuts the last row of the terminal, ${layout}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height });
    await openTerminal(page);

    // The heights of more than one row, so each rest of a row comes once.
    for (let taller = 0; taller <= 24; taller += 4) {
      await page.setViewportSize({ width, height: height + taller });
      // The terminal waits for the end of the size change before it fits, so
      // an earlier look would see the rows of the size before.
      await page.waitForTimeout(REFIT_MS);
      expect(
        await roomBelowLastRow(page),
        `${taller} px taller`,
      ).toBeGreaterThanOrEqual(0);
    }
  });
}

const MEDIUM_WINDOW = { width: 960, height: 600 };
const TALL_WINDOW = { width: 1280, height: 1100 };

test("a shorter window with a terminal open refits the terminal and does not scroll sideways or clip the line", async ({
  page,
}) => {
  await page.setViewportSize(TALL_WINDOW);
  await openTerminal(page);
  await expect(page.locator(SCREEN)).toContainText("saved output");
  const attach = (await terminalRequests(page)).find(
    (request) => request.kind === "terminal.attach",
  );

  await page.setViewportSize(MEDIUM_WINDOW);

  await expect
    .poll(() =>
      page.evaluate(
        () =>
          document.documentElement.scrollWidth <=
          document.documentElement.clientWidth,
      ),
    )
    .toBe(true);
  // The last control of the one-row agent header must not be clipped.
  const holdRight = await page
    .getByRole("button", { name: "Hold agent" })
    .evaluate((element) => element.getBoundingClientRect().right);
  expect(holdRight).toBeLessThanOrEqual(MEDIUM_WINDOW.width);
  const hostRight = await page
    .getByRole("group", { name: "Live terminal of Ada" })
    .evaluate((element) => element.getBoundingClientRect().right);
  expect(hostRight).toBeLessThanOrEqual(MEDIUM_WINDOW.width);
  // The terminal fills the region height, so a shorter window makes it refit
  // and tell the PTY.
  await expect
    .poll(async () => {
      const resize = (await terminalRequests(page))
        .filter((request) => request.kind === "terminal.resize")
        .at(-1);
      return Number(resize?.fields.rows ?? Infinity);
    })
    .toBeLessThan(Number(attach?.fields.rows));
});
