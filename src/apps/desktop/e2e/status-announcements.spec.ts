// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import { openView } from "./support/navigation";
import { agent, openWindow } from "./support/window-fixtures";

const CHANGES = 20;
const AGENT_IDS = ["agent-ada", "agent-bo", "agent-cy", "agent-dee"];
const AGENTS = [
  agent("agent-ada", "Ada"),
  agent("agent-bo", "Bo"),
  agent("agent-cy", "Cy"),
  agent("agent-dee", "Dee"),
];

/** Records the text of each node that a polite live region gets. */
async function recordAnnouncements(page: Page): Promise<void> {
  await page.evaluate(() => {
    const spoken: string[] = [];
    (window as unknown as { spoken: string[] }).spoken = spoken;
    new MutationObserver((records) => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          const text = node.textContent ?? "";
          const region = (node as Element).parentElement;
          if (
            region?.getAttribute("aria-live") === "polite" &&
            /^\w+, /.test(text)
          ) {
            spoken.push(text);
          }
        }
      }
    }).observe(document.body, { childList: true, subtree: true });
  });
}

const spokenTexts = (page: Page): Promise<string[]> =>
  page.evaluate(() => (window as unknown as { spoken: string[] }).spoken);

test("20 status changes give 20 announcements with the Office and Agents tabs open", async ({
  page,
}) => {
  await openWindow(page, { agents: AGENTS, projects: [] });
  await openView(page, "Agents");
  await openView(page, "Office");
  await recordAnnouncements(page);

  const expected: string[] = [];
  for (let change = 0; change < CHANGES; change += 1) {
    const index = change % AGENT_IDS.length;
    const isWaiting = Math.floor(change / AGENT_IDS.length) % 2 === 0;
    const status = isWaiting ? "waiting_for_input" : "working";
    expected.push(`${AGENTS[index].name}, ${status.replaceAll("_", " ")}`);
    await page.evaluate(
      ({ agentId, next }) =>
        window.__mockCore.pushEvent({
          type: "agent.status",
          agent_id: agentId,
          status: next,
        }),
      { agentId: AGENT_IDS[index], next: status },
    );
    await expect.poll(() => spokenTexts(page)).toHaveLength(change + 1);
  }

  expect(await spokenTexts(page)).toEqual(expected);
});

test("a status change is announced with the Agents view alone shown", async ({
  page,
}) => {
  await openWindow(page, { agents: AGENTS, projects: [] });
  await openView(page, "Agents");
  await recordAnnouncements(page);

  await page.evaluate(() =>
    window.__mockCore.pushEvent({
      type: "agent.status",
      agent_id: "agent-ada",
      status: "failed",
    }),
  );

  await expect.poll(() => spokenTexts(page)).toEqual(["Ada, failed"]);
});
