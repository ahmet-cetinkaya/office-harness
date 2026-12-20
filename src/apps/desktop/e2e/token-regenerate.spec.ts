// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openView } from "./support/navigation";

const SERIOUS_IMPACTS = ["serious", "critical"];
const SECTION_NAME = "Office token";
const QUESTION = "Regenerate the office token?";

async function openSection(page: Page, office: OfficeSeed = {}) {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office,
  });
  await page.goto("/");
  await openView(page, "Organization");
  await openView(page, "Settings");
  const section = page.getByRole("region", { name: SECTION_NAME });
  await expect(section).toBeVisible();
  return section;
}

function regenerateRequests(page: Page) {
  return page.evaluate(
    () =>
      window.__mockCore.calls.filter(
        (call) =>
          call.command === "send_request" &&
          call.args.kind === "token.regenerate",
      ).length,
  );
}

test("cancelling the question sends nothing and gives focus back", async ({
  page,
}) => {
  const section = await openSection(page);
  const opener = section.getByRole("button", { name: "Regenerate token…" });
  await opener.focus();
  await page.keyboard.press("Enter");

  const dialog = page.getByRole("dialog", { name: QUESTION });
  await expect(dialog).toContainText(
    "Every connected app and every agent connection that uses the old token is disconnected. This app reconnects with the new token.",
  );
  await expect(dialog.getByRole("button", { name: "Cancel" })).toBeFocused();
  const report = await new AxeBuilder({ page }).analyze();
  expect(
    report.violations.filter((violation) =>
      SERIOUS_IMPACTS.includes(violation.impact ?? ""),
    ),
  ).toEqual([]);

  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(opener).toBeFocused();
  expect(await regenerateRequests(page)).toBe(0);

  await opener.click();
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toHaveCount(0);
  expect(await regenerateRequests(page)).toBe(0);
});

test("confirming sends one request and the result is shown once after the reconnect", async ({
  page,
}) => {
  const section = await openSection(page);
  await section.getByRole("button", { name: "Regenerate token…" }).click();
  await page
    .getByRole("dialog", { name: QUESTION })
    .getByRole("button", { name: "Regenerate token" })
    .click();

  const reshown = page.getByRole("region", { name: SECTION_NAME });
  await expect(reshown.getByRole("status")).toHaveText(
    "The office token was regenerated.",
  );
  expect(await regenerateRequests(page)).toBe(1);

  await openView(page, "Organization");
  await openView(page, "Settings");
  await expect(
    page.getByRole("region", { name: SECTION_NAME }).getByRole("status"),
  ).toHaveText("");
});

test("a refusal is shown with its reason", async ({ page }) => {
  const section = await openSection(page, {
    refusals: {
      "token.regenerate": {
        code: "internal",
        message: "the token file is not writable",
      },
    },
  });
  await section.getByRole("button", { name: "Regenerate token…" }).click();
  await page
    .getByRole("dialog", { name: QUESTION })
    .getByRole("button", { name: "Regenerate token" })
    .click();

  await expect(section.getByRole("alert")).toContainText(
    "The office token was not regenerated. the token file is not writable",
  );
  await expect(section.getByRole("status")).toHaveText("");
});

test("the card shows the state of the private files in one line", async ({
  page,
}) => {
  const section = await openSection(page, {
    protection: {
      state: "not_hidden",
      reason: "this system does not allow it",
    },
  });

  await expect(section.getByTestId("protection-line")).toHaveText(
    "Private files: agents on this machine can read them. This system does not allow it.",
  );
  await expect(section.getByRole("button", { name: "Retry" })).toHaveCount(0);
});

test("a state that cannot be read says so and offers Retry", async ({
  page,
}) => {
  const section = await openSection(page, {
    refusals: {
      "office.protection": { code: "internal", message: "no state" },
    },
  });

  await expect(section.getByTestId("protection-line")).toHaveText(
    "The protection state could not be read",
  );
  await expect(section.getByTestId("protection-line")).toHaveAttribute(
    "aria-live",
    "polite",
  );
  const retry = section.getByRole("button", { name: "Retry" });
  await expect(retry).toBeVisible();
  const report = await new AxeBuilder({ page }).analyze();
  expect(
    report.violations.filter((violation) =>
      SERIOUS_IMPACTS.includes(violation.impact ?? ""),
    ),
  ).toEqual([]);
});

test("Retry keeps the focus on the card while the state loads again", async ({
  page,
}) => {
  const section = await openSection(page, {
    refusals: {
      "office.protection": { code: "internal", message: "no state" },
    },
  });
  const line = section.getByTestId("protection-line");
  await expect(line).toHaveText("The protection state could not be read");

  await section.getByRole("button", { name: "Retry" }).click();

  await expect(line).toHaveText("The protection state could not be read");
  await expect(section.getByRole("button", { name: "Retry" })).toBeFocused();
});
