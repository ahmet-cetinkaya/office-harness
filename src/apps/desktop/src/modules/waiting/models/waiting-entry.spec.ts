// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  convertInput,
  describeEntry,
  fieldModeFor,
  hasLineBreak,
  insertPasted,
  kindLabel,
  load,
  openField,
  readEditAnswer,
  readWaitingList,
  readWithdrawAnswer,
  refusalText,
  save,
  senderText,
  waitingVisibleText,
  waitReasonText,
  withdrawConfirmation,
  type FieldMode,
  type WaitingEntry,
} from "./waiting-entry";

const RLO = "‮";
const LRI = "⁦";
const BIDI_FORMATS = [
  "؜",
  "‎",
  "‏",
  "‪",
  "‫",
  "‬",
  "‭",
  RLO,
  LRI,
  "⁧",
  "⁨",
  "⁩",
];

function entry(changes: Partial<WaitingEntry> = {}): WaitingEntry {
  return {
    entryId: "e-1",
    version: 1,
    place: 1,
    kind: "directive",
    reportKind: null,
    quotedAt: null,
    taskId: null,
    taskName: null,
    sender: { kind: "agent", id: "a-1", name: "Lead" },
    acceptedAt: 0,
    text: "Fix the login",
    beingTyped: false,
    editable: true,
    reason: { code: "ready", status: null, count: null },
    ...changes,
  };
}

function reasonOf(code: string, status: string | null = null, count = null) {
  return { code, status, count } as WaitingEntry["reason"];
}

describe("wait reason texts", () => {
  const cases: [string, string][] = [
    ["being_typed", "being typed"],
    ["working_on_turn", "the agent works on a turn"],
    ["person_typed", "a person typed in the last 30 seconds"],
    ["unsent_person_text", "unsent person text waits"],
    ["pending_office_text", "pending office text waits"],
    ["question_on_screen", "a question shows on the screen"],
    ["permission_ask_open", "a permission ask is open"],
    ["compaction_runs", "a compaction runs"],
    ["resume_check", "a resume checks the agent"],
    ["ready", "ready to be typed"],
  ];
  for (const [code, text] of cases) {
    test(`${code} reads "${text}"`, () => {
      expect(waitReasonText(reasonOf(code))).toBe(text);
    });
  }

  test("being_woken gives the text of each stage", () => {
    for (const [stage, text] of [
      ["going_to_sleep", "the agent is being woken: going to sleep"],
      ["waking", "the agent is being woken: waking"],
      ["checking", "the agent is being woken: checking"],
    ]) {
      expect(waitReasonText({ ...reasonOf("being_woken"), stage })).toBe(text);
    }
  });

  test("an unknown stage of being_woken shows the code", () => {
    expect(
      waitReasonText({ ...reasonOf("being_woken"), stage: "later_stage" }),
    ).toBe("the agent is being woken: later_stage");
  });

  test("not_running names the status word", () => {
    expect(waitReasonText(reasonOf("not_running", "starting"))).toBe(
      "the agent does not run: starting",
    );
  });

  test("an unknown status of not_running shows in visible form", () => {
    expect(waitReasonText(reasonOf("not_running", "a\u0007b"))).toBe(
      "the agent does not run: a␇b",
    );
  });

  test("behind has a singular and a plural form", () => {
    expect(waitReasonText({ code: "behind", status: null, count: 1 })).toBe(
      "waits behind 1 entry",
    );
    expect(waitReasonText({ code: "behind", status: null, count: 3 })).toBe(
      "waits behind 3 entries",
    );
  });

  test("an unknown code reads waits: <code> in visible form", () => {
    expect(waitReasonText(reasonOf("later_code"))).toBe("waits: later_code");
    expect(waitReasonText(reasonOf("x\ny‮"))).toBe("waits: x␊y\\u202E");
  });

  test("a code that names a prototype property is unknown", () => {
    expect(waitReasonText(reasonOf("constructor"))).toBe("waits: constructor");
  });
});

