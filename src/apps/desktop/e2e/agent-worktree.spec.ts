// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import {
  installMockCore,
  type OfficeSeed,
  type SeededArchivedAgent,
} from "./support/mock-core";
import { tabTo } from "./support/keyboard";
import { openView, openAgentTab } from "./support/navigation";
import { chooseOption } from "./support/choice-field";
import { organizationTree, agentTreeRow } from "./support/window-fixtures";

const SERIOUS_IMPACTS = ["serious", "critical"];
const REPOSITORY = "/work/repo";
const IGNORED_FILES_NOTE =
  "Files that git ignores are removed with the worktree.";

const REPOSITORIES: OfficeSeed["repositories"] = {
  [REPOSITORY]: {
    base: "main",
    branches: ["main", "develop"],
    branchName: "office-harness/ada",
  },
};

function agent(overrides: Partial<Agent> = {}): Agent {
  return {
    id: "agent-ada",
    name: "Ada",
    command: "claude",
    working_folder: REPOSITORY,
    project_id: null,
    machine_id: "machine",
    status: "stopped",
    created_at: 1_700_000_000_000,
    last_line: null,
    ...overrides,
  };
}

function withWorktree(id: string, branch: string): Partial<Agent> {
  return {
    worktree: {
      repository: REPOSITORY,
      base: "main",
      branch,
      folder: `/data/worktrees/${id}`,
    },
  };
}

async function openOffice(page: Page, office: OfficeSeed = {}): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { repositories: REPOSITORIES, ...office },
  });
  await page.goto("/");
  await openView(page, "Organization");
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

async function pressOn(page: Page, name: string): Promise<void> {
  await page.getByRole("button", { name, exact: true }).focus();
  await page.keyboard.press("Enter");
}

async function sentFields(
  page: Page,
  kind: string,
): Promise<Record<string, unknown>[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) => call.command === "send_request" && call.args.kind === kind,
    )
    .map((call) => call.args.fields as Record<string, unknown>);
}

async function fillFormByKeyboard(page: Page, folder: string): Promise<void> {
  await pressOn(page, "New agent");
  await expect(page.getByLabel("Name", { exact: true })).toBeFocused();
  await page.keyboard.type("Ada");
  await page.keyboard.press("Tab");
  await page.keyboard.type("claude");
  await tabTo(page, page.getByLabel("Working folder", { exact: true }));
  await page.keyboard.type(folder);
}

test("the choice is not offered outside a repository", async ({ page }) => {
  await openOffice(page);
  await fillFormByKeyboard(page, "/work/plain");

  await expect
    .poll(async () => (await sentFields(page, "agent.worktree_info")).length)
    .toBeGreaterThan(0);
  await expect(page.getByLabel("Git worktree isolation")).toHaveCount(0);
  await expect(page.getByText("Untracked files such as")).toHaveCount(0);
});

test("inside a repository the choice is off and shows base, branch name, and the note", async ({
  page,
}) => {
  await openOffice(page);
  await fillFormByKeyboard(page, REPOSITORY);

  const checkbox = page.getByLabel("Git worktree isolation");
  await expect(checkbox).not.toBeChecked();
  await expect(page.getByLabel("Base")).toHaveAttribute("data-value", "main");
  await expect(page.getByText("office-harness/ada")).toBeVisible();
  await expect(
    page.getByText(
      "Untracked files such as local environment files are not copied.",
    ),
  ).toBeVisible();
  await expectNoSeriousViolations(page);

  // Off sends the old create without the new fields.
  await pressOn(page, "Create agent");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const [created] = await sentFields(page, "agent.create");
  expect(created).not.toHaveProperty("own_worktree");
});

test("turning the choice on sends the base and the branch name, and the details show the rows", async ({
  page,
}) => {
  await openOffice(page);
  await fillFormByKeyboard(page, REPOSITORY);

  await page.getByLabel("Git worktree isolation").focus();
  await page.keyboard.press("Space");
  await chooseOption(page.getByLabel("Base"), "develop");
  await pressOn(page, "Create agent");

  await expect(page.getByRole("dialog")).toHaveCount(0);
  const [created] = await sentFields(page, "agent.create");
  expect(created).toMatchObject({
    own_worktree: true,
    base: "develop",
    branch_name: "office-harness/ada",
  });
  await openAgentTab(page, "Details");
  const details = page.getByRole("region", { name: "Details" });
  await expect(details.getByText("Branch", { exact: true })).toBeVisible();
  await expect(details.getByText("office-harness/ada")).toBeVisible();
  await expect(details.getByText("develop", { exact: true })).toBeVisible();
  await expect(details.getByText("Worktree folder")).toBeVisible();
  await expectNoSeriousViolations(page);
});

/** An archived agent that keeps a worktree: only its permanent delete asks about it (0044/FR-007). */
const ARCHIVED_ADA = {
  ...agent(withWorktree("agent-ada", "office-harness/ada")),
  archive: {
    at: 1,
    by: "user",
    set_id: "set-ada",
    last_place: {
      role: null,
      parent_id: null,
      parent_name: null,
      team_id: null,
      team_name: null,
      project_id: null,
    },
  },
};

async function openArchivedAda(page: Page): Promise<void> {
  await openOffice(page, {
    agents: [],
    archivedAgents: [ARCHIVED_ADA],
    hierarchy: { ceo: null, teams: [], unassigned: [] },
    worktreeStates: { "agent-ada": { changedFiles: 3 } },
  });
}

/** Asks the permanent delete of Ada with the Delete key on her archived row. */
async function askPermanentDeleteOfAda(page: Page): Promise<void> {
  const group = organizationTree(page).getByRole("treeitem", {
    name: /^Archived,/,
  });
  if ((await group.getAttribute("aria-expanded")) === "false") {
    await group.focus();
    await page.keyboard.press("Enter");
  }
  await agentTreeRow(page, "Ada").focus();
  await page.keyboard.press("Delete");
}

