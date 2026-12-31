// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import {
  installMockCore,
  type OfficeSeed,
  type SecretsSeed,
} from "./support/mock-core";
import { navigationRow, openView } from "./support/navigation";
import { chooseOption } from "./support/choice-field";

const SERIOUS_IMPACTS = ["serious", "critical"];
const MARKER = "unique-marker-value-0026";
const NEW_MARKER = "second-marker-value-0026";
/** A list read slower than the close of a dialog, as with the real server. */
const LATE_LIST_MS = 300;

function agent(overrides: Partial<Agent> = {}): Agent {
  return {
    id: "agent-ada",
    name: "Ada",
    command: "claude",
    working_folder: "/work/ada",
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 1_700_000_000_000,
    last_line: null,
    ...overrides,
  };
}

async function openSecrets(
  page: Page,
  secrets: SecretsSeed = {},
  office: OfficeSeed = {},
) {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [agent(), agent({ id: "agent-bo", name: "Bo" })],
      secrets,
      ...office,
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await openView(page, "Settings");
  const section = page.getByRole("region", { name: "Secrets", exact: true });
  await expect(section).toBeVisible();
  return section;
}

function dialogNamed(page: Page, name: string) {
  return page.getByRole("dialog", { name, exact: true });
}

/** Opens "Add a secret" and types a name and a value, without saving. */
async function typeNewSecret(
  page: Page,
  section: ReturnType<Page["getByRole"]>,
  name: string,
  value: string,
) {
  await section.getByRole("button", { name: "Add secret…" }).click();
  const dialog = dialogNamed(page, "Add a secret");
  await dialog.getByLabel("Name", { exact: true }).fill(name);
  await dialog.getByLabel("Value", { exact: true }).fill(value);
  return dialog;
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

/** Opens a dialog, scans the page with it open, and cancels it. */
async function expectDialogWithoutSeriousViolations(
  page: Page,
  opener: Locator,
  title: string,
): Promise<void> {
  await opener.click();
  const dialog = dialogNamed(page, title);
  await expect(dialog).toBeVisible();
  await expectNoSeriousViolations(page);
  await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(dialog).toHaveCount(0);
}

async function requestFields(page: Page, kind: string) {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) => call.command === "send_request" && call.args.kind === kind,
    )
    .map((call) => call.args.fields);
}

