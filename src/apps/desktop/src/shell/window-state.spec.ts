// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient } from "../core/api";
import { readLastView } from "../modules/notification";
import {
  closeFileTab,
  closeView,
  forgetMissingAgent,
  initialWindowState,
  openAgent,
  openFileTab,
  openView,
  openWorkspaceTab,
  restoreWindowState,
  selectAgent,
  selectPlace,
  isDetailShown,
  setCardPageShown,
  setHasDetail,
  setLayoutMode,
  setSearch,
  setStatusFilter,
  setUnsavedSettings,
  showAgentTab,
  showDetail,
  showMiddleRegion,
  terminalAgentId,
  toLastView,
  useAgent,
  moveFileTab,
  moveViewTab,
  MIDDLE_VIEWS,
} from "./window-state";

describe("window state views", () => {
  test("starts on Office with only the Office tab", () => {
    const state = initialWindowState();
    expect(state.middleView).toBe("office");
    expect(state.openTabs).toEqual(["office"]);
    expect(state.lastBrowseView).toBe("office");
  });

  test("opening a view adds its tab in navigation order", () => {
    let state = openView(initialWindowState(), "settings");
    state = openView(state, "tasks");
    state = openView(state, "organization");
    expect(state.openTabs).toEqual([
      "office",
      "organization",
      "tasks",
      "settings",
    ]);
    expect(state.middleView).toBe("organization");
  });

  test("activating a row of an open tab adds no tab", () => {
    const opened = openView(
      openView(initialWindowState(), "tasks"),
      "templates",
    );
    const shown = openView(opened, "tasks");
    expect(shown.openTabs).toEqual(opened.openTabs);
    expect(shown.middleView).toBe("tasks");
  });

  test("closing the shown tab shows Office", () => {
    const state = openView(
      openView(initialWindowState(), "organization"),
      "tasks",
    );
    const closed = closeView(state, "tasks");
    expect(closed.openTabs).toEqual(["office", "organization"]);
    expect(closed.middleView).toBe("office");
    expect(closed.lastBrowseView).toBe("office");
  });

  test("closing another tab keeps the shown view", () => {
    const state = openView(
      openView(initialWindowState(), "tasks"),
      "templates",
    );
    const closed = closeView(state, "tasks");
    expect(closed.middleView).toBe("templates");
    expect(closed.openTabs).toEqual(["office", "templates"]);
  });

  test("Office cannot be closed", () => {
    const state = openView(initialWindowState(), "tasks");
    expect(closeView(state, "office")).toBe(state);
  });

  test("closing a view without a tab changes nothing", () => {
    const state = initialWindowState();
    expect(closeView(state, "tasks")).toBe(state);
  });

  test("lastBrowseView follows the last of Office and Organization", () => {
    let state = openView(initialWindowState(), "organization");
    expect(state.lastBrowseView).toBe("organization");
    state = openView(state, "tasks");
    expect(state.lastBrowseView).toBe("organization");
    state = openView(state, "office");
    expect(state.lastBrowseView).toBe("office");
  });
});

