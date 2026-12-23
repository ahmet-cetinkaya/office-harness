// SPDX-License-Identifier: AGPL-3.0-or-later

// 0096: a stored secret value in the CEO guide, a system prompt, or a persona
// shows as its placeholder after the save, with one line that says what it
// means. The mock core replaces the values that `secret.set` got.

import { expect, test, type Locator, type Page } from "@playwright/test";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  openWindow,
} from "./support/window-fixtures";

const VALUE = "marker-value-0096";
const TYPED = `Use ${VALUE} here.`;
const STORED = "Use [secret API_KEY] here.";
const LINE =
  "[secret API_KEY] stands for a stored secret. The agent does not get its value.";

async function openWithSecret(page: Page): Promise<void> {
  await openWindow(page, { agents: [agent("agent-ada", "Ada", "stopped")] });
  await openView(page, "Settings");
  const secrets = page.getByRole("region", { name: "Secrets", exact: true });
  await secrets.getByRole("button", { name: "Add secret…" }).click();
  const dialog = page.getByRole("dialog", { name: "Add a secret" });
  await dialog.getByLabel("Name").fill("API_KEY");
  await dialog.getByLabel("Value").fill(VALUE);
  await dialog.getByRole("button", { name: "Save secret" }).click();
  await expect(dialog).toHaveCount(0);
}

async function openAgentSettings(page: Page): Promise<Locator> {
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openAgentTab(page, "Settings");
  return agentRegion(page);
}

const guideCard = (page: Page): Locator =>
  page.getByRole("region", { name: "CEO guide", exact: true });

async function startGuideEdit(page: Page): Promise<Locator> {
  const card = guideCard(page);
  await card.getByRole("button", { name: "Edit" }).click();
  await page
    .getByRole("dialog", { name: "Edit the CEO guide?" })
    .getByRole("button", { name: /edit/i })
    .click();
  return card.getByRole("textbox", { name: "CEO guide text" });
}

test("a saved persona shows the placeholder and the line, and Save turns off", async ({
  page,
}) => {
  await openWithSecret(page);
  const region = await openAgentSettings(page);
  const field = region.getByRole("textbox", { name: "Persona", exact: true });
  await expect(field).toHaveAccessibleDescription(
    /A stored secret value is saved as its placeholder\./,
  );
  await expect(region.getByText(LINE)).toHaveCount(0);

  await field.fill(TYPED);
  await region.getByRole("button", { name: "Save persona" }).click();

  await expect(field).toHaveValue(STORED);
  await expect(region.getByText(LINE)).toBeVisible();
  await expect(
    region.getByRole("button", { name: "Save persona" }),
  ).toBeDisabled();
  await expectNoViolations(page);
});

test("a saved system prompt shows the placeholder and the line", async ({
  page,
}) => {
  await openWithSecret(page);
  const region = await openAgentSettings(page);
  await region.getByRole("switch", { name: "Expert mode" }).click();
  await page
    .getByRole("dialog", { name: /^Turn on Expert mode for / })
    .getByRole("button", { name: "Turn on Expert mode" })
    .click();
  const field = region.getByRole("textbox", {
    name: "System prompt",
    exact: true,
  });

  await field.fill(TYPED);
  await region.getByRole("button", { name: "Save system prompt" }).click();

  await expect(field).toHaveValue(STORED);
  await expect(region.getByText(LINE)).toBeVisible();
});

test("the guide shows the placeholder after a save, and after a change of a secret", async ({
  page,
}) => {
  await openWithSecret(page);
  const field = await startGuideEdit(page);
  await field.fill(`${TYPED} later-value-0096`);
  await guideCard(page).getByRole("button", { name: "Save" }).click();

  await expect(field).toHaveValue(`${STORED} later-value-0096`);
  await expect(guideCard(page).getByText(LINE)).toBeVisible();

  const secrets = page.getByRole("region", { name: "Secrets", exact: true });
  await secrets.getByRole("button", { name: "Add secret…" }).click();
  const dialog = page.getByRole("dialog", { name: "Add a secret" });
  await dialog.getByLabel("Name").fill("LATER_KEY");
  await dialog.getByLabel("Value").fill("later-value-0096");
  await dialog.getByRole("button", { name: "Save secret" }).click();

  await expect(field).toHaveValue(`${STORED} [secret LATER_KEY]`);
  await expect(
    guideCard(page).getByText(
      "[secret API_KEY] and [secret LATER_KEY] stand for stored secrets.",
    ),
  ).toBeVisible();
});
