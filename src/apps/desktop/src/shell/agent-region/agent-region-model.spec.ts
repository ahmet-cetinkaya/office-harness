// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent, ArchivedAgent } from "../../modules/agent";
import { AGENT_TABS } from "../../modules/notification";
import {
  archivedTabOf,
  cutText,
  LINE_TEXT_LIMIT,
  regionViewOf,
  tabAfterKey,
  TAB_LABELS,
} from "./agent-region-model";

function agent(id: string, name = "Ada"): Agent {
  return {
    id,
    name,
    command: "claude",
    working_folder: null,
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 0,
    last_line: null,
  };
}

function archivedAgent(id: string, name = "Ada"): ArchivedAgent {
  return {
    ...agent(id, name),
    status: "stopped",
    archive: {
      at: 1,
      by: "user",
      set_id: "set",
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
}

describe("regionViewOf", () => {
  test("nothing chosen is the empty state", () => {
    expect(regionViewOf([agent("a")], [], null, null)).toEqual({
      kind: "empty",
    });
  });

  test("a selected agent that exists is shown", () => {
    const ada = agent("a");
    expect(regionViewOf([ada], [], "a", { id: "a", name: "Ada" })).toEqual({
      kind: "selected",
      agent: ada,
    });
  });

  test("a remembered agent that left the office was deleted", () => {
    expect(
      regionViewOf([agent("b")], [], null, { id: "a", name: "Ada" }),
    ).toEqual({
      kind: "deleted",
      name: "Ada",
    });
  });

  test("a remembered agent that still exists is not deleted", () => {
    expect(
      regionViewOf([agent("a")], [], null, { id: "a", name: "Ada" }),
    ).toEqual({
      kind: "empty",
    });
  });
});

describe("regionViewOf with archived agents", () => {
  test("a selected archived agent shows as archived", () => {
    const ada = archivedAgent("a");
    expect(
      regionViewOf([agent("b")], [ada], "a", { id: "a", name: "Ada" }),
    ).toEqual({ kind: "archived", agent: ada });
  });

  test("an agent that moved to the archive is not deleted", () => {
    expect(
      regionViewOf([], [archivedAgent("a")], null, { id: "a", name: "Ada" }),
    ).toEqual({ kind: "empty" });
  });

  test("a remembered agent in neither list was deleted", () => {
    expect(
      regionViewOf([], [archivedAgent("b")], null, { id: "a", name: "Ada" }),
    ).toEqual({ kind: "deleted", name: "Ada" });
  });
});

describe("archivedTabOf", () => {
  test.each([
    ["terminal", "terminal"],
    ["details", "details"],
    ["settings", "details"],
  ] as const)("%s shows as %s", (tab, shown) => {
    expect(archivedTabOf(tab)).toBe(shown);
  });
});

describe("the agent tabs", () => {
  test("are Terminal, Details, and Settings, with no Files tab", () => {
    expect([...AGENT_TABS]).toEqual(["terminal", "details", "settings"]);
    expect(Object.values(TAB_LABELS)).toEqual([
      "Terminal",
      "Details",
      "Settings",
    ]);
  });
});

describe("tabAfterKey", () => {
  test("arrows wrap around and Home and End go to the ends", () => {
    expect(tabAfterKey("terminal", "ArrowRight")).toBe("details");
    expect(tabAfterKey("terminal", "ArrowLeft")).toBe("settings");
    expect(tabAfterKey("settings", "ArrowRight")).toBe("terminal");
    expect(tabAfterKey("details", "Home")).toBe("terminal");
    expect(tabAfterKey("details", "End")).toBe("settings");
  });

  test("other keys move nothing", () => {
    expect(tabAfterKey("details", "a")).toBeNull();
  });

  test("the keys wrap inside the tabs that are given", () => {
    const tabs = ["terminal", "details"] as const;
    expect(tabAfterKey("details", "ArrowRight", tabs)).toBe("terminal");
    expect(tabAfterKey("terminal", "ArrowLeft", tabs)).toBe("details");
    expect(tabAfterKey("terminal", "End", tabs)).toBe("details");
  });
});

describe("cutText", () => {
  test("a short text stays whole", () => {
    expect(cutText("/work/ada")).toEqual({
      shown: "/work/ada",
      full: "/work/ada",
      isCut: false,
    });
  });

  test("a long text is cut with a visible sign and keeps its full text", () => {
    const full = "/".padEnd(LINE_TEXT_LIMIT + 20, "x");
    const cut = cutText(full);
    expect(cut.isCut).toBe(true);
    expect(cut.shown).toHaveLength(LINE_TEXT_LIMIT);
    expect(cut.shown.endsWith("\u2026")).toBe(true);
    expect(cut.full).toBe(full);
  });
});