describe("window state agents", () => {
  const base = openView(initialWindowState(), "tasks");

  test("openAgent selects, shows the Terminal tab, and keeps the view", () => {
    const state = showAgentTab(base, "settings");
    const origin = { kind: "desk", id: "agent-ada" };
    const opened = openAgent(state, "agent-ada", origin);
    expect(opened.selectedAgentId).toBe("agent-ada");
    expect(opened.agentTab).toBe("terminal");
    expect(opened.origin).toBe(origin);
    expect(opened.middleView).toBe("tasks");
  });

  test("openAgent without an origin clears the old one", () => {
    const withOrigin = openAgent(base, "a", { kind: "row", id: "a" });
    expect(openAgent(withOrigin, "b").origin).toBeNull();
  });

  test("a selection keeps the focus where it is, and opening or showing a tab wants the terminal focus", () => {
    const selected = selectAgent(base, "a");
    expect(selected.shouldFocusTerminal).toBe(false);
    expect(openAgent(selected, "a").shouldFocusTerminal).toBe(true);
    expect(showAgentTab(selected, "terminal").shouldFocusTerminal).toBe(true);
  });

  test("selectAgent leaves the tab and the origin alone", () => {
    const origin = { kind: "row", id: "a" };
    const state = showAgentTab(openAgent(base, "a", origin), "details");
    const selected = selectAgent(state, "b");
    expect(selected.selectedAgentId).toBe("b");
    expect(selected.agentTab).toBe("details");
    expect(selected.origin).toBe(origin);
  });

  test("a deleted agent leaves no selection", () => {
    const state = openAgent(base, "gone", { kind: "row", id: "gone" });
    const cleared = forgetMissingAgent(state, ["a", "b"]);
    expect(cleared.selectedAgentId).toBeNull();
    expect(cleared.origin).toBeNull();
  });

  test("an archived agent stays selected and drops its unsaved settings", () => {
    const state = { ...selectAgent(base, "a"), hasUnsavedSettings: true };
    const kept = forgetMissingAgent(state, [], ["a"]);
    expect(kept.selectedAgentId).toBe("a");
    expect(kept.hasUnsavedSettings).toBe(false);
  });

  test("a present agent stays selected", () => {
    const state = selectAgent(base, "a");
    expect(forgetMissingAgent(state, ["a"])).toBe(state);
  });

  test("only a selected agent on the Terminal tab is the terminal agent", () => {
    expect(terminalAgentId(base)).toBeNull();
    const opened = openAgent(base, "a");
    expect(terminalAgentId(opened)).toBe("a");
    expect(terminalAgentId(showAgentTab(opened, "details"))).toBeNull();
    expect(terminalAgentId(showAgentTab(opened, "terminal"))).toBe("a");
  });

  test("selecting without opening on the Details tab shows no terminal", () => {
    const state = selectAgent(showAgentTab(base, "details"), "a");
    expect(terminalAgentId(state)).toBeNull();
  });

  test("the search is kept in the state", () => {
    expect(setSearch(base, "ada").search).toBe("ada");
  });
});

