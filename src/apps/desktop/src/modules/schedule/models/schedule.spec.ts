// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  dateText,
  draftOf,
  draftProblems,
  dueText,
  emptyDraft,
  leadOptions,
  authorshipText,
  changeText,
  changerText,
  makerText,
  OFF_REASON_TEXT,
  offReasonText,
  staleText,
  STALE_SAVE_TEXT,
  GONE_SCHEDULE_TEXT,
  problemText,
  readHistory,
  readScheduleList,
  repeatWords,
  reviewedScopeText,
  rowDescription,
  rowName,
  saveFields,
  switchText,
  targetText,
  type ChangeRecord,
  type RunRecord,
  type Schedule,
} from "./schedule";

const ZONE = "UTC";
// Monday, 24 November 2025, 09:30 UTC.
const MONDAY_MORNING = Date.UTC(2025, 10, 24, 9, 30);

function schedule(overrides: Partial<Schedule> = {}): Schedule {
  return {
    id: "s1",
    name: "nightly",
    text: "run the tests",
    target_agent_id: "a1",
    repeat: { kind: "daily", time: "09:00" },
    on: true,
    next_due: MONDAY_MORNING,
    last_handled_due: null,
    last_missed: null,
    off_reason: null,
    ...overrides,
  };
}

describe("repeat in words", () => {
  test("each kind reads as a sentence", () => {
    expect(repeatWords({ kind: "daily", time: "09:00" })).toBe(
      "every day at 09:00",
    );
    expect(repeatWords({ kind: "every_hours", hours: 6 })).toBe(
      "every 6 hours",
    );
    expect(repeatWords({ kind: "every_hours", hours: 1 })).toBe("every hour");
    expect(
      repeatWords({ kind: "weekly", days: ["fri", "mon"], time: "17:30" }),
    ).toBe("every Monday, Friday at 17:30");
    expect(
      repeatWords({ kind: "once", date: "2025-11-24", time: "08:00" }, "en-US"),
    ).toBe("once on Mon, Nov 24, 2025 at 08:00");
  });

  test("a date that is not a date stays as it is", () => {
    expect(dateText("soon")).toBe("soon");
  });
});

describe("due times", () => {
  test("a due time shows weekday, date, and time in the given zone", () => {
    const text = dueText(MONDAY_MORNING, ZONE, "en-US");
    expect(text).toContain("Mon");
    expect(text).toContain("Nov 24, 2025");
    expect(text).toContain("09:30");
  });

  test("the same instant moves to another zone's day and time", () => {
    const text = dueText(
      Date.UTC(2025, 10, 24, 11, 0),
      "Pacific/Kiritimati",
      "en-US",
    );
    expect(text).toContain("Tue");
    expect(text).toContain("01:00");
  });

  test("no due time reads as none", () => {
    expect(dueText(null)).toBe("none");
  });
});

describe("rows", () => {
  const last: RunRecord = {
    id: 1,
    schedule_id: "s1",
    due: MONDAY_MORNING,
    started: MONDAY_MORNING,
    via: "due",
    result: "skipped",
    reason: "stopped",
  };

  test("the name holds the name, the switch as text, and the next run", () => {
    const name = rowName(schedule({ on: false }), ZONE);
    expect(name.startsWith("nightly, off, next run ")).toBe(true);
    expect(switchText(schedule())).toBe("on");
  });

  test("the description holds the action, the repeat, and the last result", () => {
    const description = rowDescription(schedule(), "Ana", last, ZONE);
    expect(description).toContain('"run the tests" to Ana');
    expect(description).toContain("every day at 09:00");
    expect(description).toContain("Skipped, due");
  });

  test("an off reason reads as a sentence", () => {
    expect(offReasonText(schedule())).toBeNull();
    expect(offReasonText(schedule({ off_reason: "time_missed" }))).toContain(
      "time was missed",
    );
    expect(offReasonText(schedule({ off_reason: "target_deleted" }))).toContain(
      "target agent was deleted",
    );
  });
});

