// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { createAgentActions } from "./agent-actions";
import {
  initialWindowState,
  openAgent,
  openView,
  selectAgent,
  setUnsavedSettings,
  showAgentTab,
  type WindowState,
} from "./window-state";

function setup(
  start: WindowState = initialWindowState(),
  next: string | null = null,
  leaveCardPage: (then: () => void) => void = (then) => then(),
) {
  let state = start;
  const calls: string[] = [];
  const shown: Array<[string, boolean]> = [];
  const asked: Array<() => void> = [];
  const waitingForFocus: Array<() => void> = [];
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
    leaveCardPage,
    leaveSettings: (leave) => {
      if (state.hasUnsavedSettings) asked.push(leave);
      else leave();
    },
    hasNextThatNeedsYou: () => next !== null,
    takeNextThatNeedsYou: () => {
      if (next !== null) calls.push(`take ${next}`);
      return next;
    },
    selectInOffice: (agentId) => calls.push(`select ${agentId}`),
    readNotifications: async (agentId) => {
      calls.push(`read ${agentId}`);
    },
    whenWindowFocused: (then) => waitingForFocus.push(then),
    showOpened: async (agentId, wasTerminalShown) => {
      shown.push([agentId, wasTerminalShown]);
    },
  });
  const focusWindow = () => waitingForFocus.splice(0).forEach((then) => then());
  return { actions, asked, calls, focusWindow, shown, state: () => state };
}

describe("open an agent", () => {
  test("shows the Terminal tab, reads the agent, and keeps the view", () => {
    const start = showAgentTab(
      openView(initialWindowState(), "tasks"),
      "settings",
    );
    const { actions, calls, shown, state } = setup(start);
    actions.open("a", { kind: "desk", id: "a" });
    expect(state().selectedAgentId).toBe("a");
    expect(state().agentTab).toBe("terminal");
    expect(state().origin).toEqual({ kind: "desk", id: "a" });
    expect(state().middleView).toBe("tasks");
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

describe("open from a system notification", () => {
  test("reads the agent only once the window has the focus", () => {
    const { actions, calls, focusWindow, state } = setup();
    actions.openFromNotification("a");
    expect(state().selectedAgentId).toBe("a");
    expect(state().agentTab).toBe("terminal");
    expect(calls).toEqual(["select a"]);

    focusWindow();
    expect(calls).toEqual(["select a", "read a"]);
  });

  test("another agent that is open by then leaves the first one unread", () => {
    const { actions, calls, focusWindow } = setup();
    actions.openFromNotification("a");
    actions.openFromNotification("b");

    focusWindow();
    expect(calls).toEqual(["select a", "select b", "read b"]);
  });

  test("another tab that shows by then leaves the agent unread", () => {
    const { actions, calls, focusWindow } = setup();
    actions.openFromNotification("a");
    actions.showTab("details");

    focusWindow();
    expect(calls).toEqual(["select a"]);
  });
});

describe("open the next that needs the user", () => {
  test("opens the agent at the top of the list", () => {
    const { actions, calls, state } = setup(initialWindowState(), "top");
    actions.openNextThatNeedsYou();
    expect(state().selectedAgentId).toBe("top");
    expect(calls).toEqual(["take top", "select top", "read top"]);
  });

  test("takes the item only once the card page is left", () => {
    let leave = () => {};
    const { actions, calls } = setup(initialWindowState(), "top", (then) => {
      leave = then;
    });
    actions.openNextThatNeedsYou();
    expect(calls).toEqual([]);

    leave();
    expect(calls).toEqual(["take top", "select top", "read top"]);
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

describe("unsaved settings of the open agent", () => {
  const unsaved = setUnsavedSettings(
    showAgentTab(selectAgent(initialWindowState(), "a"), "settings"),
    true,
  );

  test("opening or selecting another agent changes nothing before the answer", () => {
    const { actions, asked, calls, state } = setup(unsaved);
    actions.open("b");
    actions.select("b");
    expect(asked).toHaveLength(2);
    expect(state()).toEqual(unsaved);
    expect(calls).toEqual([]);

    asked[0]();
    expect(state().selectedAgentId).toBe("b");
    expect(state().hasUnsavedSettings).toBe(false);
  });

  test("the jump takes the item only after the answer", () => {
    const { actions, asked, calls } = setup(unsaved, "top");
    actions.openNextThatNeedsYou();
    expect(calls).toEqual([]);

    asked[0]();
    expect(calls).toEqual(["take top", "select top", "read top"]);
  });

  test("a jump with no item asks nothing", () => {
    const { actions, asked, state } = setup(unsaved);
    actions.openNextThatNeedsYou();
    expect(asked).toEqual([]);
    expect(state()).toEqual(unsaved);
  });

  test("selecting the open agent again asks nothing and keeps the settings", () => {
    const { actions, asked, state } = setup(unsaved);
    actions.select("a");
    expect(asked).toEqual([]);
    expect(state().hasUnsavedSettings).toBe(true);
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
    actions.showTab("settings");
    expect(calls).toEqual([]);
  });

  test("the Terminal tab with no agent reads nothing", () => {
    const { actions, calls } = setup(
      showAgentTab(initialWindowState(), "settings"),
    );
    actions.showTab("terminal");
    expect(calls).toEqual([]);
  });
});
