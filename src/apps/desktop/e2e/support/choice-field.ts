// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, type Locator } from "@playwright/test";

/** An option of a choice field, by its value or by its label. */
export type Choice = string | { label: string };

/**
 * Chooses an option of an app choice field (0046) with the pointer: opens
 * its option list, clicks the option, and waits for the list to close.
 */
export async function chooseOption(
  field: Locator,
  choice: Choice,
): Promise<void> {
  await field.click();
  const list = field.page().getByRole("listbox");
  const option =
    typeof choice === "string"
      ? list.locator(`[role="option"][data-value="${choice}"]`)
      : list.getByRole("option", { name: choice.label, exact: true });
  await option.click();
  await expect(list).toHaveCount(0);
}