describe("answers", () => {
  test("a malformed list reads as empty", () => {
    expect(readScheduleList(null)).toEqual({ schedules: [], zone: "" });
    expect(
      readScheduleList({ schedules: [schedule()], zone: "UTC" }).zone,
    ).toBe("UTC");
  });

  test("the history keeps the newest 20", () => {
    const runs = Array.from({ length: 30 }, (_, id) => ({ id }));
    expect(readHistory({ runs }).runs).toHaveLength(20);
    expect(readHistory({})).toEqual({ runs: [], changes: [] });
  });
});

describe("form", () => {
  const valid = { ...emptyDraft("a1"), name: "nightly", text: "go" };

  test("a valid draft passes", () => {
    expect(draftProblems(valid)).toEqual([]);
  });

  test("each field names its rule as the server words it", () => {
    const problems = draftProblems({
      ...valid,
      name: " ",
      text: "line\nbreak",
      targetAgentId: "",
      kind: "weekly",
    });
    expect(problems.map(problemText)).toEqual([
      "Name must not be blank",
      "Text must not have control characters",
      "Repeat a weekly repeat needs at least one day",
      "Target must name an agent that exists",
    ]);
  });

  test("a name with a zero-width or direction-changing character is refused, a text may keep a joiner", () => {
    const invisible = draftProblems({
      ...valid,
      name: "Night\u200Bly",
    });
    expect(invisible.map(problemText)).toEqual([
      "Name must not have invisible or direction-changing characters",
    ]);
    expect(
      draftProblems({ ...valid, name: "Night\u202Ely" }).map(
        (item) => item.rule,
      ),
    ).toEqual(["format_character"]);
    expect(
      draftProblems({ ...valid, text: "family \u{1F468}\u200D\u{1F469}" }),
    ).toEqual([]);
  });

  test("a name over 100 characters is too long", () => {
    const [problem] = draftProblems({ ...valid, name: "x".repeat(101) });
    expect(problem.rule).toBe("too_long");
    expect(problem.message).toBe("must have at most 100 characters");
  });

  test("repeat rules: hours, time, and date", () => {
    const rules = (changes: Partial<typeof valid>) =>
      draftProblems({ ...valid, ...changes }).map((item) => item.rule);
    expect(rules({ kind: "every_hours", hours: "0" })).toEqual([
      "hours_out_of_range",
    ]);
    expect(rules({ kind: "every_hours", hours: "169" })).toEqual([
      "hours_out_of_range",
    ]);
    expect(rules({ kind: "every_hours", hours: "168" })).toEqual([]);
    expect(rules({ time: "9:00" })).toEqual(["bad_time"]);
    expect(rules({ time: "24:00" })).toEqual(["bad_time"]);
    expect(rules({ kind: "once", date: "2025-02-30" })).toEqual(["bad_date"]);
    expect(rules({ kind: "once", date: "2025-02-28" })).toEqual([]);
  });

  test("a save names the schedule only for an edit and sends the repeat of its kind", () => {
    const daily = saveFields(valid, null);
    expect(daily).toEqual({
      name: "nightly",
      text: "go",
      target_agent_id: "a1",
      repeat: { kind: "daily", time: "09:00" },
      on: true,
    });
    const edit = saveFields(
      { ...valid, kind: "weekly", days: ["mon"], time: "08:15" },
      "s1",
    );
    expect(edit.schedule_id).toBe("s1");
    expect(edit.repeat).toEqual({
      kind: "weekly",
      days: ["mon"],
      time: "08:15",
    });
    expect(
      saveFields({ ...valid, kind: "every_hours", hours: "6" }, null).repeat,
    ).toEqual({ kind: "every_hours", hours: 6 });
  });

  test("a draft of a schedule copies its values", () => {
    const draft = draftOf(
      schedule({ repeat: { kind: "weekly", days: ["tue"], time: "07:00" } }),
    );
    expect(draft.kind).toBe("weekly");
    expect(draft.days).toEqual(["tue"]);
    expect(draft.time).toBe("07:00");
  });
});

