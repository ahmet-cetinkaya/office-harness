// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, type Locator } from "@playwright/test";

/** The Model field (0103) of a form, by its label. */
export function modelField(form: Locator, label = "Model"): Locator {
  return form.getByRole("combobox", { name: label, exact: true });
}

/** The models of the open list, in order. */
export function modelOptions(field: Locator): Locator {
  return field
    .page()
    .getByRole("listbox", { name: "Models" })
    .getByRole("option");
}

/** Opens the list of a Model field and picks a listed name. */
export async function pickModel(field: Locator, name: string): Promise<void> {
  await field.click();
  await modelOptions(field)
    .filter({ hasText: new RegExp(`^\\s*${name}\\s*$`) })
    .click();
  await expect(modelOptions(field)).toHaveCount(0);
}

/** Opens the list of a Model field, types a name, and uses it. */
export async function useModel(field: Locator, name: string): Promise<void> {
  await field.click();
  const search = field.page().getByRole("combobox", { name: "Search models" });
  await search.fill(name);
  await modelOptions(field)
    .filter({ hasText: `Use "${name}"` })
    .click();
  await expect(modelOptions(field)).toHaveCount(0);
}
