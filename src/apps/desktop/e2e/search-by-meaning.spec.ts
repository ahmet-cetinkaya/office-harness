// SPDX-License-Identifier: AGPL-3.0-or-later

// The card "Search by meaning" of the Settings view and its dialog (0120,
// part B).

import { expect, test, type Locator, type Page } from "@playwright/test";
import type {
  MeaningOverview,
  ModelProgram,
} from "../src/modules/search-by-meaning/models/meaning";
import {
  installMockMeaning,
  type MeaningMockOptions,
} from "./support/mock-meaning";
import { openView } from "./support/navigation";
import { expectNoViolations, openWindow } from "./support/window-fixtures";

const HERE = "http://127.0.0.1:11434";
const FAR = "http://192.168.1.20:11434";
const MODEL = "embeddinggemma-2:270m";
const OLLAMA: ModelProgram = {
  address: HERE,
  program: "ollama",
  reach: "this_computer",
  models: [{ name: MODEL, size_bytes: 319_000_000 }],
};
const FAR_OLLAMA: ModelProgram = {
  ...OLLAMA,
  address: FAR,
  reach: "private_network",
};
const FAR_TEXTS = [
  `The texts of your memory entries and of your agents' searches go to ${FAR}. The connection is not encrypted: others in that network can read them.`,
  "They go to whatever computer has this address in the network you are in, so use it only in networks you trust.",
];
const HERE_TEXTS = [
  "The texts of your memory entries and of your agents' searches go to the model program on this computer.",
  "What it does with them is set in that program.",
  "While that program is not running, another program on this computer can take its place and receive these texts.",
];

const card = (page: Page): Locator =>
  page.getByRole("region", { name: "Search by meaning", exact: true });
const dialog = (page: Page): Locator =>
  page.getByRole("dialog", { name: "Search by meaning", exact: true });
const question = (page: Page): Locator =>
  page.getByRole("dialog", { name: "Send the texts to another computer?" });
const button = (within: Locator, name: string): Locator =>
  within.getByRole("button", { name, exact: true });
const model = (within: Locator): Locator =>
  within.getByRole("radio", { name: MODEL });
const setsOf = (page: Page) => page.evaluate(() => window.__mockMeaning!.sets);

const hold = (page: Page, kind: string, address?: string) =>
  page.evaluate(
    ([heldKind, heldAddress]) =>
      window.__mockMeaning!.hold(heldKind, heldAddress),
    [kind, address] as const,
  );
const release = (page: Page) =>
  page.evaluate(() => window.__mockMeaning!.release());

async function openSettings(
  page: Page,
  options: MeaningMockOptions = {},
): Promise<void> {
  await installMockMeaning(page, options);
  await openWindow(page);
  await openView(page, "Settings");
}

async function openDialog(
  page: Page,
  options: MeaningMockOptions = {},
): Promise<void> {
  await openSettings(page, options);
  await card(page).getByRole("button").click();
}

const place = (page: Page, name: string): Locator =>
  dialog(page).getByRole("radio", { name, exact: true });
const addressField = (page: Page): Locator =>
  dialog(page).getByLabel("Address of its model program");

async function showFarModels(page: Page): Promise<void> {
  await place(page, "Another computer").click();
  await addressField(page).fill(FAR);
  await button(dialog(page), "Show models").click();
}

test("a model of this computer is on after three presses (0120/SC-007)", async ({
  page,
}) => {
  await openSettings(page, { found: [OLLAMA] });
  await expect(card(page)).toContainText("Off. Agents search by words.");
  await expect(card(page)).toContainText(
    "Helps your agents find entries. Your own search finds by words.",
  );
  await button(card(page), "Set up search by meaning").click();
  await model(dialog(page)).click();
  for (const text of HERE_TEXTS) await expect(dialog(page)).toContainText(text);
  await button(dialog(page), "Switch on").click();

  await expect(dialog(page)).toHaveCount(0);
  await expect(card(page)).toContainText(
    "Preparing 0 of 2,000. Searches use words until it is done.",
  );
  expect(await setsOf(page)).toEqual([
    {
      enabled: true,
      address: HERE,
      model: MODEL,
      confirmed_reach: "this_computer",
    },
  ]);
});