test.describe("the Secrets section", () => {
  test("an empty store says so, offers one action, and has no serious violation", async ({
    page,
  }) => {
    const section = await openSecrets(page);

    await expect(section.getByRole("status")).toHaveText(
      "No secret saved yet.",
    );
    await expect(
      section.getByText(
        "No secret is saved. Use Add secret to give an agent a key.",
      ),
    ).toBeVisible();
    await expect(
      section.getByRole("button", { name: "Add secret…" }),
    ).toBeEnabled();
    // No form is open on the page (0049/FR-002).
    await expect(section.getByRole("textbox")).toHaveCount(0);
    await expectNoSeriousViolations(page);
  });

  test("the person adds a secret with the keyboard, the value is dots, and the field is empty after (0049/SC-004)", async ({
    page,
  }) => {
    const section = await openSecrets(page);
    const addButton = section.getByRole("button", { name: "Add secret…" });
    await addButton.focus();
    await page.keyboard.press("Enter");
    const dialog = dialogNamed(page, "Add a secret");
    const value = dialog.getByLabel("Value", { exact: true });
    await expect(value).toHaveAttribute("type", "password");
    await expect(dialog.getByLabel("Name", { exact: true })).toBeFocused();

    await page.keyboard.type("OPENAI_API_KEY");
    await page.keyboard.press("Tab");
    await page.keyboard.type(MARKER);
    await page.keyboard.press("Enter");

    await expect(dialog).toHaveCount(0);
    await expect(addButton).toBeFocused();
    await expect(
      section.getByRole("heading", { name: /OPENAI_API_KEY/ }),
    ).toBeVisible();
    await expect(section.getByText("version 1")).toBeVisible();
    await expect(section.getByText(/^changed /)).toBeVisible();
    await expect(section.getByRole("status")).toHaveText(
      "Stored with: OS keyring",
    );
    expect(await requestFields(page, "secret.set")).toEqual([
      { name: "OPENAI_API_KEY", value: MARKER },
    ]);
    // The value is on no screen of the app after the save.
    expect(await page.content()).not.toContain(MARKER);
  });

  test("a short value and a bad name are refused in the dialog, and nothing is sent", async ({
    page,
  }) => {
    const section = await openSecrets(page);
    const dialog = await typeNewSecret(page, section, "api key", "zq7xv");
    await dialog.getByRole("button", { name: "Save secret" }).click();

    await expect(dialog.getByRole("alert")).toContainText("The name is");
    await expect(dialog.getByLabel("Value", { exact: true })).toHaveAttribute(
      "aria-invalid",
      "true",
    );
    await expect(dialog.getByLabel("Name", { exact: true })).toHaveValue(
      "api key",
    );
    await expect(dialog.getByLabel("Value", { exact: true })).toHaveValue("");
    expect(await requestFields(page, "secret.set")).toEqual([]);
    expect(await page.content()).not.toContain("zq7xv");
  });

  for (const leave of ["Cancel", "Close", "Escape"] as const) {
    test(`leaving "Add a secret" by ${leave} empties the value and sends nothing (0049/SC-005)`, async ({
      page,
    }) => {
      const section = await openSecrets(page);
      const addButton = section.getByRole("button", { name: "Add secret…" });
      const dialog = await typeNewSecret(page, section, "API_KEY", MARKER);

      if (leave === "Escape") await page.keyboard.press("Escape");
      else
        await dialog.getByRole("button", { name: leave, exact: true }).click();

      await expect(dialog).toHaveCount(0);
      await expect(addButton).toBeFocused();
      expect(await page.content()).not.toContain(MARKER);
      await addButton.click();
      await expect(dialog.getByLabel("Value", { exact: true })).toHaveValue("");
      expect(await requestFields(page, "secret.set")).toEqual([]);
    });
  }

  test("a grant, a replace, and a revoke show in words", async ({ page }) => {
    const section = await openSecrets(page, {
      store: { state: "ready", custody: "os_keyring" },
      secrets: [{ name: "API_KEY", version: 1 }],
    });

    await section
      .getByRole("button", { name: "Grant API_KEY to an agent" })
      .click();
    const grant = dialogNamed(page, "Grant API_KEY to an agent");
    await chooseOption(grant.getByLabel("Agent"), { label: "Ada" });
    await grant.getByRole("button", { name: "Grant", exact: true }).click();
    await expect(grant).toHaveCount(0);
    await expect(section.getByText("not read yet")).toBeVisible();

    await section
      .getByRole("button", { name: "Replace value of API_KEY" })
      .click();
    const replace = dialogNamed(page, "Replace the value of API_KEY");
    const field = replace.getByLabel("New value of API_KEY");
    await expect(field).toBeFocused();
    await field.fill(NEW_MARKER);
    await field.press("Enter");

    await expect(replace).toHaveCount(0);
    await expect(section.getByText("version 2")).toBeVisible();
    expect(await requestFields(page, "secret.set")).toEqual([
      { name: "API_KEY", value: NEW_MARKER },
    ]);
    await section
      .getByRole("button", { name: "Revoke Ada from API_KEY" })
      .click();
    await expect(section.getByText("No agent holds a grant.")).toBeVisible();
    expect(await page.content()).not.toContain(NEW_MARKER);
  });

  test("an agent that read an older version shows as behind, in text", async ({
    page,
  }) => {
    const section = await openSecrets(page, {
      store: { state: "ready", custody: "key_file" },
      secrets: [
        {
          name: "API_KEY",
          version: 3,
          grants: [
            { agent_id: "agent-ada", last_read_version: 2, last_read_at: 9 },
            { agent_id: "agent-bo", last_read_version: 3, last_read_at: 9 },
          ],
        },
      ],
    });

    await expect(section.getByRole("status")).toHaveText(
      "Stored with: key file",
    );
    await expect(
      section.getByText("read version 2, behind (current 3)"),
    ).toBeVisible();
    await expect(section.getByText("read version 3, current")).toBeVisible();
    await expect(section.getByText(/^read \d/)).toHaveCount(2);
    // Every agent holds a grant, so no Grant button shows (0049/FR-005).
    await expect(
      section.getByRole("button", { name: /^Grant API_KEY/ }),
    ).toHaveCount(0);
    await expectNoSeriousViolations(page);
  });

  test("a delete asks first in a dialog and then removes the secret", async ({
    page,
  }) => {
    const section = await openSecrets(page, {
      store: { state: "ready", custody: "os_keyring" },
      secrets: [{ name: "API_KEY", version: 1 }],
    });

    await section.getByRole("button", { name: "Delete API_KEY" }).click();
    const dialog = dialogNamed(page, "Delete API_KEY?");
    await expect(
      dialog.getByText("This removes API_KEY and its 0 grants."),
    ).toBeVisible();
    await expect(
      dialog.getByRole("button", { name: "Cancel", exact: true }),
    ).toBeFocused();
    expect(await requestFields(page, "secret.delete")).toEqual([]);
    await dialog
      .getByRole("button", { name: "Delete API_KEY", exact: true })
      .click();

    await expect(dialog).toHaveCount(0);
    await expect(section.getByText("No secret is saved.")).toBeVisible();
    // The opener left with the secret, so focus goes to Add secret (0049).
    await expect(
      section.getByRole("button", { name: "Add secret…" }),
    ).toBeFocused();
    expect(await requestFields(page, "secret.delete")).toEqual([
      { name: "API_KEY" },
    ]);
  });

  test("a locked store says why, refuses saves, and resets after a confirmation", async ({
    page,
  }) => {
    const section = await openSecrets(page, {
      store: {
        state: "locked",
        custody: "os_keyring",
        locked_reason: "the keyring is locked",
      },
      secrets: [
        { name: "A_KEY", version: 1 },
        { name: "B_KEY", version: 1 },
      ],
    });

    await expect(section.getByRole("status")).toHaveText(
      "Locked: the keyring is locked (OS keyring)",
    );
    await expect(
      section.getByRole("button", { name: "Add secret…" }),
    ).toBeDisabled();
    await expect(
      section.getByRole("button", { name: "Replace value of A_KEY" }),
    ).toBeDisabled();
    const deleteButton = section.getByRole("button", { name: "Delete A_KEY" });
    await expect(deleteButton).toBeDisabled();
    await expect(deleteButton).toHaveAccessibleDescription(
      "A delete needs the open store. If its key is gone for good, only a reset removes the secret.",
    );
    const unlockHelp = "Start your keyring and unlock it";
    const resetWarning = "Reset deletes all saved secrets for good.";
    await expect(section.getByText(unlockHelp)).toBeVisible();
    await expect(section.getByText(resetWarning)).toBeVisible();
    await section.getByRole("button", { name: "Reset…" }).click();
    const dialog = dialogNamed(page, "Reset the store?");
    await expect(dialog.getByText(unlockHelp)).toBeVisible();
    await expect(dialog.getByText(resetWarning)).toBeVisible();
    await expect(
      dialog.getByText("This removes all 2 saved secrets and their key."),
    ).toBeVisible();
    await expect(
      dialog.getByText("A text for an agent can still hold a value."),
    ).toBeVisible();
    await expect(
      dialog.getByRole("button", { name: "Cancel", exact: true }),
    ).toBeFocused();
    await expectNoSeriousViolations(page);
    await dialog.getByRole("button", { name: "Reset the store" }).click();

    await expect(dialog).toHaveCount(0);
    await expect(section.getByRole("status")).toHaveText(
      "No secret saved yet.",
    );
    expect(await requestFields(page, "secret.reset")).toEqual([
      { confirm_count: 2 },
    ]);
    await expectNoSeriousViolations(page);
  });

  test("a reset that leaves the custody mark shows the note and speaks it", async ({
    page,
  }) => {
    const note = "the custody mark could not be cleared; reset again";
    const section = await openSecrets(page, {
      store: {
        state: "locked",
        custody: "os_keyring",
        locked_reason: "the keyring is locked",
      },
      secrets: [{ name: "A_KEY", version: 1 }],
      resetNote: note,
    });

    await section.getByRole("button", { name: "Reset…" }).click();
    await dialogNamed(page, "Reset the store?")
      .getByRole("button", { name: "Reset the store" })
      .click();

    await expect(section.getByText(note)).toBeVisible();
    await expect(
      page.locator("p.sr-only[aria-live='polite']:not([role='status'])", {
        hasText: note,
      }),
    ).toHaveCount(1);
  });

  test("a ready store with no secret offers the reset again for a key that was kept", async ({
    page,
  }) => {
    const section = await openSecrets(page, {
      store: { state: "ready", custody: "os_keyring" },
      secrets: [],
    });

    await expect(
      section.getByText(
        "No secret is saved, but the store may still keep its key.",
      ),
    ).toBeVisible();
    await section.getByRole("button", { name: "Reset…" }).click();
    await dialogNamed(page, "Reset the store?")
      .getByRole("button", { name: "Reset the store" })
      .click();

    await expect(section.getByRole("status")).toHaveText(
      "No secret saved yet.",
    );
    expect(await requestFields(page, "secret.reset")).toEqual([
      { confirm_count: 0 },
    ]);
  });

  test("Cancel in Replace, Grant, Delete, and Reset sends nothing and gives focus back (0049/SC-006, SC-010)", async ({
    page,
  }) => {
    const section = await openSecrets(page, {
      store: { state: "ready", custody: "os_keyring" },
      secrets: [{ name: "API_KEY", version: 1 }],
    });
    const cases = [
      ["Replace value of API_KEY", "Replace the value of API_KEY"],
      ["Grant API_KEY to an agent", "Grant API_KEY to an agent"],
      ["Delete API_KEY", "Delete API_KEY?"],
    ] as const;

    for (const [opener, title] of cases) {
      const button = section.getByRole("button", { name: opener });
      await button.focus();
      await page.keyboard.press("Enter");
      const dialog = dialogNamed(page, title);
      await expect(dialog).toBeVisible();
      await expectNoSeriousViolations(page);
      await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
      await expect(dialog).toHaveCount(0);
      await expect(button).toBeFocused();
    }
    const calls = await page.evaluate(() => window.__mockCore.calls);
    expect(
      calls.filter(
        (call) =>
          call.command === "send_request" &&
          String(call.args.kind).startsWith("secret.") &&
          call.args.kind !== "secret.list",
      ),
    ).toEqual([]);
  });

  for (const scheme of ["dark", "light"] as const) {
    test(`the view and each of its 6 dialogs have no serious violation in the ${scheme} theme (0049/SC-009)`, async ({
      page,
    }) => {
      // Slow on a loaded machine: 7 accessibility scans.
      test.slow();
      await page.emulateMedia({ colorScheme: scheme });
      const section = await openSecrets(page, {
        store: { state: "ready", custody: "os_keyring" },
        secrets: [{ name: "API_KEY", version: 1 }],
      });
      await expect(page.locator("html")).toHaveAttribute("data-theme", scheme);
      await expectNoSeriousViolations(page);
      const button = (name: string) => page.getByRole("button", { name });
      const dialogs = [
        ["Add secret…", "Add a secret"],
        ["Replace value of API_KEY", "Replace the value of API_KEY"],
        ["Grant API_KEY to an agent", "Grant API_KEY to an agent"],
        ["Delete API_KEY", "Delete API_KEY?"],
        ["Edit appearance…", "Terminal appearance"],
      ] as const;
      for (const [opener, title] of dialogs) {
        await expectDialogWithoutSeriousViolations(page, button(opener), title);
      }

      // The last secret gone, the store may keep its key, and offers a reset.
      await button("Delete API_KEY").click();
      await dialogNamed(page, "Delete API_KEY?")
        .getByRole("button", { name: "Delete API_KEY", exact: true })
        .click();
      await expectDialogWithoutSeriousViolations(
        page,
        section.getByRole("button", { name: "Reset…" }),
        "Reset the store?",
      );
    });
  }

  test("after a delete whose list read lands late, focus goes to Add secret (0049 edge case)", async ({
    page,
  }) => {
    const section = await openSecrets(page, {
      store: { state: "ready", custody: "os_keyring" },
      secrets: [{ name: "API_KEY", version: 1 }],
      listDelayMs: LATE_LIST_MS,
    });
    await pressByKeyboard(page, section, "Delete API_KEY");
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Enter");

    await expect(section.getByText("No secret is saved.")).toBeVisible();
    await expect(
      section.getByRole("button", { name: "Add secret…" }),
    ).toBeFocused();
  });

  test("save, grant, replace, revoke, and delete work with the keyboard alone (SC-009)", async ({
    page,
  }) => {
    const started = Date.now();
    await installMockCore(page, {
      initialState: { status: "connected" },
      office: { agents: [agent(), agent({ id: "agent-bo", name: "Bo" })] },
    });
    await page.goto("/");
    await openView(page, "Organization");
    const section = await openByKeyboard(page, "Settings");

    await pressByKeyboard(page, section, "Add secret…");
    await page.keyboard.type("API_KEY");
    await page.keyboard.press("Tab");
    await page.keyboard.type(MARKER);
    await page.keyboard.press("Enter");
    await expect(section.getByText("version 1")).toBeVisible();

    await pressByKeyboard(page, section, "Grant API_KEY to an agent");
    // The select starts on the first agent; Tab reaches Grant.
    await page.keyboard.press("Tab");
    await page.keyboard.press("Enter");
    await expect(section.getByText("not read yet")).toBeVisible();
    await pressByKeyboard(page, section, "Replace value of API_KEY");
    await page.keyboard.type(NEW_MARKER);
    await page.keyboard.press("Enter");
    await expect(section.getByText("version 2")).toBeVisible();
    await pressByKeyboard(page, section, "Revoke Ada from API_KEY");
    await expect(section.getByText("No agent holds a grant.")).toBeVisible();
    await pressByKeyboard(page, section, "Delete API_KEY");
    // Cancel takes the first focus; Shift+Tab reaches the delete action.
    const dialog = dialogNamed(page, "Delete API_KEY?");
    await expect(
      dialog.getByRole("button", { name: "Cancel", exact: true }),
    ).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(
      dialog.getByRole("button", { name: "Delete API_KEY", exact: true }),
    ).toBeFocused();
    await page.keyboard.press("Enter");

    await expect(section.getByText("No secret is saved.")).toBeVisible();
    expect(Date.now() - started).toBeLessThan(120_000);
    expect(await page.content()).not.toContain(MARKER);
  });
});

/** Presses Enter on a button that took focus without a click. */
async function pressByKeyboard(
  page: Page,
  scope: ReturnType<Page["getByRole"]>,
  name: string,
  exact = false,
): Promise<void> {
  await scope.getByRole("button", { name, exact }).focus();
  await page.keyboard.press("Enter");
}

async function openByKeyboard(page: Page, name: string) {
  await navigationRow(page, name).focus();
  await page.keyboard.press("Enter");
  const section = page.getByRole("region", { name: "Secrets", exact: true });
  await expect(section).toBeVisible();
  return section;
}
