// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import { installMockCore } from "./support/mock-core";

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

test("the panel opens again after the board, and the board is never stored as the last view (PB-7)", async ({
  page,
}) => {
  await openOffice(page);
  await page.getByRole("button", { name: "Task board", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Board" })).toBeVisible();

  await page.waitForTimeout(WRITE_WINDOW_MS);
  await page.getByRole("button", { name: "Back to the panel" }).click();
  await expect(
    page.getByRole("heading", { name: "office-harness" }),
  ).toBeVisible();

  await page.waitForTimeout(WRITE_WINDOW_MS);
  const views = await writtenViews(page);
  expect(views).not.toContain("board");
  expect(views.at(-1)).toBe("agents");
});

test("the scene opens again after the board, and the board is never stored as the last view (PB-7)", async ({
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
  await page.getByRole("button", { name: "Task board", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Board" })).toBeVisible();

  await page.waitForTimeout(WRITE_WINDOW_MS);
  await page.getByRole("button", { name: "Back to the panel" }).click();
  await page.getByRole("button", { name: "To the scene" }).click();
  await expect(
    page.getByRole("heading", { name: "Office scene" }),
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
  await page.getByRole("button", { name: "Task board", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Board" })).toBeVisible();

  await page.waitForTimeout(WRITE_WINDOW_MS);
  await page.getByLabel("Project", { exact: true }).selectOption(DOCS.id);
  await page.waitForTimeout(WRITE_WINDOW_MS);

  const written = await writtenLastViews(page);
  expect(written.at(-1)).toMatchObject({ project: DOCS.id, view: "agents" });
  expect(written.map((entry) => entry.view)).not.toContain("board");
});
