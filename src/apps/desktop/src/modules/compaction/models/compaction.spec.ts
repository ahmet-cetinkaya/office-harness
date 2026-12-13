// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { formatTimestamp } from "$shared/utils";
import {
  compactNowAvailability,
  levelStateText,
  readCompactionView,
  readDailyTimeField,
  readShareLevelField,
  ruleChangeOf,
  ruleLineText,
  ruleText,
  runRowText,
  waitingRunText,
  type CompactionRun,
  type CompactionView,
} from "./compaction";

const ASKED_AT = 1_700_000_000_000;

function view(changes: Partial<CompactionView> = {}): CompactionView {
  return {
    rule: { share_level: null, daily_time: null },
    command_offered: true,
    command_reason: null,
    share_offered: true,
    share_reason: null,
    level_state: "off",
    due_delay: null,
    waits_result: null,
    waiting_place: null,
    runs: [],
    ...changes,
  };
}

function run(changes: Partial<CompactionRun> = {}): CompactionRun {
  return {
    id: 1,
    asked_at: ASKED_AT,
    trigger: "compact now",
    actor: "user",
    result: "done",
    reason: null,
    share_before: null,
    share_after: null,
    ...changes,
  };
}

describe("rule text", () => {
  test("each combination of the two fields", () => {
    expect(ruleText({ share_level: null, daily_time: null })).toBe("off");
    expect(ruleText({ share_level: 70, daily_time: null })).toBe(
      "compact at 70% context",
    );
    expect(ruleText({ share_level: null, daily_time: "09:30" })).toBe(
      "daily at 09:30",
    );
    expect(ruleText({ share_level: 70, daily_time: "09:30" })).toBe(
      "compact at 70% context, and daily at 09:30",
    );
  });

  test("the line names the group", () => {
    expect(ruleLineText({ share_level: null, daily_time: null })).toBe(
      "Compaction rule: off",
    );
  });
});

describe("field validation", () => {
  test("an empty field is no value", () => {
    expect(readShareLevelField("  ")).toEqual({ isValid: true, value: null });
    expect(readDailyTimeField("")).toEqual({ isValid: true, value: null });
  });

  test("a share level is a whole number from 50 to 95", () => {
    expect(readShareLevelField("50")).toEqual({ isValid: true, value: 50 });
    expect(readShareLevelField("95")).toEqual({ isValid: true, value: 95 });
    for (const text of ["49", "96", "70.5", "7e1", "-60", "abc", "0x50"]) {
      expect(readShareLevelField(text)).toEqual({
        isValid: false,
        problem: "The share level must be a whole number from 50 to 95.",
      });
    }
  });

  test("a daily time is strict HH:MM from 00:00 to 23:59", () => {
    expect(readDailyTimeField("00:00")).toEqual({
      isValid: true,
      value: "00:00",
    });
    expect(readDailyTimeField("23:59")).toEqual({
      isValid: true,
      value: "23:59",
    });
    for (const text of ["24:00", "9:30", "09:60", "0930", "09:30:00", "noon"]) {
      expect(readDailyTimeField(text)).toEqual({
        isValid: false,
        problem: "The daily time must be a time of day, HH:MM.",
      });
    }
  });
});

describe("rule change", () => {
  const saved = view({ rule: { share_level: 70, daily_time: null } });

  test("the same values are no change", () => {
    expect(ruleChangeOf(saved, "70", "")).toEqual({ kind: "unchanged" });
  });

  test("a changed value sends the whole rule", () => {
    expect(ruleChangeOf(saved, "80", "09:30")).toEqual({
      kind: "changed",
      rule: { share_level: 80, daily_time: "09:30" },
    });
    expect(ruleChangeOf(saved, "", "")).toEqual({
      kind: "changed",
      rule: { share_level: null, daily_time: null },
    });
  });

  test("an invalid field names its problem and sends nothing", () => {
    expect(ruleChangeOf(saved, "99", "25:00")).toEqual({
      kind: "invalid",
      shareProblem: "The share level must be a whole number from 50 to 95.",
      timeProblem: "The daily time must be a time of day, HH:MM.",
    });
  });

  test("a new share level is refused while it is not offered", () => {
    const notOffered = view({
      share_offered: false,
      share_reason: "the CLI reports no usage",
    });
    expect(ruleChangeOf(notOffered, "70", "")).toEqual({
      kind: "invalid",
      shareProblem:
        "The share level is not offered for this agent: the CLI reports no usage",
      timeProblem: null,
    });
    expect(ruleChangeOf(notOffered, "", "09:30").kind).toBe("changed");
  });
});