describe("new temp target", () => {
  const newTemp = {
    ...emptyDraft("", "lead-1"),
    name: "sweeper",
    text: "go",
    targetKind: "new_temp" as const,
    cliCommand: " claude ",
    workingFolder: "/work/repo",
  };

  test("a valid draft passes, and an agent target is not needed", () => {
    expect(draftProblems(newTemp)).toEqual([]);
  });

  test("a blank command, a blank folder, and no parent each name their field", () => {
    const problems = draftProblems({
      ...newTemp,
      parentAgentId: "",
      cliCommand: " ",
      workingFolder: "",
    });
    expect(problems.map((item) => [item.field, item.rule])).toEqual([
      ["parent_agent_id", "parent_missing"],
      ["cli_command", "blank"],
      ["working_folder", "blank"],
    ]);
    expect(problems.map(problemText)).toEqual([
      "Parent must name a team lead",
      "CLI command must not be blank",
      "Working folder must not be blank",
    ]);
  });

  test("the agent field is not checked for a new temp", () => {
    expect(
      draftProblems({ ...newTemp, targetAgentId: "" }).map(
        (item) => item.field,
      ),
    ).toEqual([]);
  });

  test("a save sends the temp fields and no target agent", () => {
    expect(saveFields(newTemp, null)).toEqual({
      name: "sweeper",
      text: "go",
      target_kind: "new_temp",
      parent_agent_id: "lead-1",
      cli_command: "claude",
      working_folder: "/work/repo",
      own_worktree: true,
      repeat: { kind: "daily", time: "09:00" },
      on: true,
    });
  });

  test("an agent save does not send the kind, as before", () => {
    expect(saveFields(emptyDraft("a1"), null)).not.toHaveProperty(
      "target_kind",
    );
  });

  test("a draft of a new-temp schedule copies its fields", () => {
    const draft = draftOf(
      schedule({
        target_kind: "new_temp",
        target_agent_id: null,
        parent_agent_id: "lead-1",
        cli_command: "claude",
        working_folder: "/work/repo",
        own_worktree: false,
      }),
    );
    expect(draft).toMatchObject({
      targetKind: "new_temp",
      targetAgentId: "",
      parentAgentId: "lead-1",
      cliCommand: "claude",
      workingFolder: "/work/repo",
      ownWorktree: false,
    });
    expect(draftOf(schedule())).toMatchObject({
      targetKind: "agent",
      ownWorktree: true,
    });
  });

  test("the row names the parent, and a parent that is gone is said so", () => {
    const row = schedule({
      target_kind: "new_temp",
      target_agent_id: null,
      parent_agent_id: "lead-1",
    });
    expect(targetText(row, [{ id: "lead-1", name: "Ana" }])).toBe(
      "New temp under Ana",
    );
    expect(targetText(row, [])).toBe("New temp under an agent that is gone");
    expect(targetText(schedule(), [{ id: "a1", name: "Bo" }])).toBe("Bo");
  });

  test("the parent options are the team leads with their teams", () => {
    const tree = {
      ceo: null,
      unassigned: [],
      teams: [
        {
          id: "t1",
          name: "Core",
          project_id: null,
          created_at: 1,
          lead: { id: "lead-1", role: "lead" },
          members: [{ id: "m1", role: "member" }],
        },
      ],
    };
    const agents = [
      { id: "lead-1", name: "Ana" },
      { id: "m1", name: "Bo" },
    ];
    expect(leadOptions(tree, agents)).toEqual([
      { value: "lead-1", label: "Ana (Core)" },
    ]);
    expect(leadOptions({ ...tree, teams: [] }, agents)).toEqual([]);
  });

  test("the reason of a removed parent reads as text", () => {
    expect(
      offReasonText(schedule({ on: false, off_reason: "parent_removed" })),
    ).toBe(
      "Switched off by the office: its parent was deleted or removed; edit it to name another parent.",
    );
  });

  test("a schedule of the older shape reads as an agent target", () => {
    expect(
      readScheduleList({ schedules: [schedule()], zone: "UTC" }).schedules[0]
        .target_kind,
    ).toBeUndefined();
    expect(draftOf(schedule()).targetKind).toBe("agent");
  });
});