describe("window state and the last view", () => {
  const PROJECTS = ["p-site"];
  const AGENTS = ["agent-ada"];
  const stored = {
    project: "p-site",
    agent: "agent-ada",
    terminal_open: true,
    view: "organization" as const,
    agent_tab: "details" as const,
    scene_check: {
      result: "unavailable" as const,
      reason: "too_slow" as const,
      app_version: "1.0.0",
    },
    tab_order: null,
  };

  test("a stored view restores the view, the tab, and the agent", () => {
    const state = restoreWindowState(stored, PROJECTS, AGENTS);
    expect(state.middleView).toBe("organization");
    expect(state.openTabs).toEqual(["office", "organization"]);
    expect(state.lastBrowseView).toBe("organization");
    expect(state.agentTab).toBe("details");
    expect(state.selectedAgentId).toBe("agent-ada");
  });

  test.each(["agents", "team", "panel"])(
    "a last view stored as %s restores Organization as the browse view (0040)",
    async (storedView) => {
      const client = {
        sendRequest: async () => ({
          value: JSON.stringify({
            project: null,
            agent: null,
            terminal_open: false,
            view: storedView,
          }),
        }),
      } as unknown as CoreClient;
      const parsed = await readLastView(client);
      if (parsed === null) throw new Error("The stored view was not parsed.");
      const state = restoreWindowState(parsed, PROJECTS, AGENTS);
      expect(state.middleView).toBe("organization");
      expect(state.lastBrowseView).toBe("organization");
    },
  );

  test("a stored view restores the check result (0051)", () => {
    const state = restoreWindowState(stored, PROJECTS, AGENTS);
    expect(state.sceneCheck).toEqual(stored.scene_check);
    expect(toLastView(state, null).scene_check).toEqual(stored.scene_check);
  });

  test("a style that an earlier version stored restores the same state, and the next store drops it (0070/FR-001)", async () => {
    const restoredFrom = async (extra: Record<string, unknown>) => {
      const client = {
        sendRequest: async () => ({
          value: JSON.stringify({ ...stored, ...extra }),
        }),
      } as unknown as CoreClient;
      const parsed = await readLastView(client);
      if (parsed === null) throw new Error("The stored view was not parsed.");
      return restoreWindowState(parsed, PROJECTS, AGENTS);
    };
    const withoutStyle = await restoredFrom({});
    for (const legacy of ["flat", "isometric", "3d", 1, {}]) {
      const state = await restoredFrom({ office_style: legacy });
      expect(state).toEqual(withoutStyle);
      expect(toLastView(state, "p-site")).not.toHaveProperty("office_style");
    }
  });

  test("a later write of another field keeps the check result", () => {
    const later = showAgentTab(
      openView(restoreWindowState(stored, PROJECTS, AGENTS), "tasks"),
      "details",
    );
    expect(toLastView(later, null)).toMatchObject({
      agent_tab: "details",
      scene_check: stored.scene_check,
    });
  });

  test("a deleted agent and a deleted project restore no selection", () => {
    const state = restoreWindowState(
      { ...stored, project: "p-gone", agent: "agent-gone" },
      PROJECTS,
      AGENTS,
    );
    expect(state.selectedAgentId).toBeNull();
  });

  test("the stored value has the last browse view and the tab", () => {
    const state = showAgentTab(
      selectAgent(openView(initialWindowState(), "organization"), "a"),
      "details",
    );
    expect(toLastView(openView(state, "tasks"), "p-site")).toEqual({
      project: "p-site",
      agent: "a",
      terminal_open: false,
      view: "organization",
      agent_tab: "details",
      scene_check: null,
      tab_order: [...MIDDLE_VIEWS],
    });
  });

  test("a stored tab order places the restored tabs and a view opened later (0082/FR-007)", () => {
    const state = restoreWindowState(
      { ...stored, tab_order: ["settings", "organization", "office"] },
      PROJECTS,
      AGENTS,
    );
    expect(state.openTabs).toEqual(["organization", "office"]);
    expect(openView(state, "settings").openTabs).toEqual([
      "settings",
      "organization",
      "office",
    ]);
    expect(openView(state, "tasks").openTabs).toEqual([
      "organization",
      "office",
      "tasks",
    ]);
  });

  test("a moved tab is stored as the tab order (0082/FR-007)", () => {
    const opened = openView(openView(initialWindowState(), "tasks"), "about");
    const moved = moveViewTab(opened, "about", 0);
    expect(toLastView(moved, null).tab_order?.slice(0, 3)).toEqual([
      "about",
      "office",
      "organization",
    ]);
  });

  test("terminal_open is true when the tab is the terminal", () => {
    const state = openAgent(initialWindowState(), "a");
    expect(toLastView(state, null).terminal_open).toBe(true);
    expect(toLastView(state, null).agent_tab).toBe("terminal");
  });
});

describe("window state regions", () => {
  test("opening an agent shows the agent region, and a view or Back shows the middle", () => {
    const opened = openAgent(initialWindowState(), "a");
    expect(opened.shownRegion).toBe("agent");
    expect(selectAgent(initialWindowState(), "a").shownRegion).toBe("middle");
    expect(showMiddleRegion(opened).shownRegion).toBe("middle");
    expect(openView(opened, "tasks").shownRegion).toBe("middle");
  });

  test("opening an agent after showing the view keeps the agent region shown", () => {
    const shown = openView(initialWindowState(), "organization");
    expect(openAgent(shown, "a").shownRegion).toBe("agent");
  });

  test("a terminal that shows only in the middle region of one region is not shown", () => {
    const opened = openAgent(initialWindowState(), "a");
    const oneRegion = setLayoutMode(opened, "one");
    expect(terminalAgentId(oneRegion)).toBe("a");
    expect(terminalAgentId(showMiddleRegion(oneRegion))).toBeNull();
    expect(
      terminalAgentId(showMiddleRegion(setLayoutMode(opened, "icons"))),
    ).toBe("a");
  });

  test("a terminal behind the card page is not shown (0104/SC-014)", () => {
    const opened = openAgent(initialWindowState(), "a");
    const behindCard = setCardPageShown(opened, true);
    expect(terminalAgentId(behindCard)).toBeNull();
    expect(terminalAgentId(setCardPageShown(behindCard, false))).toBe("a");
  });
});