describe("kind labels and senders", () => {
  test("every kind has its label", () => {
    expect(kindLabel(entry({ kind: "directive" }))).toBe("directive");
    expect(kindLabel(entry({ kind: "task_directive", taskId: "T-12" }))).toBe(
      "task directive T-12",
    );
    expect(kindLabel(entry({ kind: "report", reportKind: "question" }))).toBe(
      "report (question)",
    );
    expect(kindLabel(entry({ kind: "temp_objective" }))).toBe("temp objective");
    expect(kindLabel(entry({ kind: "end_notice" }))).toBe("end notice");
    expect(kindLabel(entry({ kind: "scheduled_directive" }))).toBe(
      "scheduled directive",
    );
    expect(kindLabel(entry({ kind: "startup_report" }))).toBe("startup report");
    expect(kindLabel(entry({ kind: "session_rename" }))).toBe("session name");
    expect(kindLabel(entry({ kind: "memory_review" }))).toBe("memory review");
  });

  test("a references entry is labeled and stays not editable as the server says", () => {
    const list = readWaitingList({
      agent_id: "a-1",
      entries: [{ ...wireEntry(), kind: "references", editable: false }],
    });
    expect(kindLabel(list.entries[0])).toBe("References");
    expect(list.entries[0].editable).toBe(false);
  });

  test("an unknown kind shows raw and is not editable", () => {
    const list = readWaitingList({
      agent_id: "a-1",
      entries: [{ ...wireEntry(), kind: "later_kind", editable: true }],
    });
    expect(kindLabel(list.entries[0])).toBe("later_kind");
    expect(list.entries[0].editable).toBe(false);
  });

  test("an answer row names the report it quotes and offers Edit", () => {
    const quotedAt = new Date(2026, 11, 12, 9, 5).getTime();
    const sameDay = new Date(2026, 11, 12, 18, 0).getTime();
    const nextDay = new Date(2026, 11, 13, 18, 0).getTime();
    const list = readWaitingList({
      agent_id: "a-1",
      entries: [
        {
          ...wireEntry(),
          kind: "answer",
          report_kind: "question",
          quoted_at: quotedAt,
          sender: { kind: "person", id: null, name: "" },
          editable: true,
        },
      ],
    });
    const [answer] = list.entries;

    expect(answer.quotedAt).toBe(quotedAt);
    expect(answer.editable).toBe(true);
    expect(kindLabel(answer, sameDay)).toBe(
      "answer to the question report of 09:05",
    );
    expect(kindLabel(answer, nextDay)).toBe(
      "answer to the question report of 09:05 on 2026-12-12",
    );
    expect(describeEntry(answer, sameDay).senderText).toBe("the person");
  });

  test("an answer without a quoted report is only an answer", () => {
    expect(kindLabel(entry({ kind: "answer" }))).toBe("answer");
  });

  test("a known kind keeps the editable flag of the server", () => {
    const list = readWaitingList({
      agent_id: "a-1",
      entries: [
        { ...wireEntry(), editable: true },
        { ...wireEntry(), kind: "report", editable: false },
      ],
    });
    expect(list.entries.map((item) => item.editable)).toEqual([true, false]);
  });

  test("senders read as the contract says", () => {
    expect(senderText({ kind: "agent", id: "a", name: "Lead" })).toBe("Lead");
    expect(senderText({ kind: "schedule", id: "s", name: "Nightly" })).toBe(
      "Nightly",
    );
    expect(senderText({ kind: "person", id: null, name: "" })).toBe(
      "the person",
    );
    expect(senderText({ kind: "office", id: null, name: "" })).toBe(
      "the office",
    );
  });

  test("a line feed in the sender, task, and report kind shows as the sign", () => {
    expect(senderText({ kind: "agent", id: "a", name: "A\nB" })).toBe("A␊B");
    expect(kindLabel(entry({ kind: "task_directive", taskId: "T\n1" }))).toBe(
      "task directive T␊1",
    );
    expect(kindLabel(entry({ kind: "report", reportKind: "a\nb" }))).toBe(
      "report (a␊b)",
    );
  });
});

