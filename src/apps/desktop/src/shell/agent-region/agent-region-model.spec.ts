// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent } from "../../modules/agent";
import {
  cutText,
  LINE_TEXT_LIMIT,
  programOf,
  regionViewOf,
  tabAfterKey,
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

describe("regionViewOf", () => {
  test("nothing chosen is the empty state", () => {
    expect(regionViewOf([agent("a")], null, null)).toEqual({ kind: "empty" });
  });

  test("a selected agent that exists is shown", () => {
    const ada = agent("a");
    expect(regionViewOf([ada], "a", { id: "a", name: "Ada" })).toEqual({
      kind: "selected",
      agent: ada,
    });
  });

  test("a remembered agent that left the office was deleted", () => {
    expect(regionViewOf([agent("b")], null, { id: "a", name: "Ada" })).toEqual({
      kind: "deleted",
      name: "Ada",
    });
  });

  test("a remembered agent that still exists is not deleted", () => {
    expect(regionViewOf([agent("a")], null, { id: "a", name: "Ada" })).toEqual({
      kind: "empty",
    });
  });
});

describe("tabAfterKey", () => {
  test("arrows wrap around and Home and End go to the ends", () => {
    expect(tabAfterKey("terminal", "ArrowRight")).toBe("details");
    expect(tabAfterKey("terminal", "ArrowLeft")).toBe("files");
    expect(tabAfterKey("files", "ArrowRight")).toBe("terminal");
    expect(tabAfterKey("details", "Home")).toBe("terminal");
    expect(tabAfterKey("details", "End")).toBe("files");
  });

  test("other keys move nothing", () => {
    expect(tabAfterKey("details", "a")).toBeNull();
  });
});

describe("programOf", () => {
  test.each([
    ["claude", "claude"],
    ["/usr/bin/codex --yolo", "codex"],
    ["  gemini  ", "gemini"],
    ["C:\\tools\\opencode.exe run", "opencode.exe"],
  ])("%s gives %s", (command, program) => {
    expect(programOf(command)).toBe(program);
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