describe("file tabs", () => {
  const readme = { kind: "file" as const, agentId: "a", path: "README.md" };
  const main = { kind: "file" as const, agentId: "a", path: "src/main.rs" };

  test("opening a file adds its tab and shows it in the middle region", () => {
    const state = openFileTab(openAgent(initialWindowState(), "a"), readme);
    expect(state.fileTabs).toEqual([readme]);
    expect(state.shownFileTab).toEqual(readme);
    expect(state.shownRegion).toBe("middle");
  });

  test("opening the same file again shows its tab and adds no other", () => {
    let state = openFileTab(initialWindowState(), readme);
    state = openFileTab(state, main);
    state = openFileTab(state, { ...readme });
    expect(state.fileTabs).toEqual([readme, main]);
    expect(state.shownFileTab).toEqual(readme);
  });

  test("the same path of another agent is another tab", () => {
    const state = openFileTab(openFileTab(initialWindowState(), readme), {
      kind: "file",
      agentId: "b",
      path: "README.md",
    });
    expect(state.fileTabs).toHaveLength(2);
  });

  test("showing a view hides the file tab and keeps it open", () => {
    const state = openView(openFileTab(initialWindowState(), readme), "tasks");
    expect(state.shownFileTab).toBeNull();
    expect(state.fileTabs).toEqual([readme]);
  });

  test("closing the shown file tab shows the middle view again", () => {
    const opened = openFileTab(openView(initialWindowState(), "tasks"), readme);
    const closed = closeFileTab(opened, readme);
    expect(closed.fileTabs).toEqual([]);
    expect(closed.shownFileTab).toBeNull();
    expect(closed.middleView).toBe("tasks");
  });

  test("closing a file tab that is not shown keeps the shown one", () => {
    const state = openFileTab(openFileTab(initialWindowState(), readme), main);
    expect(closeFileTab(state, readme).shownFileTab).toEqual(main);
  });

  test("a deleted agent's file tabs close", () => {
    const state = openFileTab(openFileTab(initialWindowState(), readme), {
      kind: "file",
      agentId: "gone",
      path: "x.md",
    });
    const cleared = forgetMissingAgent(state, ["a"]);
    expect(cleared.fileTabs).toEqual([readme]);
    expect(cleared.shownFileTab).toBeNull();
  });

  test("file tabs are never stored", () => {
    const state = openFileTab(initialWindowState(), readme);
    expect(Object.keys(toLastView(state, null))).not.toContain("fileTabs");
  });
});

describe("window state selected item (0040/FR-003, D10)", () => {
  const team = { kind: "team" as const, id: "team-web" };

  test("a selected team takes the place of the selected agent and shows the agent region", () => {
    const state = selectPlace(
      openAgent(initialWindowState(), "agent-ada"),
      team,
    );
    expect(state.selectedPlace).toEqual(team);
    expect(state.selectedAgentId).toBeNull();
    expect(state.shownRegion).toBe("agent");
    expect(terminalAgentId(state)).toBeNull();
  });

  test("opening or selecting an agent drops the selected team or project", () => {
    const placed = selectPlace(initialWindowState(), team);
    expect(openAgent(placed, "agent-ada").selectedPlace).toBeNull();
    expect(selectAgent(placed, "agent-ada").selectedPlace).toBeNull();
  });

  test("a selected team or project is not stored", () => {
    const state = selectPlace(initialWindowState(), {
      kind: "project",
      id: "project-docs",
    });
    const stored = toLastView(state, null);
    expect(stored.agent).toBeNull();
    expect(JSON.stringify(stored)).not.toContain("project-docs");
  });

  test("the status filter is per window and not stored", () => {
    const state = setStatusFilter(initialWindowState(), "running");
    expect(state.statusFilter).toBe("running");
    expect(initialWindowState().statusFilter).toBe("all");
    expect(JSON.stringify(toLastView(state, null))).not.toContain("running");
  });
});

