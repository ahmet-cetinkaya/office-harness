// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  closeFileTab,
  closeView,
  forgetMissingAgent,
  initialWindowState,
  openAgent,
  openFileTab,
  openView,
  restoreWindowState,
  selectAgent,
  setLayoutMode,
  setSearch,
  showAgentTab,
  showMiddleRegion,
  terminalAgentId,
  toLastView,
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
    state = openView(state, "agents");
    expect(state.openTabs).toEqual(["office", "agents", "tasks", "settings"]);
    expect(state.middleView).toBe("agents");
  });

  test("activating a row of an open tab adds no tab", () => {
    const opened = openView(openView(initialWindowState(), "tasks"), "team");
    const shown = openView(opened, "tasks");
    expect(shown.openTabs).toEqual(opened.openTabs);
    expect(shown.middleView).toBe("tasks");
  });

  test("closing the shown tab shows Office", () => {
    const state = openView(openView(initialWindowState(), "agents"), "tasks");
    const closed = closeView(state, "tasks");
    expect(closed.openTabs).toEqual(["office", "agents"]);
    expect(closed.middleView).toBe("office");
    expect(closed.lastBrowseView).toBe("office");
  });

  test("closing another tab keeps the shown view", () => {
    const state = openView(openView(initialWindowState(), "tasks"), "team");
    const closed = closeView(state, "tasks");
    expect(closed.middleView).toBe("team");
    expect(closed.openTabs).toEqual(["office", "team"]);
  });

  test("Office cannot be closed", () => {
    const state = openView(initialWindowState(), "tasks");
    expect(closeView(state, "office")).toBe(state);
  });

  test("closing a view without a tab changes nothing", () => {
    const state = initialWindowState();
    expect(closeView(state, "tasks")).toBe(state);
  });

  test("lastBrowseView follows the last of Office and Agents", () => {
    let state = openView(initialWindowState(), "agents");
    expect(state.lastBrowseView).toBe("agents");
    state = openView(state, "tasks");
    expect(state.lastBrowseView).toBe("agents");
    state = openView(state, "office");
    expect(state.lastBrowseView).toBe("office");
  });
});

describe("window state agents", () => {
  const base = openView(initialWindowState(), "tasks");

  test("openAgent selects, shows the Terminal tab, and keeps the view", () => {
    const state = showAgentTab(base, "files");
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
    view: "agents" as const,
    agent_tab: "files" as const,
    office_style: "flat" as const,
    scene_check: {
      result: "unavailable" as const,
      reason: "too_slow" as const,
      app_version: "1.0.0",
    },
  };

  test("a stored view restores the view, the tab, and the agent", () => {
    const state = restoreWindowState(stored, PROJECTS, AGENTS);
    expect(state.middleView).toBe("agents");
    expect(state.openTabs).toEqual(["office", "agents"]);
    expect(state.lastBrowseView).toBe("agents");
    expect(state.agentTab).toBe("files");
    expect(state.selectedAgentId).toBe("agent-ada");
  });

  test("a stored view restores the office style and the check result (0051)", () => {
    const state = restoreWindowState(stored, PROJECTS, AGENTS);
    expect(state.officeStyle).toBe("flat");
    expect(state.sceneCheck).toEqual(stored.scene_check);
    expect(toLastView(state, null).office_style).toBe("flat");
    expect(toLastView(state, null).scene_check).toEqual(stored.scene_check);
  });

  test("a later write of another field keeps the style and the check result", () => {
    const later = showAgentTab(
      openView(restoreWindowState(stored, PROJECTS, AGENTS), "tasks"),
      "details",
    );
    expect(toLastView(later, null)).toMatchObject({
      agent_tab: "details",
      office_style: "flat",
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
      selectAgent(openView(initialWindowState(), "agents"), "a"),
      "details",
    );
    expect(toLastView(openView(state, "tasks"), "p-site")).toEqual({
      project: "p-site",
      agent: "a",
      terminal_open: false,
      view: "agents",
      agent_tab: "details",
      office_style: "isometric",
      scene_check: null,
    });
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
    const shown = openView(initialWindowState(), "agents");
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
});

describe("file tabs", () => {
  const readme = { agentId: "a", path: "README.md" };
  const main = { agentId: "a", path: "src/main.rs" };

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