describe("level state text", () => {
  test("an off rule has no state text", () => {
    expect(levelStateText(view())).toBeNull();
  });

  test("armed", () => {
    expect(levelStateText(view({ level_state: "armed" }))).toBe("armed");
  });

  test("due, with and without a delay", () => {
    expect(levelStateText(view({ level_state: "due" }))).toBe(
      "compaction due: asked for at the next change to waiting for input",
    );
    expect(
      levelStateText(
        view({ level_state: "due", due_delay: "the office is on hold" }),
      ),
    ).toBe(
      "compaction due: asked for at the next change to waiting for input, delayed while the office is on hold",
    );
  });

  test("waits names the last result and the level", () => {
    expect(
      levelStateText(
        view({
          level_state: "waits",
          waits_result: "done",
          rule: { share_level: 70, daily_time: null },
        }),
      ),
    ).toBe(
      "rule waits: last compaction done, armed again at a reading below 70%",
    );
  });

  test("not offered gives the reason and the way out", () => {
    expect(
      levelStateText(
        view({
          level_state: "not_offered",
          share_offered: false,
          share_reason: "the CLI reports no usage",
        }),
      ),
    ).toBe("the CLI reports no usage; a daily time is possible");
  });

  test("the waiting place", () => {
    expect(waitingRunText(2)).toBe("compaction waits, place 2 in the queue");
  });
});

describe("compact now", () => {
  test("is offered when a command is known and no run is open", () => {
    expect(compactNowAvailability(view())).toEqual({
      isDisabled: false,
      note: null,
    });
  });

  test("is disabled while a run waits or is not ended", () => {
    const note = "A compaction already waits.";
    expect(compactNowAvailability(view({ waiting_place: 1 }))).toEqual({
      isDisabled: true,
      note,
    });
    expect(
      compactNowAvailability(view({ runs: [run({ result: null })] })),
    ).toEqual({ isDisabled: true, note });
  });

  test("is disabled with the no command text when the CLI has none", () => {
    expect(compactNowAvailability(view({ command_offered: false }))).toEqual({
      isDisabled: true,
      note: "No compaction command known for this CLI",
    });
  });
});

describe("run row text", () => {
  const time = formatTimestamp(ASKED_AT);

  test("every part", () => {
    expect(
      runRowText(
        run({
          trigger: "share level 70%",
          result: "skipped",
          reason: "already compacted",
          share_before: 72,
          share_after: 31,
        }),
      ),
    ).toBe(
      `${time} share level 70% skipped: already compacted context 72% before, 31% after`,
    );
  });

  test("parts that are unknown are left out", () => {
    expect(runRowText(run())).toBe(`${time} compact now done`);
    expect(runRowText(run({ result: null, share_before: 65 }))).toBe(
      `${time} compact now context 65% before`,
    );
    expect(runRowText(run({ share_after: 20 }))).toBe(
      `${time} compact now done context 20% after`,
    );
  });
});

describe("reading the view", () => {
  test("a complete answer", () => {
    const read = readCompactionView({
      rule: { share_level: 70, daily_time: "09:30" },
      rule_text: "compact at 70% context, and daily at 09:30",
      command_offered: true,
      command_reason: null,
      share_offered: true,
      share_reason: null,
      level_state: "armed",
      due_delay: null,
      waits_result: null,
      waiting_place: null,
      runs: [{ id: 3, asked_at: ASKED_AT, trigger: "compact now" }, "bad"],
    });
    expect(read?.rule).toEqual({ share_level: 70, daily_time: "09:30" });
    expect(read?.runs).toHaveLength(1);
    expect(read?.runs[0].result).toBeNull();
  });

  test("an unreadable answer is null", () => {
    expect(readCompactionView(null)).toBeNull();
    expect(readCompactionView({ rule: {}, level_state: "gone" })).toBeNull();
  });
});