describe("the agent and the detail of an item (0107/FR-009)", () => {
  const emptyView = openView(initialWindowState(), "needs-you");

  test("an item that arrives takes no place from an agent in use", () => {
    expect(isDetailShown(setHasDetail(emptyView, true))).toBe(true);
    expect(isDetailShown(setHasDetail(useAgent(emptyView), true))).toBe(false);
  });

  test("the region under a shown detail counts as no use of the agent", () => {
    const covered = setHasDetail(emptyView, true);
    expect(useAgent(covered)).toBe(covered);
  });

  test("an item that the person shows takes the place again", () => {
    const inUse = setHasDetail(useAgent(emptyView), true);
    expect(isDetailShown(showDetail(inUse))).toBe(true);
  });
});

describe("window state unsaved settings", () => {
  test("keeps whether the Settings tab has unsaved changes, and the same state when nothing changes", () => {
    const dirty = setUnsavedSettings(initialWindowState(), true);

    expect(dirty.hasUnsavedSettings).toBe(true);
    expect(setUnsavedSettings(dirty, true)).toBe(dirty);
    expect(setUnsavedSettings(dirty, false).hasUnsavedSettings).toBe(false);
  });

  test("a selected team or project drops the unsaved settings, which leave with the agent's tabs", () => {
    const dirty = setUnsavedSettings(
      openAgent(initialWindowState(), "agent-ada"),
      true,
    );

    expect(
      selectPlace(dirty, { kind: "team", id: "team-web" }).hasUnsavedSettings,
    ).toBe(false);
  });

  test("a deleted selected agent takes its unsaved settings with it", () => {
    const dirty = setUnsavedSettings(
      openAgent(initialWindowState(), "agent-ada"),
      true,
    );

    expect(forgetMissingAgent(dirty, []).hasUnsavedSettings).toBe(false);
    expect(forgetMissingAgent(dirty, ["agent-ada"]).hasUnsavedSettings).toBe(
      true,
    );
  });
});

describe("moving tabs (0082)", () => {
  const FIRST = { kind: "file" as const, agentId: "a", path: "one.md" };
  const SECOND = { kind: "file" as const, agentId: "a", path: "two.md" };
  const opened = ["tasks", "settings"].reduce(
    (state, view) => openView(state, view as "tasks" | "settings"),
    initialWindowState(),
  );

  test("a view tab moves into its slot and the shown view stays", () => {
    const moved = moveViewTab(opened, "settings", 1);
    expect(moved.openTabs).toEqual(["office", "settings", "tasks"]);
    expect(moved.middleView).toBe("settings");
  });

  test("a view opened after a move takes its place by the tab order", () => {
    const moved = moveViewTab(opened, "settings", 0);
    expect(openView(moved, "organization").openTabs).toEqual([
      "settings",
      "office",
      "organization",
      "tasks",
    ]);
  });

  test("a closed view keeps its place in the tab order", () => {
    const moved = moveViewTab(opened, "settings", 0);
    const reopened = openView(closeView(moved, "settings"), "settings");
    expect(reopened.openTabs).toEqual(["settings", "office", "tasks"]);
  });

  test("a view tab that is not open, or a slot that changes nothing, keeps the state", () => {
    expect(moveViewTab(opened, "about", 0)).toBe(opened);
    expect(moveViewTab(opened, "tasks", 2).openTabs).toEqual(opened.openTabs);
  });

  test("a file tab moves among the file tabs and the shown file stays", () => {
    const withFiles = openFileTab(openFileTab(opened, FIRST), SECOND);
    const moved = moveFileTab(withFiles, SECOND, 0);
    expect(moved.fileTabs).toEqual([SECOND, FIRST]);
    expect(moved.shownFileTab).toEqual(SECOND);
    expect(moved.openTabs).toEqual(withFiles.openTabs);
    expect(
      moveFileTab(withFiles, { kind: "file", agentId: "b", path: "x" }, 0),
    ).toBe(withFiles);
  });
});

