// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  dateFieldText,
  sinceOf,
  undoCount,
  undoGroups,
  type UndoPreview,
} from "./memory-undo";

const LEAD = { kind: "agent", id: "lead", name: "Bo" } as const;
const PREVIEW: UndoPreview = {
  writers: [],
  plan_id: "plan-1",
  archived: [
    { entry_id: "a", title: "One" },
    { entry_id: "b", title: "Two" },
  ],
  reverted: [{ entry_id: "c", title: "Port" }],
  rejected: [],
  kept: [
    { entry_id: "d", title: "UTC", reason: "changed_later", changed_by: LEAD },
    { entry_id: "e", title: "Zone", reason: "changed_later", changed_by: LEAD },
    { entry_id: "f", title: "Old", reason: "version_gone", changed_by: null },
  ],
};

describe("the undo of an agent (0101/FR-004)", () => {
  test("the list says what happens to each entry, and why one stays", () => {
    expect(undoGroups(PREVIEW)).toEqual([
      { heading: "2 entries are archived", titles: ["One", "Two"] },
      { heading: "1 entry gets its earlier text", titles: ["Port"] },
      {
        heading: "2 entries stay: Bo (agent) changed it later",
        titles: ["UTC", "Zone"],
      },
      {
        heading: "1 entry stays: its earlier version is not kept any more",
        titles: ["Old"],
      },
    ]);
    expect(undoCount(PREVIEW)).toBe(3);
  });

  test("the two fields name a moment only when both are real", () => {
    const moment = new Date(2026, 2, 5, 9, 30);
    expect(dateFieldText(moment)).toBe("2026-03-05");
    expect(sinceOf("2026-03-05", "09:30")).toBe(moment.getTime());
    for (const [date, time] of [
      ["2026-02-30", "09:30"],
      ["2026-13-01", "09:30"],
      ["5 March", "09:30"],
      ["2026-03-05", "24:00"],
      ["", ""],
    ]) {
      expect(sinceOf(date, time)).toBeNull();
    }
  });
});