test("a permanent delete asks keep or remove, keep is focused, and keeping lists the kept branch and folder", async ({
  page,
}) => {
  await openArchivedAda(page);

  await askPermanentDeleteOfAda(page);
  const dialog = page.getByRole("dialog", { name: "Delete Ada permanently?" });
  await expect(
    dialog.getByRole("button", { name: "Keep worktrees" }),
  ).toBeFocused();
  await expect(dialog).toContainText("3 changed files");
  await expect(dialog).toContainText("This cannot be undone.");
  await expect(dialog).toContainText(IGNORED_FILES_NOTE);
  await expectNoSeriousViolations(page);

  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const [sent] = await sentFields(page, "agent.delete");
  expect(sent).toMatchObject({ worktrees: "keep" });
  await expect(page.locator("[data-place-result]")).toContainText(
    "Kept branches: office-harness/ada.",
  );
  await expect(page.locator("[data-place-result]")).toContainText(
    "Kept folders: /data/worktrees/agent-ada.",
  );
});

test("removing a worktree with changes asks again with the counts, and cancel keeps it", async ({
  page,
}) => {
  await openArchivedAda(page);

  await askPermanentDeleteOfAda(page);
  await pressOn(page, "Remove worktrees");
  const dialog = page.getByRole("dialog", {
    name: "Remove worktrees with changes?",
  });
  await expect(dialog.getByRole("alert")).toContainText("Ada: 3 changed files");
  await expect(
    dialog.getByRole("button", { name: "Cancel and keep everything" }),
  ).toBeFocused();
  await expectNoSeriousViolations(page);

  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(await sentFields(page, "agent.delete")).toEqual([]);
  await expect(agentTreeRow(page, "Ada")).toBeVisible();

  await askPermanentDeleteOfAda(page);
  await pressOn(page, "Remove worktrees");
  await pressOn(page, "Remove worktrees and changes");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const [sent] = await sentFields(page, "agent.delete");
  expect(sent).toMatchObject({
    worktrees: "remove",
    confirmed_status: { "agent-ada": "hash-agent-ada-3" },
  });
  await expect(page.locator("[data-place-result]")).toContainText(
    "Deleted branches: office-harness/ada.",
  );
});

/** An agent of the archive set of Bo, with the place that its team had. */
function archivedWithWorktree(
  id: string,
  name: string,
  branch: string,
  parentId: string | null,
): SeededArchivedAgent {
  return {
    ...agent({ id, name, ...withWorktree(id, branch) }),
    archive: {
      at: 1,
      by: "user",
      set_id: "set-backend",
      last_place: {
        role: parentId === null ? "lead" : "member",
        parent_id: parentId,
        parent_name: parentId === null ? null : "Bo",
        team_id: null,
        team_name: "Backend",
        project_id: null,
      },
    },
  };
}

test("a subtree delete shows one question listing every worktree", async ({
  page,
}) => {
  // The delete of today is the permanent delete of an archived lead with its
  // archived team (0044/FR-007); the Delete key of an active row archives.
  await openOffice(page, {
    // Eve stays, so the hierarchy view is not rebuilt for an empty office.
    agents: [agent({ id: "agent-eve", name: "Eve" })],
    archivedAgents: [
      archivedWithWorktree("agent-bo", "Bo", "b-bo", null),
      archivedWithWorktree("agent-cy", "Cy", "b-cy", "agent-bo"),
      archivedWithWorktree("agent-dee", "Dee", "b-dee", "agent-bo"),
    ],
    hierarchy: {
      ceo: null,
      teams: [],
      unassigned: [{ id: "agent-eve", role: null }],
    },
    worktreeStates: {
      "agent-bo": { changedFiles: 2 },
      "agent-cy": { changedFiles: 0 },
      "agent-dee": { reachable: false },
    },
  });
  await openView(page, "Organization");
  // The Archived group starts collapsed.
  const archivedGroup = organizationTree(page).getByRole("treeitem", {
    name: /^Archived,/,
  });
  await archivedGroup.focus();
  await page.keyboard.press("Enter");
  await expect(archivedGroup).toHaveAttribute("aria-expanded", "true");
  await agentTreeRow(page, "Bo").focus();
  await page.keyboard.press("Delete");
  await expect(page.getByRole("dialog")).toHaveCount(1);
  const dialog = page.getByRole("dialog", { name: "Delete Bo permanently?" });
  await expect(dialog).toContainText("2 agents below Bo");
  await expect(dialog).toContainText("Bo, branch b-bo: 2 changed files");
  await expect(dialog).toContainText("Cy, branch b-cy: no changes");
  await expect(dialog).toContainText(
    "Dee, branch b-dee: cannot be read, will be kept",
  );
  await expect(
    dialog.getByRole("button", { name: "Keep worktrees" }),
  ).toBeFocused();
  await expectNoSeriousViolations(page);

  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const [sent] = await sentFields(page, "agent.delete");
  expect(sent).toMatchObject({
    agent_id: "agent-bo",
    include_descendants: true,
    descendant_count: 2,
    worktrees: "keep",
  });
  // The result shows above the tree, and the window's live region says it.
  // That region is an aria-live paragraph without a status role, so the old
  // role=status lookup no longer finds it.
  const result = page.locator("[data-place-result]");
  await expect(result).toContainText("Kept branches");
  await expect(result).toContainText("b-dee, b-cy, b-bo");
  await expect(
    page.locator("p[aria-live='polite']").filter({ hasText: "Kept branches" }),
  ).toContainText("b-dee, b-cy, b-bo");
});
