// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  ANSWER_RULE_HINT,
  answerHint,
  countAnnouncement,
  eventText,
  groupRows,
  hasControlCharacter,
  NO_ANSWER,
  readItems,
  rowOf,
  waitText,
  type ItemAnswer,
  type NeedsYouItem,
} from "./needs-you";

function item(overrides: Partial<NeedsYouItem> = {}): NeedsYouItem {
  return {
    agent_id: "ada",
    kind: "bell",
    detail: null,
    first_event_at: 1_000,
    latest_at: 1_000,
    origin_notification_id: null,
    report: null,
    ...overrides,
  };
}

describe("needs-you items", () => {
  test("the items of an answer keep the server's order", () => {
    const answer = {
      items: [
        { agent_id: "b", kind: "failed", first_event_at: 5 },
        { agent_id: "a", kind: "exited", first_event_at: 1 },
      ],
    };

    expect(readItems(answer).map((read) => read.agent_id)).toEqual(["b", "a"]);
    expect(readItems(answer)[0].detail).toBeNull();
  });

  test("bad input is no items", () => {
    expect(readItems(undefined)).toEqual([]);
    expect(readItems({ items: "no" })).toEqual([]);
    expect(
      readItems({ items: [{ agent_id: "a", kind: "unknown" }, 3] }),
    ).toEqual([]);
  });
});

describe("event text", () => {
  test("an exact session says its turn ended, or that it asks permission", () => {
    const waiting = (detail: string) =>
      eventText(item({ kind: "waiting_for_input", detail }));
    expect(waiting("turn_stopped")).toBe("finished its turn");
    expect(waiting("turn_failed")).toBe("its turn ended with an error");
    expect(eventText(item({ kind: "permission_asked" }))).toBe(
      "asks permission",
    );
  });

  test("a waiting agent shows the quiet period in seconds", () => {
    expect(eventText(item({ kind: "waiting_for_input", detail: "5000" }))).toBe(
      "quiet for 5 s",
    );
  });

  test("a waiting agent without a usable period still says it waits", () => {
    expect(eventText(item({ kind: "waiting_for_input" }))).toBe(
      "waits for your input",
    );
    expect(eventText(item({ kind: "waiting_for_input", detail: "soon" }))).toBe(
      "waits for your input",
    );
  });

  test("a failed agent shows the server's text as sent", () => {
    expect(
      eventText(
        item({
          kind: "failed",
          detail: "the command ended with exit code 2",
        }),
      ),
    ).toBe("failed: the command ended with exit code 2");
    expect(eventText(item({ kind: "failed" }))).toBe("failed");
  });

  test("the other kinds are named", () => {
    expect(eventText(item({ kind: "exited" }))).toBe("exited");
    expect(eventText(item({ kind: "bell" }))).toBe("bell");
    expect(eventText(item({ kind: "resume_hold", detail: "ended" }))).toBe(
      "was put on hold: ended",
    );
    expect(
      eventText(item({ kind: "leftover_kept", detail: "permission denied" })),
    ).toBe("has a leftover process that could not be ended: permission denied");
    expect(eventText(item({ kind: "leftover_kept" }))).toBe(
      "has a leftover process that could not be ended",
    );
    expect(
      readItems({
        items: [{ agent_id: "a", kind: "leftover_kept", first_event_at: 1 }],
      }),
    ).toHaveLength(1);
    expect(eventText(item({ kind: "auto_hold", detail: "rate" }))).toBe(
      "put on hold by the office, limit: rate",
    );
  });
});

describe("wait time", () => {
  const first = 1_000_000;

  test("counts from the first event, in the largest fitting unit", () => {
    expect(waitText(first, first + 12_000)).toBe("waiting 12 s");
    expect(waitText(first, first + 3 * 60_000 + 5_000)).toBe("waiting 3 min");
    expect(waitText(first, first + (2 * 60 + 5) * 60_000)).toBe(
      "waiting 2 h 5 min",
    );
  });

  test("a clock behind the event shows no negative time", () => {
    expect(waitText(first, first - 5_000)).toBe("waiting 0 s");
  });
});