describe("maker, last changer, and changes (0035)", () => {
  const ana = { kind: "agent", agent_id: "a1", name: "Ana" } as const;

  test("an answer without a maker reads as the person", () => {
    expect(makerText(undefined)).toBe("the person");
    expect(changerText(undefined)).toBe("the person");
    expect(authorshipText(schedule())).toBe(
      "Made by the person. Last changed by the person.",
    );
  });

  test("an agent reads by its name and the office by its word", () => {
    expect(makerText(ana)).toBe("Ana");
    expect(changerText({ kind: "office" })).toBe("the office");
    expect(
      authorshipText(
        schedule({ maker: ana, last_changer: { kind: "office" } }),
      ),
    ).toBe("Made by Ana. Last changed by the office.");
  });

  test("the row description names the maker and the off reason", () => {
    const description = rowDescription(
      schedule({ maker: ana, on: false, off_reason: "maker_gone" }),
      "Bo",
      null,
      ZONE,
    );
    expect(description).toContain("Made by Ana.");
    expect(description).toContain("the agent that made it is gone");
  });

  test("every off reason has plain text, and an office one says only the person switches it on", () => {
    const officeReasons = [
      "agent_switch_off",
      "maker_gone",
      "maker_role",
      "out_of_subtree",
      "changed_by_agent",
      "switched_off_by_person",
      "template_refused",
      "agent_archived",
      "imported",
    ] as const;
    for (const reason of officeReasons) {
      expect(OFF_REASON_TEXT[reason]).toContain("only you can switch it on");
    }
    expect(Object.keys(OFF_REASON_TEXT)).toHaveLength(13);
    expect(
      offReasonText(schedule({ off_reason: "switched_off_by_person" })),
    ).toStartWith("Switched off by you:");
  });

  test("a schedule that came in with an imported office reads its reason (0061)", () => {
    expect(offReasonText(schedule({ on: false, off_reason: "imported" }))).toBe(
      "Switched off by the office: it came in off with an imported office; only you can switch it on again.",
    );
  });

  test("a change reads as who, what, and which fields", () => {
    const edited: ChangeRecord = {
      at: 1,
      changer: ana,
      kind: "edited",
      fields: ["name", "temp_parent"],
    };
    expect(changeText(edited)).toBe("Edited by Ana: name, parent");
    expect(
      changeText({
        at: 1,
        changer: { kind: "person" },
        kind: "made",
        fields: [],
      }),
    ).toBe("Made by the person");
  });

  test("the history answer carries the changes", () => {
    const changes: ChangeRecord[] = [
      { at: 1, changer: ana, kind: "made", fields: [] },
    ];
    expect(readHistory({ runs: [], changes }).changes).toEqual(changes);
  });

  test("a save names its version on an edit only", () => {
    const draft = { ...emptyDraft("a1"), name: "n", text: "t" };
    expect(saveFields(draft, "s1", 4).expected_version).toBe(4);
    expect(saveFields(draft, "s1")).not.toHaveProperty("expected_version");
    expect(saveFields(draft, null, 4)).not.toHaveProperty("expected_version");
  });

  test("a conflict of the server reads as a stale or a deleted schedule", () => {
    expect(
      staleText("conflict", "the schedule changed since it was read"),
    ).toBe(STALE_SAVE_TEXT);
    expect(staleText("conflict", "the schedule was deleted")).toBe(
      GONE_SCHEDULE_TEXT,
    );
    expect(
      staleText("conflict", 'schedule name "x" is already used'),
    ).toBeNull();
    expect(
      staleText("refused", "the schedule changed since it was read"),
    ).toBeNull();
  });
});

describe("a schedule that reviews a memory (0101/FR-010)", () => {
  const review = schedule({
    text: "Look through\nthe memory.",
    repeat: { kind: "weekly", days: ["mon"], time: "09:00" },
    memory_scope: { kind: "team", id: "web", name: "Web" },
  });

  test("a save sends the fixed text and the weekly repeat back", () => {
    expect(saveFields(draftOf(review), review.id, 3)).toMatchObject({
      text: review.text,
      target_agent_id: "a1",
      repeat: { kind: "weekly", days: ["mon"], time: "09:00" },
    });
  });

  test("the person is not told to repair a text that the office fixed", () => {
    expect(draftProblems(draftOf(review))).toEqual([]);
  });

  test("names the memory that it reviews", () => {
    expect(reviewedScopeText({ kind: "team", id: "web", name: "Web" })).toBe(
      "the memory of the team Web",
    );
  });

  test("an archived team is a reason to be off", () => {
    expect(
      offReasonText({ ...review, on: false, off_reason: "scope_archived" }),
    ).toBe(
      "Switched off by the office: its team was archived; only you can switch it on again.",
    );
  });
});
