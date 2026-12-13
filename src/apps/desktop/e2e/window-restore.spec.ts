// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import { openAgentTab, openView, shownView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
  lastWrittenView,
  officeScene,
  openWindow,
  projectSwitcher,
} from "./support/window-fixtures";
import { chooseOption } from "./support/choice-field";

const ALPHA = { id: "project-alpha", name: "Alpha", folder: "/work/alpha" };
const BETA = { id: "project-beta", name: "Beta", folder: "/work/beta" };
const RESTORE_BUDGET_MS = 3_000;
const WRITE_BUDGET_MS = 3_000;

const OFFICE = {
  projects: [ALPHA, BETA],
  agents: [
    agent("agent-ada", "Ada", "working", { project_id: ALPHA.id }),
    agent("agent-bo", "Bo", "working", { project_id: BETA.id }),
    agent("agent-cy", "Cy", "working", { project_id: ALPHA.id }),
  ],
  board: [],
};

type BrowseView = "Office" | "Organization";
type AgentTabName = "Terminal" | "Details" | "Settings" | "Files";

/** A state to close the app in, and what the app opens with afterwards. */
interface ClosedState {
  /** The middle view showing when the app closes. */
  shown: BrowseView | "Tasks";
  /** The last of Office and Organization that showed. */
  restoredView: BrowseView;
  agentName: string;
  tab: AgentTabName;
  project: typeof ALPHA | typeof BETA | null;
}

const CLOSED_STATES: ClosedState[] = [
  {
    shown: "Organization",
    restoredView: "Organization",
    agentName: "Ada",
    tab: "Details",
    project: ALPHA,
  },
  {
    shown: "Office",
    restoredView: "Office",
    agentName: "Bo",
    tab: "Settings",
    project: BETA,
  },
  {
    shown: "Organization",
    restoredView: "Organization",
    agentName: "Cy",
    tab: "Files",
    project: null,
  },
  {
    shown: "Office",
    restoredView: "Office",
    agentName: "Ada",
    tab: "Terminal",
    project: ALPHA,
  },
  {
    shown: "Tasks",
    restoredView: "Organization",
    agentName: "Bo",
    tab: "Details",
    project: BETA,
  },
];

/** The control of an agent in the view: a desk, or a row of the tree. */
function agentControl(page: Page, view: BrowseView, agentName: string) {
  const name = new RegExp(`^${agentName},`);
  return view === "Office"
    ? officeScene(page).getByRole("button", { name })
    : page
        .getByRole("tree", { name: "Organization" })
        .getByRole("treeitem", { name });
}

/** Puts the window in the state, then waits for the write of the last view. */
async function leaveInState(page: Page, state: ClosedState): Promise<string> {
  const browse = state.shown === "Tasks" ? state.restoredView : state.shown;
  await openView(page, browse);
  if (state.project !== null) {
    await chooseOption(projectSwitcher(page), { label: state.project.name });
  }
  const control = agentControl(page, browse, state.agentName);
  await control.focus();
  await page.keyboard.press("Space");
  await openAgentTab(page, state.tab);
  if (state.shown === "Tasks") await openView(page, "Tasks");

  await expect
    .poll(async () => lastWrittenView(page), { timeout: WRITE_BUDGET_MS })
    .toMatch(
      new RegExp(
        `"agent":"agent-${state.agentName.toLowerCase()}".*"agent_tab":"${state.tab.toLowerCase()}"`,
      ),
    );
  return String(await lastWrittenView(page));
}

for (const [index, state] of CLOSED_STATES.entries()) {
  test(`0031/SC-007: closed state ${index + 1} of 5 (${state.shown}, ${state.agentName}, ${state.tab}, ${state.project?.name ?? "All projects"}) opens in that state within 3 seconds`, async ({
    page,
    context,
  }) => {
    await openWindow(page, OFFICE);
    const stored = await leaveInState(page, state);
    expect(stored).not.toContain("board");
    await page.close();

    const reopened = await context.newPage();
    const startedAt = Date.now();
    await openWindow(reopened, { ...OFFICE, lastView: stored });

    await expect(shownView(reopened, state.restoredView)).toBeVisible({
      timeout: RESTORE_BUDGET_MS,
    });
    await expect(agentHeading(reopened)).toHaveText(
      new RegExp(state.agentName),
      { timeout: RESTORE_BUDGET_MS },
    );
    await expect(
      agentRegion(reopened)
        .getByRole("tablist", { name: "Agent parts" })
        .getByRole("tab", { name: state.tab }),
    ).toHaveAttribute("aria-selected", "true", { timeout: RESTORE_BUDGET_MS });
    await expect(projectSwitcher(reopened)).toHaveAttribute(
      "data-value",
      state.project?.id ?? "",
      { timeout: RESTORE_BUDGET_MS },
    );
    expect(Date.now() - startedAt).toBeLessThan(RESTORE_BUDGET_MS);
  });
}

test("0031 edge case: a last view that names a deleted agent selects none and asks for a selection", async ({
  page,
}) => {
  await openWindow(page, {
    ...OFFICE,
    lastView: JSON.stringify({
      project: null,
      agent: "agent-gone",
      terminal_open: false,
      view: "agents",
      agent_tab: "details",
    }),
  });

  await expect(shownView(page, "Organization")).toBeVisible();
  await expect(
    agentRegion(page).getByText("Select an agent", { exact: false }),
  ).toBeVisible();
});

test("0031/US1 scenario 1: with no last view the app shows the Office view and asks for a selection", async ({
  page,
}) => {
  await openWindow(page, { ...OFFICE, lastView: null });

  await expect(shownView(page, "Office")).toBeVisible();
  await expect(
    agentRegion(page).getByText("Select an agent", { exact: false }),
  ).toBeVisible();
});
