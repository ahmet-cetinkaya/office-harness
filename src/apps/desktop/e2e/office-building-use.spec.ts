// SPDX-License-Identifier: AGPL-3.0-or-later

// 0032 SC-005: the announcements, in the scene. The keys of the scene are in
// office-isometric.spec.ts.

import { expect, test } from "@playwright/test";
import { recordAnnouncements, spokenTexts } from "./support/announcements";
import {
  agentId,
  agentName,
  company,
  deskOf,
  pushStatus,
  STATUS_WORDS,
} from "./support/building-fixtures";
import { openView } from "./support/navigation";
import { openWindow } from "./support/window-fixtures";

const ANNOUNCED_CHANGES = 20;
const ANNOUNCED_AGENTS = 4;
const STATUS_ORDER = Object.keys(STATUS_WORDS);

test("SC-005: 20 status changes give exactly 20 announcements with the Office and Agents tabs open", async ({
  page,
}) => {
  const { agents } = company({ teamSizes: [], looseAgents: 3 });
  await openWindow(page, { agents, projects: [] });
  await openView(page, "Organization");
  await openView(page, "Office");
  await recordAnnouncements(page);

  const expected: string[] = [];
  for (let change = 0; change < ANNOUNCED_CHANGES; change += 1) {
    const index = change % ANNOUNCED_AGENTS;
    const round = Math.floor(change / ANNOUNCED_AGENTS);
    // Round 0 moves each agent from `working` to the next status in the list.
    const status = STATUS_ORDER[(round + 1) % STATUS_ORDER.length];
    expected.push(`${agentName(index)}, ${STATUS_WORDS[status]}`);
    await pushStatus(page, agentId(index), status);
    await expect.poll(() => spokenTexts(page)).toHaveLength(change + 1);
  }

  expect(await spokenTexts(page)).toEqual(expected);
  await page.waitForTimeout(500);
  expect(await spokenTexts(page)).toHaveLength(ANNOUNCED_CHANGES);
});

test("a deleted focused desk moves focus to the next desk and says so once", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [3], looseAgents: 0 });
  await openWindow(page, { agents, projects: [], hierarchy });
  await deskOf(page, agentId(2)).focus();

  await page.evaluate(
    (id) =>
      window.__mockCore.pushEvent({ type: "agent.deleted", agent_id: id }),
    agentId(2),
  );

  await expect(deskOf(page, agentId(2))).toHaveCount(0);
  await expect(deskOf(page, agentId(3))).toBeFocused();
  const announcement = page.locator("[aria-live='polite']", {
    hasText: "is gone",
  });
  await expect(announcement).toHaveText(
    `${agentName(2)} is gone. Focus moved to ${agentName(3)}.`,
  );
  await expect(announcement.locator("span")).toHaveCount(1);
});

test("a deleted focused last desk moves focus to the desk before it", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [3], looseAgents: 0 });
  await openWindow(page, { agents, projects: [], hierarchy });
  await deskOf(page, agentId(3)).focus();

  await page.evaluate(
    (id) =>
      window.__mockCore.pushEvent({ type: "agent.deleted", agent_id: id }),
    agentId(3),
  );

  await expect(deskOf(page, agentId(2))).toBeFocused();
});