describe("reports", () => {
  const report = {
    id: "r1",
    kind: "done",
    text: "All tests pass",
    at: 2_000,
    choices: [],
    document: null,
  };
  const base = { agent_id: "a", kind: "report", first_event_at: 1 };

  test("an item reads its report, and an item without one reads null", () => {
    const [withReport, without] = readItems({
      items: [{ ...base, detail: "done", report }, base],
    });

    expect(withReport.report).toEqual(report);
    expect(without.report).toBeNull();
  });

  test("a malformed report reads as null", () => {
    const malformed = [
      "text",
      { kind: "done", text: "x" },
      { kind: 1, text: "x", at: 2 },
      { kind: "done", text: 2, at: 2 },
    ];

    for (const bad of malformed) {
      expect(
        readItems({ items: [{ ...base, report: bad }] })[0].report,
      ).toBeNull();
    }
  });

  test("the event says the agent sent a report of its kind", () => {
    expect(eventText(item({ kind: "report", detail: "blocked" }))).toBe(
      "sent a report: blocked",
    );
    expect(eventText(item({ kind: "report" }))).toBe("sent a report");
  });

  test("a row shows the report as text and keeps the label to the event", () => {
    const row = rowOf(
      item({ kind: "report", detail: "done", report }),
      "Ada",
      null,
      1_000,
    );

    expect(row.reportLine).toEqual({ kind: "done", text: "All tests pass" });
    expect(row.label).toBe("Ada, sent a report: done, waiting 0 s");
  });

  test("a row without a report has no report line", () => {
    expect(rowOf(item(), "Ada", null, 1_000).reportLine).toBeNull();
  });

  test("a long report of several lines is one shortened line with its breaks as spaces", () => {
    const text = `Both parts are done.\n\n${"The program runs. ".repeat(40)}`;
    const row = rowOf(
      item({ kind: "waiting_for_input", report: { ...report, text } }),
      "Ada",
      null,
      1_000,
    );

    expect(row.reportLine?.text).toStartWith(
      "Both parts are done. The program runs. ",
    );
    expect(row.reportLine?.text).toEndWith("…");
    expect(row.reportLine!.text.length).toBeLessThan(text.length);
  });

  test("the report stays on the row when a later event changes the kind", () => {
    const row = rowOf(
      item({ kind: "failed", detail: "exit 2", report }),
      "Ada",
      null,
      1_000,
    );

    expect(row.event).toBe("failed: exit 2");
    expect(row.reportLine).toEqual({ kind: "done", text: "All tests pass" });
  });
});

describe("row", () => {
  test("the accessible name holds name, project, event, and wait time", () => {
    const row = rowOf(
      item({ kind: "waiting_for_input", detail: "5000" }),
      "Ada",
      "Site",
      4_000,
    );

    expect(row.label).toBe("Ada, project Site, quiet for 5 s, waiting 3 s");
  });

  test("an agent without a project has no project part", () => {
    expect(rowOf(item(), "Ada", null, 1_000).label).toBe(
      "Ada, bell, waiting 0 s",
    );
  });
});

describe("count announcement", () => {
  test("says the count, or that the list is empty", () => {
    expect(countAnnouncement(1)).toBe("Needs you: 1 item");
    expect(countAnnouncement(3)).toBe("Needs you: 3 items");
    expect(countAnnouncement(0)).toBe("Needs you is empty");
  });
});

describe("groups", () => {
  const row = (agentId: string, kind: NeedsYouItem["kind"]) =>
    rowOf(item({ agent_id: agentId, kind }), agentId, null, 2_000);

  test("failed comes first, then waiting kinds, then exited", () => {
    const rows = [
      row("a", "exited"),
      row("b", "report"),
      row("c", "failed"),
      row("d", "bell"),
      row("e", "auto_hold"),
      row("f", "permission_asked"),
    ];
    expect(
      groupRows(rows).map((group) => [group.name, group.rows.length]),
    ).toEqual([
      ["Failed", 1],
      ["Waiting", 4],
      ["Exited", 1],
    ]);
  });

  test("rows keep their order inside a group, and an empty group has no heading", () => {
    const groups = groupRows([row("a", "bell"), row("b", "bell")]);
    expect(groups).toHaveLength(1);
    expect(groups[0].rows.map((each) => each.agentId)).toEqual(["a", "b"]);
    expect(groupRows([])).toEqual([]);
  });
});

