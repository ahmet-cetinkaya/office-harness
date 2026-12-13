// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import { openFlatWindow } from "./support/building-fixtures";
import { agent } from "./support/window-fixtures";

const AGENTS = [
  agent("agent-ada", "Ada"),
  agent("agent-bo", "Bo", "waiting_for_input"),
  agent("agent-cy", "Cy", "asleep"),
  agent("agent-dee", "Dee", "stopped"),
];

function runningAnimations(page: Page): Promise<number> {
  return page.evaluate(
    () =>
      document
        .getAnimations()
        .filter((animation) => animation.playState === "running").length,
  );
}

test("the characters move while motion is allowed", async ({ page }) => {
  await openFlatWindow(page, { agents: AGENTS, projects: [] });

  await expect.poll(() => runningAnimations(page)).toBeGreaterThan(0);
  await expect(page.locator("body")).not.toHaveClass(/motion-off/);
});

test("reduced motion stops every animation, and the setting is followed live", async ({
  page,
}) => {
  await openFlatWindow(page, { agents: AGENTS, projects: [] });
  await expect.poll(() => runningAnimations(page)).toBeGreaterThan(0);

  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(page.locator("body")).toHaveClass(/motion-off/);
  expect(await runningAnimations(page)).toBe(0);

  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect.poll(() => runningAnimations(page)).toBeGreaterThan(0);
});

test("a setting that turns off with no change event is followed once the window gets focus", async ({
  page,
}) => {
  // Some web views send no change event when "reduce motion" turns off, so
  // the query list here never notifies and only answers when it is asked.
  await page.addInitScript(() => {
    const original = window.matchMedia.bind(window);
    window.matchMedia = (query: string) => {
      const list = original(query);
      list.addEventListener = () => undefined;
      return list;
    };
  });
  await openFlatWindow(page, { agents: AGENTS, projects: [] });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(page.locator("body")).toHaveClass(/motion-off/);

  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect(page.locator("body")).toHaveClass(/motion-off/);
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(page.locator("body")).not.toHaveClass(/motion-off/);
  await expect.poll(() => runningAnimations(page)).toBeGreaterThan(0);
});

test("a floor that scrolled out of view is marked and runs no animation", async ({
  page,
}) => {
  // Under the pin height the CEO floor scrolls away instead of staying pinned.
  await page.setViewportSize({ width: 1280, height: 400 });
  const members = (team: string) =>
    Array.from({ length: 30 }, (_, index) => `${team}-${index}`);
  const names = [...members("old"), ...members("new")];
  const crowd = names.map((id) => agent(`agent-${id}`, id));
  const team = (id: string, createdAt: number, ids: string[]) => ({
    id: `team-${id}`,
    name: id,
    project_id: null,
    created_at: createdAt,
    lead: { id: `agent-${ids[0]}`, role: "lead" as const },
    members: ids.slice(1).map((member) => ({
      id: `agent-${member}`,
      role: "member" as const,
    })),
  });
  await openFlatWindow(page, {
    agents: crowd,
    projects: [],
    hierarchy: {
      ceo: null,
      teams: [team("old", 1, members("old")), team("new", 2, members("new"))],
      unassigned: [],
    },
  });
  const topFloor = page.locator("[data-floor='team-new']");
  const bottomFloor = page.locator("[data-floor='team-old']");

  await bottomFloor.evaluate((floor) => floor.scrollIntoView());

  await expect(topFloor).toHaveAttribute("data-in-view", "false");
  await expect(bottomFloor).toHaveAttribute("data-in-view", "true");
  const runningIn = (floor: Locator) =>
    floor.evaluate(
      (element) =>
        element
          .getAnimations({ subtree: true })
          .filter((animation) => animation.playState === "running").length,
    );
  expect(await runningIn(bottomFloor)).toBeGreaterThan(0);
  expect(await runningIn(topFloor)).toBe(0);
});
