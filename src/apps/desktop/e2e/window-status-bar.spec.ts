// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import { openView, shownView } from "./support/navigation";
import {
  agent,
  ITEM_UPDATE_BUDGET_MS,
  item,
  JUMP_KEY,
  openWindow,
  organizationTree,
  SECOND_MS,
  statusBar,
} from "./support/window-fixtures";

const AGENT_COUNT = 12;
const SAMPLE_COUNT = 20;
const HOLD_KEY = "Control+Shift+H";
const HOLD_EVERY_SAMPLES = 5;
const ITEM_KINDS = ["waiting_for_input", "bell", "failed"] as const;
const STATUSES = ["waiting_for_input", "stopped", "working", "exited"];
const SHORTCUT_HINT_KEYS = ["Ctrl+Shift+J", "Ctrl+Shift+K"];

const AGENTS = Array.from({ length: AGENT_COUNT }, (_, index) =>
  agent(`agent-${index}`, `Agent ${String(index).padStart(2, "0")}`),
);

/** The value after the label in the status bar, as text. */
async function statusValue(page: Page, label: RegExp): Promise<string> {
  const text = (await statusBar(page).innerText()).replaceAll("\n", " ");
  return text.match(label)?.[1] ?? "";
}

async function agentCountOfAgentsView(page: Page): Promise<number> {
  await openView(page, "Organization");
  const tree = organizationTree(page);
  await expect(tree).toBeVisible();
  return tree.locator('[data-row-key^="agent:"]').count();
}

async function itemCountOfNeedsYouView(page: Page): Promise<number> {
  await openView(page, "Needs you");
  const heading = await shownView(page, "Needs you")
    .getByRole("heading", { level: 1 })
    .first()
    .innerText();
  return Number(heading.match(/\((\d+)\)/)?.[1] ?? 0);
}

async function holdStateInSettings(page: Page): Promise<"on" | "off"> {
  await openView(page, "Settings");
  const isHeld = await shownView(page, "Settings")
    .getByText("Office on hold", { exact: true })
    .isVisible();
  return isHeld ? "on" : "off";
}

async function changeOffice(page: Page, sample: number): Promise<void> {
  const target = `agent-${sample % AGENT_COUNT}`;
  await page.evaluate(
    ([agentId, status]) =>
      window.__mockCore.pushEvent({
        type: "agent.status",
        agent_id: agentId,
        status,
      } as never),
    [target, STATUSES[sample % STATUSES.length]],
  );
  if (sample % 4 < 2) {
    await page.evaluate(
      ([agentId, kind]) =>
        window.__mockCore.attention(agentId, kind as never, "5000"),
      [target, ITEM_KINDS[sample % ITEM_KINDS.length]],
    );
  } else if (sample % 4 === 3) {
    await page.keyboard.press(JUMP_KEY);
  }
  if (sample % HOLD_EVERY_SAMPLES === HOLD_EVERY_SAMPLES - 1) {
    await page.keyboard.press(HOLD_KEY);
  }
}

test("0031/SC-005: in 20 samples with All projects chosen while 12 agents change status and items come and go, the status bar equals the Agents, Needs you, and Settings views within 2 seconds, and shows 0 hints for a shortcut that does not exist", async ({
  page,
}) => {
  await openWindow(page, {
    agents: AGENTS,
    needsYou: [item("agent-11", "bell", SECOND_MS)],
  });

  for (let sample = 0; sample < SAMPLE_COUNT; sample += 1) {
    await changeOffice(page, sample);

    const agentCount = await agentCountOfAgentsView(page);
    await expect
      .poll(async () => Number(await statusValue(page, /(\d+) agents?/)), {
        timeout: ITEM_UPDATE_BUDGET_MS,
      })
      .toBe(agentCount);
    const itemCount = await itemCountOfNeedsYouView(page);
    await expect
      .poll(async () => Number(await statusValue(page, /Needs you: (\d+)/)), {
        timeout: ITEM_UPDATE_BUDGET_MS,
      })
      .toBe(itemCount);
    const hold = await holdStateInSettings(page);
    await expect
      .poll(async () => statusValue(page, /Office hold: (on|off)/), {
        timeout: ITEM_UPDATE_BUDGET_MS,
      })
      .toBe(hold);
    const hints = await statusBar(page).locator("kbd").allInnerTexts();
    expect(hints).toEqual(SHORTCUT_HINT_KEYS);
  }
});

test("the status bar names the machine and says the server runs once the office is read", async ({
  page,
}) => {
  await openWindow(page, { agents: AGENTS }, { machineName: "ada-laptop" });

  await expect(statusBar(page)).toContainText("ada-laptop");
  await expect(statusBar(page)).toContainText("Server running");
  await expect(statusBar(page)).not.toContainText("This computer");
});