describe("answer fields", () => {
  const wireAnswer = {
    offered: true,
    state: "waits",
    reason: "the reason",
    undelivered_text: "use B",
    place: 2,
    wait_reason: { code: "behind", count: 1 },
    waits_for_wake: true,
    wake_result: "checking",
    quoted: { kind: "question", at: 5_000 },
  };
  const wireItem = {
    agent_id: "a",
    kind: "report",
    first_event_at: 1,
    event_id: "e7",
    report: {
      id: "r3",
      kind: "question",
      text: "A or B?",
      at: 5_000,
      choices: [],
      document: null,
    },
    answer: wireAnswer,
  };

  test("the model reads every field of the answer, the ids, and the wake", () => {
    const [read] = readItems({ items: [wireItem] });

    expect(read.event_id).toBe("e7");
    expect(read.report?.id).toBe("r3");
    expect(read.answer).toEqual({
      offered: true,
      state: "waits",
      reason: "the reason",
      undelivered_text: "use B",
      place: 2,
      wait_reason: { code: "behind", status: null, count: 1 },
      waits_for_wake: true,
      wake_result: "checking",
      quoted: { kind: "question", at: 5_000 },
    });
  });

  test("an item without an answer, or with a bad one, offers nothing", () => {
    const bare = { agent_id: "a", kind: "report", first_event_at: 1 };
    const [none, bad, unknownState] = readItems({
      items: [
        bare,
        { ...bare, answer: "x" },
        { ...bare, answer: { offered: true, state: "later" } },
      ],
    });

    expect(none.answer).toEqual(NO_ANSWER);
    expect(bad.answer).toEqual(NO_ANSWER);
    expect(unknownState.answer?.state).toBe("none");
    expect(none.event_id).toBe("");
  });
});

describe("answer rows", () => {
  const report = {
    id: "r1",
    kind: "question",
    text: "A or B?",
    at: 5_000,
    choices: [],
    document: null,
  };

  function answered(answer: Partial<ItemAnswer>, status = "working") {
    const base = item({
      kind: "report",
      report,
      event_id: "e1",
      answer: { ...NO_ANSWER, offered: true, ...answer },
    });
    return rowOf(base, "Ada", null, 6_000, status);
  }

  test("the offer needs both the server's offer and an answerable status", () => {
    expect(answered({}).answer.isOffered).toBe(true);
    expect(answered({ offered: false }).answer.isOffered).toBe(false);
    for (const status of ["interrupted", "stopped", "exited", "failed", ""]) {
      expect(answered({}, status).answer.isOffered).toBe(false);
    }
    expect(answered({}, "asleep").answer.isOffered).toBe(true);
  });

  test("a hand-built item without an answer offers none and shows no state", () => {
    const row = rowOf(item(), "Ada", null, 1_000, "working");

    expect(row.answer.isOffered).toBe(false);
    expect(row.answer.stateText).toBeNull();
  });

  test("the shown item state carries the report and the latest event", () => {
    expect(answered({}).answer.shown).toEqual({
      reportId: "r1",
      eventId: "e1",
    });
    const withoutReport = rowOf(item({ event_id: "e2" }), "Ada", null, 0);
    expect(withoutReport.answer.shown).toEqual({
      reportId: null,
      eventId: "e2",
    });
  });

  describe("the wait reason of a waiting answer", () => {
    const reasons: [ItemAnswer["wait_reason"], string][] = [
      [
        { code: "working_on_turn", status: null, count: null },
        "the agent works on a turn",
      ],
      [
        { code: "person_typed", status: null, count: null },
        "a person typed in the last 30 seconds",
      ],
      [{ code: "behind", status: null, count: 2 }, "waits behind 2 entries"],
      [{ code: "behind", status: null, count: 1 }, "waits behind 1 entry"],
      [
        { code: "not_running", status: "asleep", count: null },
        "the agent does not run: asleep",
      ],
      [{ code: "ready", status: null, count: null }, "ready to be typed"],
      [{ code: "later_code", status: null, count: null }, "waits: later_code"],
    ];
    for (const [waitReason, text] of reasons) {
      test(`${waitReason?.code} reads "${text}" with the place`, () => {
        const row = answered({
          state: "waits",
          place: 3,
          wait_reason: waitReason,
        });
        expect(row.answer.stateText).toBe(`Answer waits, place 3: ${text}`);
      });
    }

    test("the wake wins over the reason of the waiting list", () => {
      const row = answered({
        state: "waits",
        place: 1,
        waits_for_wake: true,
        wait_reason: { code: "not_running", status: "asleep", count: null },
      });
      expect(row.answer.stateText).toBe(
        "Answer waits, place 1: waits for the wake",
      );
    });
  });

  test("the state is part of the row's accessible name", () => {
    const row = answered({ state: "waits", place: 1, waits_for_wake: true });
    expect(row.label).toBe(
      "Ada, sent a report, waiting 5 s, Answer waits, place 1: waits for the wake",
    );
  });

  test("the wake result shows as text only while the answer waits", () => {
    expect(
      answered({ state: "waits", wake_result: "checking" }).answer.wakeText,
    ).toBe("Wake: Checking");
    expect(
      answered({ state: "waits", wake_result: "new_session" }).answer.wakeText,
    ).toBe("Wake: New session");
    expect(
      answered({ state: "waits", wake_result: "held" }).answer.wakeText,
    ).toBe("Wake: On hold");
    expect(
      answered({ state: "waits", wake_result: "waking" }).answer.wakeText,
    ).toBe("Wake: Waking");
    expect(
      answered({ state: "waits", wake_result: "no_longer_asleep" }).answer
        .wakeText,
    ).toBe("Wake: This agent is no longer asleep");
    expect(
      answered({ state: "waits", wake_result: "later" }).answer.wakeText,
    ).toBe("Wake: later");
    expect(answered({ state: "waits" }).answer.wakeText).toBeNull();
    expect(
      answered({ state: "not_delivered", wake_result: "continued" }).answer
        .wakeText,
    ).toBeNull();
  });

  test("a newer report than the quoted one is named, an equal one is not", () => {
    const quoted = { kind: "blocked", at: 1_000 };
    const newer = answered({ state: "waits", quoted });
    expect(newer.answer.quoteNote).toMatch(
      /^This answer quotes the blocked report of \d\d:\d\d/,
    );
    const same = answered({
      state: "waits",
      quoted: { kind: "question", at: 5_000 },
    });
    expect(same.answer.quoteNote).toBeNull();
  });

  test("typed but not sent asks the person to open the terminal", () => {
    expect(answered({ state: "typed_not_sent" }).answer.stateText).toBe(
      "Answer typed but not sent: open the terminal to send or clear it",
    );
  });

  test("not delivered shows the reason and the text in visible form", () => {
    const row = answered({
      state: "not_delivered",
      reason: "cut off, it may have reached the agent",
      undelivered_text: "use B\u202E",
    });

    expect(row.answer.stateText).toBe(
      "Answer not delivered: cut off, it may have reached the agent",
    );
    expect(row.answer.undeliveredText).toBe("use B\\u202E");
  });

  test("a loss at the start shows no text, because the office has none", () => {
    const row = answered({
      state: "not_delivered",
      reason: "lost at the start",
      undelivered_text: null,
    });

    expect(row.answer.stateText).toBe(
      "Answer not delivered: lost at the start",
    );
    expect(row.answer.undeliveredText).toBeNull();
  });

  test("the field's description names the quoted report's kind, time, and quote", () => {
    expect(answered({}).answer.fieldDescription).toMatch(
      /^Answers the question report of \d\d:\d\d: A or B\?$/,
    );
    expect(
      rowOf(item({ kind: "waiting_for_input" }), "Ada", null, 0).answer
        .fieldDescription,
    ).toBe("This answer quotes no report");
  });
});

