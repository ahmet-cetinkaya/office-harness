// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import { installMockCore } from "./support/mock-core";
import { openView } from "./support/navigation";
import { chooseOption } from "./support/choice-field";

const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };
const OFFICE = {
  projects: [DOCS],
  agents: [
    {
      id: "agent-ada",
      name: "Ada",
      command: "claude",
      working_folder: "/work/ada",
      project_id: null,
      machine_id: "machine",
      status: "working" as const,
      created_at: 1_700_000_000_000,
      last_line: null,
    },
  ],
};
/** Longer than the one second write window of the last view. */
const WRITE_WINDOW_MS = 1_200;

async function openOffice(page: Page, lastView?: string): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { ...OFFICE, board: [], lastView },
  });
  await page.goto("/");
}

async function writtenLastViews(
  page: Page,
): Promise<{ view: string; project: string | null }[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "settings.set",
    )
    .map((call) =>
      JSON.parse(String((call.args.fields as { value?: string }).value)),
    );
}

async function writtenViews(page: Page): Promise<string[]> {
  return (await writtenLastViews(page)).map((written) => written.view);
}

test("the Organization view shows again after the board, and the board is never stored as the last view (PB-7)", async ({
  page,
}) => {
  await openOffice(page);
  await openView(page, "Organization");
  await openView(page, "Tasks");
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toBeVisible();

  await page.waitForTimeout(WRITE_WINDOW_MS);
  await openView(page, "Organization");
  await expect(
    page.getByRole("heading", { name: "Organization", level: 1 }),
  ).toBeVisible();

  await page.waitForTimeout(WRITE_WINDOW_MS);
  const views = await writtenViews(page);
  expect(views).not.toContain("board");
  expect(views.at(-1)).toBe("organization");
});

test("the Office view shows again after the board, and the board is never stored as the last view (PB-7)", async ({
  page,
}) => {
  await openOffice(
    page,
    JSON.stringify({
      project: null,
      agent: null,
      terminal_open: false,
      view: "scene",
    }),
  );
  await openView(page, "Tasks");
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toBeVisible();

  await page.waitForTimeout(WRITE_WINDOW_MS);
  await openView(page, "Organization");
  await openView(page, "Office");
  await expect(
    page.getByRole("heading", { name: "Office building" }),
  ).toBeVisible();

  await page.waitForTimeout(WRITE_WINDOW_MS);
  const views = await writtenViews(page);
  expect(views).not.toContain("board");
  expect(views.at(-1)).toBe("office");
});

test("a project picked in the board is stored in the last view with the view that the board was opened from (0029/FR-007)", async ({
  page,
}) => {
  await openOffice(page);
  await openView(page, "Organization");
  await openView(page, "Tasks");
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toBeVisible();

  await page.waitForTimeout(WRITE_WINDOW_MS);
  await chooseOption(page.getByLabel("Project", { exact: true }), DOCS.id);
  await page.waitForTimeout(WRITE_WINDOW_MS);

  const written = await writtenLastViews(page);
  expect(written.at(-1)).toMatchObject({
    project: DOCS.id,
    view: "organization",
  });
  expect(written.map((entry) => entry.view)).not.toContain("board");
});

for (const storedView of ["board", "tasks"]) {
  test(`a stored view named ${storedView} opens the Office view (0027/PB-7)`, async ({
    page,
  }) => {
    await openOffice(
      page,
      JSON.stringify({
        project: null,
        agent: null,
        terminal_open: false,
        view: storedView,
      }),
    );

    await expect(
      page.getByRole("region", { name: "Office building" }),
    ).toBeVisible();
    await expect(
      page.getByRole("heading", { name: "Tasks", level: 1 }),
    ).toHaveCount(0);
  });
}

test("the app opens the Organization view when the last view says agents, never the board (0027/PB-7, 0040)", async ({
  page,
}) => {
  await openOffice(
    page,
    JSON.stringify({
      project: null,
      agent: null,
      terminal_open: false,
      view: "agents",
    }),
  );

  await expect(
    page.getByRole("heading", { name: "Organization", level: 1 }),
  ).toBeVisible();
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toHaveCount(0);
});
