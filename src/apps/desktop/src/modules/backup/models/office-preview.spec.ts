// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  holdsText,
  readOfficePreview,
  settingName,
  targetText,
} from "./office-preview";

// A right-to-left override and a bell: both must reach the page as symbols.
const HIDDEN = "\u202e\u0007";

const PREVIEW = {
  counts: { teams: 1, cards: 2, tasks: 3, task_sessions: 4, memory_entries: 5 },
  memory: { pinned_titles: [`Port${HIDDEN}`] },
  projects: [{ name: `Site${HIDDEN}`, folder: "/work/site" }],
  agents: [
    {
      name: `Ana${HIDDEN}`,
      command: "claude",
      working_folder: null,
      flags: [`--x${HIDDEN}`],
      env_names: ["KEY"],
      startup_prompt: `Hi${HIDDEN}`,
      holds: [{ set_by: "person", reason: `late${HIDDEN}`, since: 1 }],
      worktree_branch: null,
    },
  ],
  schedules: [
    { name: "Daily", text: `Report${HIDDEN}`, target: { agent: "Ana" } },
    {
      name: "Temp",
      text: "Go",
      target: {
        new_temp: {
          parent: "Ana",
          command: "codex",
          working_folder: "/work",
          own_worktree: true,
        },
      },
    },
  ],
  templates: [{ kind: "agent", name: "Role", body: `cmd${HIDDEN}` }],
  settings: [
    { key: "idle_sleep_minutes", value: "10" },
    { key: "agents_edit_definitions", value: "on" },
    { key: "agents_manage_schedules", value: "on" },
  ],
  warnings: [`The folder x${HIDDEN} is not absolute.`],
};

function hasHiddenCharacter(text: string): boolean {
  return [...HIDDEN].some((character) => text.includes(character));
}

describe("the office preview (FR-003)", () => {
  test("every text of the file goes through the visible-text rule", () => {
    const preview = readOfficePreview(PREVIEW);
    const texts = [
      preview.projects[0]?.name,
      preview.agents[0]?.name,
      ...(preview.agents[0]?.flags ?? []),
      preview.agents[0]?.startup_prompt,
      preview.agents[0]?.holds[0]?.reason,
      preview.schedules[0]?.text,
      preview.templates[0]?.body,
      ...preview.warnings,
      ...preview.pinned_memory_titles,
    ];
    for (const text of texts) {
      expect(typeof text).toBe("string");
      expect(hasHiddenCharacter(text ?? "")).toBe(false);
    }
  });

  test("the permission switches come first, whatever order the answer has", () => {
    const keys = readOfficePreview(PREVIEW).settings.map((item) => item.key);
    expect(keys).toEqual([
      "agents_edit_definitions",
      "agents_manage_schedules",
      "idle_sleep_minutes",
    ]);
    expect(settingName("agents_manage_schedules")).toBe(
      "Agents may manage schedules",
    );
    expect(settingName("idle_sleep_minutes")).toBe("idle sleep minutes");
  });

  test("a target reads as an agent or as a new temp with its parent", () => {
    const [agent, temp] = readOfficePreview(PREVIEW).schedules;
    expect(targetText(agent!.target)).toBe("Ana");
    expect(targetText(temp!.target)).toBe(
      "a new temp under Ana: codex in /work, own worktree",
    );
  });

  test("holds read with who set them", () => {
    expect(holdsText([])).toBe("none");
    expect(
      holdsText([
        { set_by: "person", reason: "late" },
        { set_by: "office", reason: null },
      ]),
    ).toBe("set by you: late; set by the office");
  });

  test("the memory reads as its number and its pinned titles (0100/FR-008)", () => {
    const preview = readOfficePreview(PREVIEW);
    expect(preview.counts.memory_entries).toBe(5);
    expect(preview.pinned_memory_titles).toHaveLength(1);
    expect(readOfficePreview({}).pinned_memory_titles).toEqual([]);
  });

  test("a broken answer reads as an empty preview, not a crash", () => {
    const preview = readOfficePreview("not an object");
    expect(preview.agents).toEqual([]);
    expect(preview.counts.cards).toBe(0);
  });
});