describe("answer hint", () => {
  const idle = { draft: "", isSending: false, refusal: null, isAsleep: false };

  test("an empty field names the rule", () => {
    expect(answerHint(idle)).toEqual({ lead: null, text: ANSWER_RULE_HINT });
    expect(ANSWER_RULE_HINT).toBe("1 to 8,192 characters on one line");
  });

  test("an asleep agent is told that sending wakes it, once there is text", () => {
    expect(answerHint({ ...idle, draft: "x", isAsleep: true })).toEqual({
      lead: null,
      text: "Sending wakes the agent",
    });
    expect(answerHint({ ...idle, isAsleep: true }).text).toBe(ANSWER_RULE_HINT);
  });

  test("the check shows while the answer is sent, before anything else", () => {
    expect(
      answerHint({ ...idle, draft: "x", isSending: true, refusal: "no" }),
    ).toEqual({ lead: null, text: "Checking the answer" });
  });

  test("a refusal shows its reason as a failure", () => {
    expect(
      answerHint({ ...idle, draft: "x", refusal: "the item changed" }),
    ).toEqual({ lead: "Not sent:", text: "the item changed" });
  });

  test("a pasted line break names the rule at once", () => {
    const hint = answerHint({ ...idle, draft: "a\nb" });

    expect(hint.lead).not.toBeNull();
    expect(hint.text).toBe(
      "the answer holds a line break or another control character",
    );
  });

  test("the rule counts C0, DEL, and C1 characters, and nothing else", () => {
    for (const text of ["a\nb", "a\rb", "a\tb", "a\u007fb", "a\u0085b"]) {
      expect(hasControlCharacter(text)).toBe(true);
    }
    expect(hasControlCharacter("plain text, ünï")).toBe(false);
  });
});
