// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import { agent, openWindow } from "./support/window-fixtures";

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

test("reduced motion stops every animation, and the setting is followed live", async ({
  page,
}) => {
  await openWindow(page, { agents: AGENTS, projects: [] });
  await expect(page.locator("body")).not.toHaveClass(/motion-off/);

  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(page.locator("body")).toHaveClass(/motion-off/);
  expect(await runningAnimations(page)).toBe(0);

  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect(page.locator("body")).not.toHaveClass(/motion-off/);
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
  await openWindow(page, { agents: AGENTS, projects: [] });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(page.locator("body")).toHaveClass(/motion-off/);

  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect(page.locator("body")).toHaveClass(/motion-off/);
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(page.locator("body")).not.toHaveClass(/motion-off/);
});