describe("line text", () => {
  test("a text of 81 characters is cut with an ellipsis", () => {
    const line = describeEntry(entry({ text: "a".repeat(81) }), 0).lineText;
    expect(line).toBe(`${"a".repeat(80)}…`);
  });

  test("a text of 80 characters stays whole", () => {
    expect(describeEntry(entry({ text: "a".repeat(80) }), 0).lineText).toBe(
      "a".repeat(80),
    );
  });

  test("control and direction characters show in visible form", () => {
    const text = `a\u0007b${RLO}c`;
    const line = describeEntry(entry({ text }), 0);
    expect(line.lineText).toBe("a␇b\\u202Ec");
    expect(line.wholeText).toBe("a␇b\\u202Ec");
  });

  test("a line feed shows as the sign in the whole text, the sender, the task name, and the label", () => {
    const line = describeEntry(
      entry({
        kind: "report",
        reportKind: "re\nport",
        text: "one\ntwo",
        taskName: "na\nme",
        sender: { kind: "agent", id: "a", name: "Le\nad" },
      }),
      0,
    );
    expect(line.wholeText).toBe("one␊two");
    expect(line.taskName).toBe("na␊me");
    expect(line.senderText).toBe("Le␊ad");
    expect(line.ariaLabel).toContain("report (re␊port)");
    expect(line.ariaLabel).toContain("from Le␊ad");
    expect(line.ariaLabel).not.toContain("\n");
  });

  test("the aria label has place, kind, sender, age, and reason", () => {
    const line = describeEntry(
      entry({
        place: 3,
        acceptedAt: 0,
        reason: { code: "behind", status: null, count: 2 },
      }),
      5 * 60_000,
    );
    expect(line.ariaLabel).toBe(
      "Place 3, directive, from Lead, 5 min ago, waits behind 2 entries",
    );
  });

  test("the accept time reads HH:MM", () => {
    const moment = new Date(2026, 0, 2, 9, 5).getTime();
    expect(
      describeEntry(entry({ acceptedAt: moment }), moment).acceptedClock,
    ).toBe("09:05");
  });

  test("waitingVisibleText keeps no raw line feed", () => {
    expect(waitingVisibleText("a\nb\r")).toBe("a␊b␍");
  });
});

describe("withdraw confirmation and refusal texts", () => {
  test("the confirmation uses the line text and the contract words", () => {
    const { message, extraLine } = withdrawConfirmation(
      entry({ place: 2, text: "Fix\nmore" }),
    );
    expect(message).toBe(
      'Withdraw place 2, directive from Lead: "Fix…"? The office does not type it.',
    );
    expect(extraLine).toBeNull();
  });

  test("a temp objective adds its extra line", () => {
    expect(
      withdrawConfirmation(entry({ kind: "temp_objective" })).extraLine,
    ).toBe("The temp then has no job until its idle limit ends it.");
  });

  test("every refusal code has its text", () => {
    expect(refusalText("typing_begun", null)).toBe(
      "Not done: The typing has begun.",
    );
    expect(refusalText("left_queue", null)).toBe(
      "Not done: The entry has left the queue.",
    );
    expect(refusalText("changed", null)).toBe(
      "Not done: The entry changed after the list showed it.",
    );
    expect(refusalText("not_editable", null)).toBe(
      "Not done: This kind of entry can only be withdrawn.",
    );
    expect(refusalText("invalid", "the text is blank")).toBe(
      "Not done: Not saved: the text is blank",
    );
  });

  test("the refusal not_kept has its text", () => {
    expect(refusalText("not_kept", null)).toBe(
      "Not done: The office could not save the change.",
    );
  });

  test("an unknown refusal code shows in visible form", () => {
    expect(refusalText("later\ncode", null)).toBe("Not done: later␊code");
  });
});

