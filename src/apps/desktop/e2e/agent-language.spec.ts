// SPDX-License-Identifier: AGPL-3.0-or-later

// 0099: the "Agent language" card, and the report of the system language.

import { expect, test, type Page } from "@playwright/test";
import { chooseOption } from "./support/choice-field";
import type { OfficeSeed } from "./support/mock-core";
import { openView } from "./support/navigation";
import { expectNoViolations, openWindow } from "./support/window-fixtures";

const PHONE = { width: 360, height: 800 };
const UPDATE_NOTE =
  "Each running agent gets a briefing update, which takes one turn of it.";
const NOT_SAVED = "Not saved yet.";
const NOT_LISTED =
  "Your system language is not in the list, so agents get no language. Pick one.";

async function openCard(page: Page, office: OfficeSeed = {}) {
  await openWindow(page, office);
  await openView(page, "Settings");
  const card = page.getByRole("region", {
    name: "Agent language",
    exact: true,
  });
  await expect(card.getByText(UPDATE_NOTE)).toBeVisible();
  return {
    card,
    field: card.getByLabel("Agent language", { exact: true }),
    save: card.getByRole("button", { name: "Save" }),
  };
}

const savedLanguages = (page: Page) =>
  page.evaluate(() =>
    window.__mockCore.settings.filter((setting) =>
      ["agent_language", "system_language"].includes(setting.key),
    ),
  );

test.describe("on a system in Turkish", () => {
  test.use({ locale: "tr-TR" });

  test("the window reports the language once and the card names it", async ({
    page,
  }) => {
    const { card, field, save } = await openCard(page, { systemLanguage: "" });

    await expect(field).toHaveText("System language");
    await expect(
      card.getByText("Agents talk to you in Turkish."),
    ).toBeVisible();
    await expect(save).toBeDisabled();
    expect(await savedLanguages(page)).toEqual([
      { key: "system_language", value: "tr" },
    ]);
    await expectNoViolations(page);
  });

  test("a pick changes the language only at Save", async ({ page }) => {
    const { card, field, save } = await openCard(page, {
      systemLanguage: "tr",
    });

    await chooseOption(field, "de");
    await expect(field).toHaveText("Deutsch · German");
    await expect(
      card.getByText("Agents talk to you in Turkish."),
    ).toBeVisible();
    expect(await savedLanguages(page)).toEqual([]);
    await expect(card.getByText(NOT_SAVED)).toBeVisible();

    await chooseOption(field, "");
    await expect(card.getByText(NOT_SAVED)).toHaveCount(0);
    await chooseOption(field, "de");

    await save.click();
    await expect(card.getByText(NOT_SAVED)).toHaveCount(0);
    await expect(card.getByText("Agents talk to you in German.")).toBeVisible();
    await expect(card.getByRole("status")).toHaveText(
      "The agent language was saved.",
    );
    await expect(save).toBeDisabled();
    expect(await savedLanguages(page)).toEqual([
      { key: "agent_language", value: "de" },
    ]);

    await chooseOption(field, "");
    await expect(card.getByRole("status")).toHaveText(NOT_SAVED);
    await save.click();
    await expect(
      card.getByText("Agents talk to you in Turkish."),
    ).toBeVisible();
  });

  test("a save that fails keeps the pick and says why", async ({ page }) => {
    const { card, field, save } = await openCard(page, {
      systemLanguage: "tr",
      agentLanguageFailure: "the disk is full",
    });

    await chooseOption(field, "de");
    await save.click();

    await expect(card.getByText("the disk is full")).toBeVisible();
    await expect(field).toHaveText("Deutsch · German");
    await expect(
      card.getByText("Agents talk to you in Turkish."),
    ).toBeVisible();
    await expect(save).toBeEnabled();
  });
});

test.describe("on a system in a language that is not in the list", () => {
  test.use({ locale: "is-IS", viewport: PHONE });

  test("the card says so and fits a phone width", async ({ page }) => {
    await openWindow(page, { systemLanguage: "tr" });
    await openView(page, "Settings");
    const card = page.getByRole("region", {
      name: "Agent language",
      exact: true,
    });

    await expect(card.getByText(NOT_LISTED)).toBeVisible();
    expect(await savedLanguages(page)).toEqual([
      { key: "system_language", value: "" },
    ]);
    await card.scrollIntoViewIfNeeded();
    expect(
      await card.evaluate(
        (element) => element.scrollWidth <= element.clientWidth,
      ),
    ).toBe(true);
    await expectNoViolations(page);
  });
});
