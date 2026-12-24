// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "@playwright/test";
import {
  agent,
  officeScene,
  openWindow,
  terminalInput,
} from "./support/window-fixtures";

const TEXT_CHANGES = 10;
/** Far above the few elements a text change touches, far below a whole page. */
const MAX_RESTYLED_ELEMENTS = 50;
/** Room for what the page does on its own while the trace runs. */
const MAX_PAGE_WIDE_RESTYLES = 3;

interface TraceEvent {
  name: string;
  args: { elementCount?: number };
}

// The terminal changes a text and reads its width once for each new character
// and each row, so a style rule that ties every element to any change of the
// page makes each open slow (0031/SC-002). The count does not depend on the
// speed of the machine.
test("a change of text in the terminal restyles only a few elements", async ({
  page,
  browser,
}) => {
  await openWindow(page, {
    agents: [agent("agent-ada", "Ada", "working")],
    snapshots: { "agent-ada": "ready" },
  });
  await officeScene(page).getByRole("button", { name: /^Ada,/ }).click();
  await expect(terminalInput(page, "Ada")).toBeFocused();

  await browser.startTracing(page, { categories: ["devtools.timeline"] });
  await page.evaluate((changes) => {
    const text = document.createElement("span");
    document.querySelector(".xterm-rows > div")?.append(text);
    for (let change = 1; change <= changes; change += 1) {
      text.textContent = "x".repeat(change);
      text.getBoundingClientRect();
    }
  }, TEXT_CHANGES);
  const trace = JSON.parse((await browser.stopTracing()).toString()) as {
    traceEvents: TraceEvent[];
  };

  const restyledCounts = trace.traceEvents
    .filter((event) => event.name === "UpdateLayoutTree")
    .map((event) => event.args.elementCount ?? 0);
  const pageWide = restyledCounts.filter(
    (count) => count > MAX_RESTYLED_ELEMENTS,
  );
  expect(restyledCounts.length).toBeGreaterThanOrEqual(TEXT_CHANGES);
  expect(
    pageWide.length,
    `restyled elements: ${restyledCounts}`,
  ).toBeLessThanOrEqual(MAX_PAGE_WIDE_RESTYLES);
});