describe("answers", () => {
  test("a malformed list throws", () => {
    expect(() => readWaitingList({ agent_id: "a" })).toThrow();
    expect(() => readWaitingList(null)).toThrow();
  });

  test("withdraw and edit answers keep a null list", () => {
    expect(readWithdrawAnswer({ withdrawn: true, list: null })).toEqual({
      withdrawn: true,
      list: null,
    });
    expect(
      readEditAnswer({
        edited: false,
        refusal: "invalid",
        rule: "r",
        list: null,
      }),
    ).toEqual({ edited: false, refusal: "invalid", rule: "r", list: null });
    expect(readEditAnswer({ edited: true, version: 4, list: null })).toEqual({
      edited: true,
      version: 4,
      list: null,
    });
  });
});

describe("the edit field map", () => {
  function roundTrip(text: string): { mode: FieldMode; field: string } {
    const opened = openField(text);
    expect(save(opened.field, opened.mode)).toBe(text);
    return opened;
  }

  test("a text without a direction character opens in raw mode, as it is", () => {
    const opened = roundTrip("\\\\server\\share");
    expect(opened).toEqual({ mode: "raw", field: "\\\\server\\share" });
  });

  test("a backslash before a real U+202E", () => {
    const opened = roundTrip(`\\${RLO}`);
    expect(opened).toEqual({ mode: "escaped", field: "\\\\\\u202E" });
  });

  test("the literal escape text next to a real U+202E", () => {
    const opened = roundTrip(`\\u202E${RLO}`);
    expect(opened.field).toBe("\\\\u202E\\u202E");
  });

  test("two backslashes then u202E", () => {
    expect(roundTrip("\\\\u202E").mode).toBe("raw");
  });

  test("raw mode keeps a typed escape text as six characters", () => {
    expect(save("\\u202E", "raw")).toBe("\\u202E");
  });

  test("escaped mode turns a typed escape text into the character", () => {
    expect(save("\\u202E", "escaped")).toBe(RLO);
    expect(save("\\u202e", "escaped")).toBe(RLO);
  });

  test("each direction character round-trips", () => {
    for (const character of BIDI_FORMATS) {
      expect(fieldModeFor(character)).toBe("escaped");
      expect(roundTrip(`a${character}b`).field).toMatch(/^a\\u[0-9A-F]{4}b$/);
    }
  });

  test("the escaped cases with a real U+2066 added", () => {
    roundTrip(`\\\\server\\share${LRI}`);
    roundTrip(`\\\\u202E${LRI}`);
    roundTrip(`${LRI}\\`);
    roundTrip(`${LRI}\\u202e`);
  });

  test("a lowercase escape in the field is read in escaped mode", () => {
    expect(save("\\u202e\\u2066", "escaped")).toBe(`${RLO}${LRI}`);
  });

  test("an escape text that names no direction character stays", () => {
    expect(save("\\u0041", "escaped")).toBe("\\u0041");
  });

  test("a trailing backslash stays", () => {
    expect(save("a\\", "escaped")).toBe("a\\");
    roundTrip(`${RLO}\\`);
  });

  test("convertInput turns a real direction character in raw mode into escaped mode", () => {
    const converted = convertInput(`ab${RLO}cd`, "raw");
    expect(converted).toEqual({
      field: "ab\\u202Ecd",
      mode: "escaped",
      caret: 10,
      hasModeChanged: true,
    });
    expect(save(converted.field, converted.mode)).toBe(`ab${RLO}cd`);
  });

  test("convertInput puts the caret after the converted text", () => {
    const converted = convertInput(`ab${RLO}`, "raw", 3);
    expect(converted.caret).toBe(converted.field.length);
  });

  test("a lone backslash before the character stays one backslash", () => {
    const converted = convertInput(`\\${RLO}`, "raw");
    expect(converted.field).toBe("\\\\\\u202E");
    expect(save(converted.field, converted.mode)).toBe(`\\${RLO}`);
  });

  test("convertInput leaves a field without a real direction character alone", () => {
    const converted = convertInput("a\\u202E", "raw");
    expect(converted).toEqual({
      field: "a\\u202E",
      mode: "raw",
      caret: 7,
      hasModeChanged: false,
    });
  });

  test("convertInput in escaped mode reports no mode change", () => {
    const converted = convertInput(`\\u202E${LRI}`, "escaped");
    expect(converted.hasModeChanged).toBe(false);
    expect(save(converted.field, converted.mode)).toBe(`${RLO}${LRI}`);
  });

  test("a paste of \\\\server in escaped mode saves \\\\server", () => {
    const pasted = insertPasted(
      "",
      { start: 0, end: 0 },
      "\\\\server",
      "escaped",
    );
    expect(save(pasted.field, "escaped")).toBe("\\\\server");
    expect(pasted.caret).toBe(pasted.field.length);
  });

  test("a paste of a real U+202E after a lone backslash saves both", () => {
    const escaped = insertPasted("\\\\", { start: 2, end: 2 }, RLO, "escaped");
    expect(save(escaped.field, "escaped")).toBe(`\\${RLO}`);

    const raw = insertPasted("\\", { start: 1, end: 1 }, RLO, "raw");
    const converted = convertInput(raw.field, "raw", raw.caret);
    expect(save(converted.field, converted.mode)).toBe(`\\${RLO}`);
  });

  test("a paste replaces the selection", () => {
    const pasted = insertPasted("abcd", { start: 1, end: 3 }, "X", "raw");
    expect(pasted).toEqual({ field: "aXd", caret: 2 });
  });

  test("hasLineBreak sees a carriage return and a line feed", () => {
    expect(hasLineBreak("a\nb")).toBe(true);
    expect(hasLineBreak("a\rb")).toBe(true);
    expect(hasLineBreak("a b")).toBe(false);
  });
});

