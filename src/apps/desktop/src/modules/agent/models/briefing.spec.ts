// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { formatTimestamp } from "$shared/utils";
import {
  BRIEFING_CHANGED_TEXT,
  BRIEFING_COULD_NOT_BE_GIVEN_TEXT,
  BRIEFING_NEXT_START_TEXT,
  BRIEFING_NONE_TEXT,
  BRIEFING_SHORTENED_TEXT,
  briefingSectionText,
  readBriefing,
  type BriefingView,
} from "./briefing";

const GIVEN_AT = 1_700_000_000_000;

function view(changes: Partial<BriefingView> = {}): BriefingView {
  return {
    state: "briefed",
    text: "You are Ada.",
    way: "first_prompt",
    given_at: GIVEN_AT,
    reason: null,
    cut_parts: [],
    current_text: null,
    delivery: null,
    note_text: null,
    noted_at: null,
    ...changes,
  };
}

describe("reading the answer", () => {
  test("reads every field", () => {
    const wire = {
      state: "changed",
      text: "old",
      way: "typed",
      given_at: GIVEN_AT,
      reason: null,
      cut_parts: ["persona"],
      current_text: "new",
      delivery: "next_update",
      note_text: "note",
      noted_at: GIVEN_AT,
    };
    expect(readBriefing(wire)).toEqual(wire as BriefingView);
  });

  test("a missing or badly shaped answer is null", () => {
    expect(readBriefing(null)).toBeNull();
    expect(readBriefing([])).toBeNull();
    expect(readBriefing({ state: "other", text: "" })).toBeNull();
    expect(readBriefing({ state: "briefed" })).toBeNull();
  });

  test("an unknown way or delivery word reads as none", () => {
    const read = readBriefing({
      state: "briefed",
      text: "x",
      way: "smoke",
      delivery: "later",
    });
    expect(read?.way).toBeNull();
    expect(read?.delivery).toBeNull();
    expect(read?.cut_parts).toEqual([]);
  });
});

describe("the section text", () => {
  test("never briefed: says that the agent gets the text at its next start", () => {
    const shown = briefingSectionText(
      view({ state: "never_briefed", way: null, given_at: null }),
    );
    expect(shown.statement).toBe(BRIEFING_NEXT_START_TEXT);
    expect(shown.givenLine).toBeNull();
    expect(shown.text).toBe("You are Ada.");
  });

  test("briefed: gives the way and the time before the text", () => {
    const shown = briefingSectionText(view());
    expect(shown.statement).toBeNull();
    expect(shown.givenLine).toBe(
      `Given by first prompt on ${formatTimestamp(GIVEN_AT)}`,
    );
    expect(shown.changedLine).toBeNull();
    expect(shown.shortenedLine).toBeNull();
  });

  test("changed: says when the agent gets the new briefing", () => {
    const update = briefingSectionText(
      view({ state: "changed", current_text: "new", delivery: "next_update" }),
    );
    expect(update.changedLine).toBe(
      `${BRIEFING_CHANGED_TEXT}. The agent gets the new one with the next briefing update`,
    );
    expect(update.currentText).toBe("new");
    const start = briefingSectionText(
      view({ state: "changed", delivery: "next_start" }),
    );
    expect(start.changedLine).toEndWith("at its next start");
  });

  test("a change note is read after its time, and only with one", () => {
    expect(briefingSectionText(view()).note).toBeNull();
    expect(
      briefingSectionText(view({ note_text: "lead", noted_at: GIVEN_AT })).note,
    ).toEqual({
      line: `Last change note on ${formatTimestamp(GIVEN_AT)}`,
      text: "lead",
    });
  });

  test("no briefing: says so with the reason and shows no text", () => {
    const shown = briefingSectionText(
      view({
        state: "no_briefing",
        text: "",
        way: null,
        given_at: null,
        reason: "its program is not a known kind",
      }),
    );
    expect(shown.statement).toBe(BRIEFING_NONE_TEXT);
    expect(shown.reasonLine).toBe("Reason: its program is not a known kind");
    expect(shown.text).toBeNull();
  });

  test("could not be given: says so with the reason", () => {
    const shown = briefingSectionText(
      view({
        state: "could_not_be_given",
        text: "",
        way: null,
        given_at: null,
        reason: "the tree could not be read",
      }),
    );
    expect(shown.statement).toBe(BRIEFING_COULD_NOT_BE_GIVEN_TEXT);
    expect(shown.reasonLine).toBe("Reason: the tree could not be read");
  });

  test("a shortened briefing names the cut parts in words", () => {
    const shown = briefingSectionText(
      view({ cut_parts: ["member_names", "request_examples"] }),
    );
    expect(shown.shortenedLine).toBe(
      `${BRIEFING_SHORTENED_TEXT}: member names, request examples`,
    );
  });

  test("shows a bidirectional format character as a visible sign", () => {
    const shown = briefingSectionText(view({ text: "a‮b" }));
    expect(shown.text).toBe("a\\u202Eb");
  });
});