test("another computer gets the texts only after the question (0120/FR-009)", async ({
  page,
}) => {
  await openDialog(page, { elsewhere: [FAR_OLLAMA] });
  await expect(dialog(page)).toContainText("No model program was found");
  await showFarModels(page);
  await model(dialog(page)).click();
  await expect(addressField(page)).toHaveAccessibleDescription(
    new RegExp(FAR_TEXTS[0]!.slice(0, 60)),
  );

  await button(dialog(page), "Switch on").click();
  for (const text of FAR_TEXTS)
    await expect(question(page)).toContainText(text);
  await button(question(page), "Cancel").click();
  expect(await setsOf(page)).toEqual([]);

  await button(dialog(page), "Switch on").click();
  await button(question(page), "Switch on").click();
  await expect(card(page)).toContainText(`${MODEL} at ${FAR}`);
  expect(await setsOf(page)).toMatchObject([
    { address: FAR, confirmed_reach: "private_network" },
  ]);
});

test("an address that leads elsewhere at the switch on is asked about first (0120/FR-002)", async ({
  page,
}) => {
  await openDialog(page, {
    found: [OLLAMA],
    reachAtSwitchOn: "private_network",
  });
  await model(dialog(page)).click();
  await button(dialog(page), "Switch on").click();
  await expect(dialog(page).getByRole("alert")).toContainText(
    "Refused: confirm_needed",
  );
  await expect(model(dialog(page))).toBeChecked();
  await button(dialog(page), "Switch on").click();
  await button(question(page), "Switch on").click();
  await expect(card(page)).toContainText("Preparing");
});

/** Presses "Switch on" for the model of this computer; the office holds its
 * answer. */
async function startSwitchOn(
  page: Page,
  options: MeaningMockOptions = {},
): Promise<void> {
  await openDialog(page, { found: [OLLAMA], ...options });
  await model(dialog(page)).click();
  await hold(page, "memory.meaning.set", HERE);
  await button(dialog(page), "Switch on").click();
  await expect(dialog(page)).toContainText(
    "The office asks the model program. This can take up to about half a minute.",
  );
}

/** Chromium closes a dialog on a second Escape that nothing refuses. */
async function expectNothingCloses(page: Page): Promise<void> {
  await expect(button(dialog(page), "Cancel")).toBeDisabled();
  await expect(button(dialog(page), "Close")).toHaveCount(0);
  for (let press = 0; press < 3; press += 1)
    await page.keyboard.press("Escape");
  await expect(dialog(page)).toBeVisible();
}

const CANCELS: [string, (page: Page) => Promise<void>][] = [
  ["Cancel", (page) => button(dialog(page), "Cancel").click()],
  ["Close", (page) => button(dialog(page), "Close").click()],
  ["Escape", (page) => page.keyboard.press("Escape")],
];
for (const [name, cancel] of CANCELS)
  test(`${name} ends a running switch on (0120/FR-008)`, async ({ page }) => {
    await startSwitchOn(page);
    await cancel(page);
    await expect(dialog(page)).toHaveCount(0);
    await expect(card(page)).toContainText("Off. Agents search by words.");
  });

test("an office that knows no cancel gives the old wait and no error (0120/FR-008)", async ({
  page,
}) => {
  await startSwitchOn(page, { isOlderOffice: true });
  await button(dialog(page), "Cancel").click();
  await expectNothingCloses(page);
  await expect(dialog(page).getByRole("alert")).toHaveCount(0);
  await release(page);
  await expect(dialog(page)).toHaveCount(0);
  await expect(card(page)).toContainText("Preparing");
});

test("nothing closes the dialog while the office switches off (0120/FR-009)", async ({
  page,
}) => {
  await openDialog(page, { overview: usedWith(OLLAMA), found: [OLLAMA] });
  await hold(page, "memory.meaning.set");
  await button(dialog(page), "Switch off").click();
  await expectNothingCloses(page);
  await release(page);
  await expect(dialog(page)).toHaveCount(0);
  await expect(card(page)).toContainText("Off. Agents search by words.");
});

test("an office that never answers a switch on frees the dialog after 35 seconds (0120/FR-004)", async ({
  page,
}) => {
  await page.clock.install();
  await startSwitchOn(page);
  const alert = dialog(page).getByRole("alert");
  await page.clock.fastForward(30_000);
  await expect(alert).toHaveCount(0);
  await page.clock.fastForward(5_000);
  await expect(alert).toContainText("The office did not answer in time.");
  await button(dialog(page), "Cancel").click();
  await expect(dialog(page)).toHaveCount(0);

  await release(page);
  await expect(card(page)).toContainText("Preparing");
});