describe("the edit field map, exhaustively", () => {
  const SYMBOLS = ["\\", "u", "2", "0", "E", "e", RLO, LRI, "a"];
  const MAX_LENGTH = 6;

  /** Every text over the symbols with 0 to MAX_LENGTH characters. */
  function* allTexts(): Generator<string> {
    let level: string[] = [""];
    yield "";
    for (let length = 1; length <= MAX_LENGTH; length++) {
      const next: string[] = [];
      for (const prefix of level) {
        for (const symbol of SYMBOLS) next.push(prefix + symbol);
      }
      yield* next;
      level = next;
    }
  }

  test("save(load(x)) is x in the mode the entry picks", () => {
    let count = 0;
    for (const text of allTexts()) {
      const mode = fieldModeFor(text);
      if (save(load(text, mode), mode) !== text) {
        throw new Error(`load/save broke on ${JSON.stringify(text)}`);
      }
      count++;
    }
    expect(count).toBe(597_871);
  });

  test("save(convertInput(f)) is save(f) for every field in both modes", () => {
    for (const field of allTexts()) {
      for (const mode of ["raw", "escaped"] as const) {
        const converted = convertInput(field, mode);
        if (save(converted.field, converted.mode) !== save(field, mode)) {
          throw new Error(
            `convertInput broke on ${JSON.stringify(field)} in ${mode}`,
          );
        }
      }
    }
  });
});

function wireEntry() {
  return {
    entry_id: "e-1",
    version: 1,
    place: 1,
    kind: "directive",
    report_kind: null,
    task_id: null,
    task_name: null,
    sender: { kind: "agent", id: "a-1", name: "Lead" },
    accepted_at: 0,
    text: "Fix",
    being_typed: false,
    editable: true,
    reason: { code: "ready" },
  };
}