describe("workspace tabs (0091/FR-001, FR-002, PB-4)", () => {
  const readme = { kind: "file" as const, agentId: "a", path: "README.md" };
  const workspaceOfA = { kind: "workspace" as const, agentId: "a" };
  const workspaceOfB = { kind: "workspace" as const, agentId: "b" };

  test("opening it adds one tab at the front and shows it", () => {
    const withFile = openFileTab(initialWindowState(), readme);
    const state = openWorkspaceTab(withFile, "a");
    expect(state.fileTabs).toEqual([workspaceOfA, readme]);
    expect(state.shownFileTab).toEqual(workspaceOfA);
    expect(state.shownRegion).toBe("middle");
  });

  test("opening it again shows the same tab and adds none", () => {
    const hidden = openView(
      openWorkspaceTab(initialWindowState(), "a"),
      "tasks",
    );
    const again = openWorkspaceTab(hidden, "a");
    expect(again.fileTabs).toEqual([workspaceOfA]);
    expect(again.shownFileTab).toEqual(workspaceOfA);
  });

  test("the tab of a second agent goes before the open file tabs", () => {
    const withFile = openFileTab(
      openWorkspaceTab(initialWindowState(), "a"),
      readme,
    );
    const state = openWorkspaceTab(withFile, "b");
    expect(state.fileTabs).toEqual([workspaceOfB, workspaceOfA, readme]);
  });

  test("it moves only inside the file group", () => {
    const state = openFileTab(
      openWorkspaceTab(initialWindowState(), "a"),
      readme,
    );
    const moved = moveFileTab(state, workspaceOfA, 2);
    expect(moved.fileTabs).toEqual([readme, workspaceOfA]);
    expect(moved.openTabs).toEqual(state.openTabs);
  });

  test("closing the shown one shows the middle view again", () => {
    const opened = openWorkspaceTab(
      openView(initialWindowState(), "tasks"),
      "a",
    );
    const closed = closeFileTab(opened, workspaceOfA);
    expect(closed.fileTabs).toEqual([]);
    expect(closed.shownFileTab).toBeNull();
    expect(closed.middleView).toBe("tasks");
  });

  test("it closes with a deleted agent and with an archived agent", () => {
    const state = openWorkspaceTab(
      openWorkspaceTab(initialWindowState(), "a"),
      "b",
    );
    expect(forgetMissingAgent(state, ["a"]).fileTabs).toEqual([workspaceOfA]);
    const archived = forgetMissingAgent(state, ["a"], ["b"]);
    expect(archived.fileTabs).toEqual([workspaceOfA]);
    expect(archived.shownFileTab).toBeNull();
  });

  test("it is never stored", () => {
    const state = openWorkspaceTab(initialWindowState(), "a");
    expect(JSON.stringify(toLastView(state, null))).not.toContain("workspace");
  });

  test("selecting another agent leaves it bound to its agent", () => {
    const opened = openWorkspaceTab(
      selectAgent(initialWindowState(), "a"),
      "a",
    );
    const state = selectAgent(opened, "b");
    expect(state.fileTabs).toEqual([workspaceOfA]);
    expect(state.shownFileTab).toEqual(workspaceOfA);
  });
});
