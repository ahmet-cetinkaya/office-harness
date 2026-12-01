// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { createAgentActions } from "./agent-actions";
import {
  initialWindowState,
  openAgent,
  openView,
  selectAgent,
  setProjectChoice,
  showAgentTab,
  type WindowState,
} from "./window-state";

function setup(
  start: WindowState = initialWindowState(),
  next: string | null = null,
) {
  let state = start;
  const calls: string[] = [];
  const shown: Array<[string, boolean]> = [];
  const actions = createAgentActions({
    window: {
      get state() {
        return state;
      },
      openAgent(agentId, origin) {
        state = openAgent(state, agentId, origin);
      },
      selectAgent(agentId) {
        state = selectAgent(state, agentId);
      },
      showAgentTab(tab) {
        state = showAgentTab(state, tab);
      },
    },
    takeNextThatNeedsYou: () => next,
    selectInOffice: (agentId) => calls.push(`select ${agentId}`),
    readNotifications: async (agentId) => {
      calls.push(`read ${agentId}`);
    },
    showOpened: async (agentId, wasTerminalShown) => {
      shown.push([agentId, wasTerminalShown]);
    },
  });
  return { actions, calls, shown, state: () => state };
}

describe("open an agent", () => {
  test("shows the Terminal tab, reads the agent, and keeps view and project", () => {
    const start = setProjectChoice(
      showAgentTab(openView(initialWindowState(), "tasks"), "files"),
      "p-site",
    );
    const { actions, calls, shown, state } = setup(start);
    actions.open("a", { kind: "desk", id: "a" });
    expect(state().selectedAgentId).toBe("a");
    expect(state().agentTab).toBe("terminal");
    expect(state().origin).toEqual({ kind: "desk", id: "a" });
    expect(state().middleView).toBe("tasks");
    expect(state().projectChoice).toBe("p-site");
    expect(calls).toEqual(["select a", "read a"]);
    expect(shown).toEqual([["a", false]]);
  });

  test("an agent whose terminal already shows is told to focus it", () => {
    const { actions, shown } = setup();
    actions.open("a");
    actions.open("a");
    expect(shown).toEqual([
      ["a", false],
      ["a", true],
    ]);
  });

  test("the same agent on another tab is not a shown terminal", () => {
    const { actions, shown } = setup();
    actions.open("a");
    actions.showTab("details");
    actions.open("a");
    expect(shown[1]).toEqual(["a", false]);
  });
});

describe("open the next that needs the user", () => {
  test("opens the agent at the top of the list", () => {
    const { actions, calls, state } = setup(initialWindowState(), "top");
    actions.openNextThatNeedsYou();
    expect(state().selectedAgentId).toBe("top");
    expect(calls).toEqual(["select top", "read top"]);
  });

  test("with no item it changes nothing", () => {
    const { actions, calls, state } = setup();
    actions.openNextThatNeedsYou();
    expect(state().selectedAgentId).toBeNull();
    expect(calls).toEqual([]);
  });
});

describe("select an agent", () => {
  test("keeps the tab, the focus, and the item", () => {
    const { actions, calls, shown, state } = setup(
      showAgentTab(initialWindowState(), "details"),
    );
    actions.select("a");
    expect(state().selectedAgentId).toBe("a");
    expect(state().agentTab).toBe("details");
    expect(calls).toEqual(["select a"]);
    expect(shown).toEqual([]);
  });
});

describe("show an agent tab", () => {
  test("the Terminal tab reads the selected agent", () => {
    const { actions, calls } = setup(
      showAgentTab(selectAgent(initialWindowState(), "a"), "details"),
    );
    actions.showTab("terminal");
    expect(calls).toEqual(["read a"]);
  });

  test("another tab reads nothing", () => {
    const { actions, calls } = setup(selectAgent(initialWindowState(), "a"));
    actions.showTab("files");
    expect(calls).toEqual([]);
  });

  test("the Terminal tab with no agent reads nothing", () => {
    const { actions, calls } = setup(
      showAgentTab(initialWindowState(), "files"),
    );
    actions.showTab("terminal");
    expect(calls).toEqual([]);
  });
});
