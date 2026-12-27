// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  countsText,
  memoryInFileText,
  linkText,
  listText,
  readImportResult,
  readPreparedExport,
  scheduleOffText,
  sizeText,
} from "./office-result";

const COUNTS = {
  projects: 1,
  agents: 12,
  teams: 2,
  templates: 0,
  schedules: 5,
  cards: 30,
  tasks: 3,
  task_sessions: 1,
  memory_entries: 12,
};

describe("the export notice (FR-002)", () => {
  test("reads the notice, the size, and the counts", () => {
    const prepared = readPreparedExport({
      export_id: "export-1",
      size_bytes: 2048,
      notice: {
        not_held: ["secrets and their grants"],
        environment_values_emptied: 3,
        placeholders_made_nameless: 1,
        written_as_is: ["flags"],
      },
      counts: COUNTS,
    });
    expect(prepared.export_id).toBe("export-1");
    expect(prepared.notice.not_held).toEqual(["secrets and their grants"]);
    expect(prepared.notice.environment_values_emptied).toBe(3);
    expect(sizeText(prepared.size_bytes)).toBe("2.0 KiB");
  });

  test("a memory that is left out reads with its reason (0100/FR-008)", () => {
    const prepared = readPreparedExport({ memory: { left_out: "too_large" } });
    expect(memoryInFileText(prepared.memory_left_out)).toBe(
      "The memory of projects and teams is not in the file: it is too large for the file.",
    );
    expect(memoryInFileText(readPreparedExport({}).memory_left_out)).toBe(
      "Earlier versions of memory entries are not in the file.",
    );
  });

  test("counts read as words with one and many", () => {
    expect(countsText(COUNTS)).toBe(
      "1 project, 12 agents, 2 teams, 0 templates, 5 schedules, 30 cards, 3 tasks, 1 task session, 12 memory entries",
    );
    expect(sizeText(10)).toBe("10 bytes");
    expect(sizeText(3 * 1024 * 1024)).toBe("3.0 MiB");
  });
});

describe("the import result (FR-008)", () => {
  test("shows the counts and the list of what is left to do", () => {
    const result = readImportResult({
      counts: COUNTS,
      placeholders_nameless: 2,
      environment_variables_without_value: [{ agent: "Ana", names: ["KEY"] }],
      schedules_off: [{ name: "Daily", reason: "target_deleted" }],
      links_not_carried: {
        cards: [{ record: "Fix login", role: "assignee", name: "Bo" }],
        task_sessions: [],
        schedules: [],
      },
      agents_held: [
        { agent: "Ana", holds: [{ set_by: "office", reason: null }] },
      ],
      holds_in_force: true,
      secrets_not_carried: true,
      card_data_not_carried: ["comments", "activity", "attachments"],
      left_to_do: ["Start the agents you need."],
    });
    expect(result.counts.agents).toBe(12);
    expect(result.left_to_do).toEqual(["Start the agents you need."]);
    expect(result.secrets_not_carried).toBe(true);
    expect(result.card_data_not_carried).toEqual([
      "comments",
      "activity",
      "attachments",
    ]);
    expect(result.environment_variables_without_value).toEqual([
      { agent: "Ana", names: ["KEY"] },
    ]);
    expect(linkText(result.links_not_carried.cards[0]!)).toBe(
      "Fix login: assignee Bo",
    );
  });

  test("a name of the file reaches the page without a control character", () => {
    const result = readImportResult({
      schedules_off: [{ name: "Daily\u202e", reason: "imported" }],
    });
    expect(result.schedules_off[0]?.name).not.toContain("\u202e");
  });
});

describe("a schedule that came in off", () => {
  test("reads its reason in the words of the schedule list", () => {
    expect(scheduleOffText("maker_gone")).toBe(
      "the agent that made it is gone; only you can switch it on again",
    );
    expect(scheduleOffText("a_later_reason")).toBe("a later reason");
  });
});

describe("a list as one phrase", () => {
  test("joins one, two, and three items", () => {
    expect(listText(["comments"])).toBe("comments");
    expect(listText(["comments", "activity"])).toBe("comments and activity");
    expect(listText(["comments", "activity", "attachments"])).toBe(
      "comments, activity, and attachments",
    );
  });
});