test("a refused change lets the person close the dialog again (0120/FR-009)", async ({
  page,
}) => {
  await openDialog(page, {
    found: [OLLAMA],
    reachAtSwitchOn: "private_network",
  });
  await model(dialog(page)).click();
  await button(dialog(page), "Switch on").click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
});

test("a late answer about another address than the typed one is dropped (0120, States)", async ({
  page,
}) => {
  await openDialog(page, { elsewhere: [FAR_OLLAMA] });
  await expect(dialog(page)).toContainText("No model program was found");
  await hold(page, "memory.meaning.models", FAR);
  await showFarModels(page);
  const field = addressField(page);
  await field.fill("http://192.168.1.21:11434");
  await expect(button(dialog(page), "Show models")).toBeDisabled();
  await release(page);
  await expect(button(dialog(page), "Show models")).toBeEnabled();
  await expect(model(dialog(page))).toHaveCount(0);
  await expect(dialog(page)).not.toContainText(FAR_TEXTS[1]!);
});

test("the end of the look keeps the refusal of an address (0120, States)", async ({
  page,
}) => {
  await openSettings(page);
  await hold(page, "memory.meaning.models");
  await card(page).getByRole("button").click();
  await showFarModels(page);
  const alert = dialog(page).getByRole("alert");
  await expect(alert).toContainText("Refused: program_unreachable");
  await release(page);
  await page.evaluate(
    () =>
      new Promise<void>((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
      ),
  );
  await expect(alert).toContainText("Refused: program_unreachable");
  await place(page, "This computer").click();
  await expect(dialog(page)).toContainText("No model program was found");
});

const SECOND_MODEL = "bge-m3";
const OWN = "http://127.0.0.1:8080";
const OWN_PROGRAM: ModelProgram = {
  ...OLLAMA,
  address: OWN,
  program: "other",
};
const usedWith = ({
  address,
  program,
  reach,
}: ModelProgram): Partial<MeaningOverview> => ({
  enabled: true,
  address,
  program,
  reach,
  model: MODEL,
  state: "ready",
});

for (const used of [OWN_PROGRAM, FAR_OLLAMA])
  test(`the dialog opens on the model in use at ${used.address} (0120/FR-008)`, async ({
    page,
  }) => {
    await openDialog(page, {
      found: [OLLAMA],
      elsewhere: [used],
      overview: usedWith(used),
    });
    await expect(place(page, "Another computer")).toBeChecked();
    await expect(addressField(page)).toHaveValue(used.address);
    await expect(place(page, "Another computer")).toBeFocused();
    await expect(model(dialog(page))).toBeChecked();
    await expect(button(dialog(page), "Save")).toBeDisabled();

    // The model that is found on this computer is another one.
    await place(page, "This computer").click();
    await expect(model(dialog(page))).not.toBeChecked();
    await expect(button(dialog(page), "Save")).toBeDisabled();
    expect(await setsOf(page)).toEqual([]);
  });

test("a program in use that does not answer is named, and no other model is picked (0120/FR-008)", async ({
  page,
}) => {
  await openDialog(page, { found: [OLLAMA], overview: usedWith(OWN_PROGRAM) });
  await expect(addressField(page)).toHaveValue(OWN);
  await expect(addressField(page)).toHaveAccessibleDescription(
    /Refused: program_unreachable/,
  );
  await expect(button(dialog(page), "Save")).toBeDisabled();
  await page.keyboard.press("Escape");

  await page.reload();
  await openDialog(page, {
    found: [{ ...OLLAMA, address: "http://127.0.0.1:1234" }],
    overview: usedWith(OLLAMA),
  });
  await expect(place(page, "This computer")).toBeChecked();
  await expect(dialog(page)).toContainText(
    `${HERE} is not reachable as a model program.`,
  );
  await expect(model(dialog(page))).not.toBeChecked();
  await expect(button(dialog(page), "Save")).toBeDisabled();
});

test("Switch off works while the office asks the address in use (0120/FR-008)", async ({
  page,
}) => {
  await openSettings(page, { overview: usedWith(OWN_PROGRAM) });
  await hold(page, "memory.meaning.models", OWN);
  await card(page).getByRole("button").click();
  await expect(dialog(page)).toContainText(
    "The office asks the model program.",
  );
  await button(dialog(page), "Switch off").click();
  await expect(dialog(page)).toHaveCount(0);
  await release(page);
  await expect(card(page)).toContainText("Off. Agents search by words.");
  expect(await setsOf(page)).toEqual([{ enabled: false }]);
});

test("a model in use that its program lost is named, and no other one is picked (0120/FR-008)", async ({
  page,
}) => {
  await openDialog(page, {
    elsewhere: [
      { ...OWN_PROGRAM, models: [{ name: SECOND_MODEL, size_bytes: null }] },
    ],
    overview: usedWith(OWN_PROGRAM),
  });
  await expect(dialog(page)).toContainText(
    `The model program does not offer ${MODEL} any more.`,
  );
  await expect(
    dialog(page).getByRole("radio", { name: SECOND_MODEL }),
  ).not.toBeChecked();
  await expect(button(dialog(page), "Save")).toBeDisabled();
});

test("a refusal shows only at the place that it is about (0120, States)", async ({
  page,
}) => {
  await openDialog(page, {
    found: [OLLAMA],
    reachAtSwitchOn: "private_network",
  });
  await hold(page, "memory.meaning.models", FAR);
  await showFarModels(page);
  await place(page, "This computer").click();
  await release(page);
  await expect(button(dialog(page), "Switch on")).toBeEnabled();
  await expect(dialog(page).getByRole("alert")).toHaveCount(0);

  await hold(page, "memory.meaning.set", HERE);
  await button(dialog(page), "Switch on").click();
  await place(page, "Another computer").click();
  await release(page);
  await expect(dialog(page).getByRole("alert")).toContainText(
    "Refused: confirm_needed",
  );
  await expect(place(page, "This computer")).toBeChecked();
});

const TWO_MODELS: ModelProgram = {
  ...OLLAMA,
  models: [...OLLAMA.models, { name: SECOND_MODEL, size_bytes: 1_200_000_000 }],
};

test("a single model needs no pick, and two wait for one (0120/FR-008)", async ({
  page,
}) => {
  await openDialog(page, { found: [OLLAMA] });
  await expect(model(dialog(page))).toBeChecked();
  await expect(button(dialog(page), "Switch on")).toBeEnabled();
  await page.keyboard.press("Escape");

  await page.reload();
  await openDialog(page, { found: [TWO_MODELS] });
  await expect(model(dialog(page))).not.toBeChecked();
  await expect(button(dialog(page), "Switch on")).toBeDisabled();
  // The whole row takes the press.
  await dialog(page).getByText("1.2 GB").click();
  await button(dialog(page), "Switch on").click();
  await expect(card(page)).toContainText(`${SECOND_MODEL} at ${HERE}`);
});

test("only the chosen place shows, and only its model counts (0120/FR-008)", async ({
  page,
}) => {
  await openDialog(page, { found: [OLLAMA], elsewhere: [FAR_OLLAMA] });
  await expect(place(page, "This computer")).toBeChecked();
  await expect(addressField(page)).toHaveCount(0);
  await place(page, "Another computer").click();
  await expect(model(dialog(page))).toHaveCount(0);
  await expect(button(dialog(page), "Switch on")).toBeDisabled();
  await expect(dialog(page)).not.toContainText("What happens with your texts");

  await showFarModels(page);
  await expect(dialog(page)).toContainText(FAR_TEXTS[0]!);
  await place(page, "This computer").click();
  await expect(dialog(page)).toContainText(HERE_TEXTS[0]!);
  await expect(dialog(page)).not.toContainText(FAR);
});

test("the keyboard alone reaches another computer (0120, Accessibility)", async ({
  page,
}) => {
  await openDialog(page, { elsewhere: [FAR_OLLAMA] });
  await expect(place(page, "This computer")).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(place(page, "Another computer")).toBeChecked();
  await page.keyboard.press("Tab");
  await expect(addressField(page)).toBeFocused();
  await page.keyboard.type(FAR);
  await page.keyboard.press("Enter");
  await expect(model(dialog(page))).toBeChecked();
  const details = dialog(page).getByText(FAR_TEXTS[1]!);
  await expect(details).toBeHidden();
  await dialog(page).getByText("Read more about your texts").focus();
  await page.keyboard.press("Enter");
  await expect(details).toBeVisible();
  await button(dialog(page), "Switch on").focus();
  await page.keyboard.press("Enter");
  await expect(question(page)).toBeVisible();
});

test("Look again keeps the focus while the office looks (0120, Accessibility)", async ({
  page,
}) => {
  await openDialog(page);
  await expect(dialog(page)).toContainText("No model program was found");
  await hold(page, "memory.meaning.models");
  const again = button(dialog(page), "Look again");
  await again.focus();
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toContainText("Looking for model programs");
  await expect(again).toBeFocused();
  await release(page);
  await expect(dialog(page)).toContainText("No model program was found");
  await expect(again).toBeFocused();
});

test("a model that its program names twice shows once (0120/FR-010)", async ({
  page,
}) => {
  await openDialog(page, {
    found: [{ ...OLLAMA, models: [...OLLAMA.models, ...OLLAMA.models] }],
  });
  await expect(model(dialog(page))).toHaveCount(1);
});

test("an address without a program keeps what the person typed (0120, States)", async ({
  page,
}) => {
  await openDialog(page);
  await showFarModels(page);
  const field = addressField(page);
  await expect(field).toHaveAttribute("aria-invalid", "true");
  await expect(field).toHaveAccessibleDescription(
    /Refused: program_unreachable/,
  );
  await expect(field).toHaveValue(FAR);
  await expect(button(dialog(page), "Switch on")).toBeDisabled();
});

test("programs without a model say how to get one (0120/FR-010)", async ({
  page,
}) => {
  await openDialog(page, {
    found: [
      { ...OLLAMA, models: [] },
      {
        address: "http://127.0.0.1:1234",
        program: "lm_studio",
        reach: "this_computer",
        models: [],
      },
    ],
  });
  await expect(dialog(page)).toContainText("ollama pull embeddinggemma-2:270m");
  await expect(dialog(page)).toContainText("about 300 MB");
  await expect(dialog(page)).toContainText("Download one in LM Studio.");
  await button(dialog(page), "Copy").click();
  await expect(dialog(page)).toContainText("Copied");
  await expect(button(dialog(page), "Switch on")).toBeDisabled();
});

test("the card follows the office and the person switches it off (0120/FR-008)", async ({
  page,
}) => {
  await openSettings(page, {
    found: [OLLAMA],
    overview: {
      enabled: true,
      address: HERE,
      program: "ollama",
      model: MODEL,
      reach: "this_computer",
      state: "preparing",
      prepared: 340,
      total: 2000,
    },
  });
  await expect(card(page)).toContainText("Preparing 340 of 2,000.");
  const change = (
    changes: Parameters<NonNullable<Window["__mockMeaning"]>["change"]>[0],
  ) => page.evaluate((next) => window.__mockMeaning!.change(next), changes);
  await change({ state: "ready", prepared: 1997, failed: 3 });
  await expect(card(page)).toContainText("Ready");
  await expect(card(page)).toContainText(`${MODEL} at ${HERE}`);
  await expect(card(page)).toContainText("3 entries could not be prepared.");
  await change({ state: "unavailable", reason: "program_unreachable" });
  await expect(card(page)).toContainText("On, but searching by words");
  await expect(card(page)).toContainText(
    `${HERE} is not reachable as a model program.`,
  );

  await button(card(page), "Change search by meaning").click();
  await button(dialog(page), "Switch off").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(card(page)).toContainText("Off. Agents search by words.");
  expect(await setsOf(page)).toEqual([{ enabled: false }]);
});

for (const width of [1440, 360])
  test(`the card, the dialog, and the question pass the scan at ${width} px (0120/SC-008)`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openSettings(page, { found: [OLLAMA], elsewhere: [FAR_OLLAMA] });
    await expect(card(page)).toBeVisible();
    await expectNoViolations(page);
    await card(page).getByRole("button").click();
    await expect(model(dialog(page))).toBeVisible();
    await expectNoViolations(page);
    await showFarModels(page);
    await expect(dialog(page)).toContainText(FAR_TEXTS[1]!);
    await model(dialog(page)).last().click();
    await expectNoViolations(page);
    await button(dialog(page), "Switch on").click();
    await expect(question(page)).toBeVisible();
    await expectNoViolations(page);
    const sideways = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    expect(sideways).toBeLessThanOrEqual(0);
  });
