// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  countText,
  draftProblem,
  guideLength,
  hasSomethingToSave,
  isNearLimit,
  resetOffReason,
  RESET_OFF_REASON,
  RULE_BLANK,
  RULE_CONTROL_CHARACTER,
  RULE_TOO_LONG,
  showsNewerDefault,
  sourceText,
  type CeoGuideView,
} from "./ceo-guide";

function viewOf(change: Partial<CeoGuideView>): CeoGuideView {
  return {
    source: "default",
    text: "The guide.",
    length: 10,
    saved_at: null,
    has_newer_default: false,
    default_text: "The guide.",
    ...change,
  };
}

describe("ceo guide model", () => {
  test("only a changed text is worth a save, or an answer to a newer default", () => {
    const custom = viewOf({ source: "custom", text: "Mine." });
    expect(hasSomethingToSave(viewOf({}), "The guide.")).toBe(false);
    expect(hasSomethingToSave(custom, "Mine.")).toBe(false);
    expect(hasSomethingToSave(custom, "Mine!")).toBe(true);
    expect(
      hasSomethingToSave({ ...custom, has_newer_default: true }, "Mine."),
    ).toBe(true);
  });

  test("the source line reads Default, or Custom with the length", () => {
    expect(sourceText(viewOf({}))).toBe("Source: Default");
    expect(sourceText(viewOf({ source: "custom", length: 1204 }))).toBe(
      "Source: Custom, 1,204 of 4,000 characters",
    );
  });

  test("the count reads in Unicode scalar values", () => {
    expect(guideLength("a😀b")).toBe(3);
    expect(countText("a😀b")).toBe("3 of 4,000");
  });

  test("the near-limit rule starts above 3,800 characters", () => {
    expect(isNearLimit("a".repeat(3800))).toBe(false);
    expect(isNearLimit("a".repeat(3801))).toBe(true);
  });

  test("a draft within the rules has no problem; CRLF counts as one break", () => {
    expect(draftProblem("a".repeat(4000))).toBeNull();
    expect(draftProblem("one\r\ntwo\nthree")).toBeNull();
  });

  test("each of the five refused drafts names its rule", () => {
    expect(draftProblem("a".repeat(4001))).toBe(RULE_TOO_LONG);
    expect(draftProblem("a\u0001b")).toBe(RULE_CONTROL_CHARACTER);
    expect(draftProblem("a\u007Fb")).toBe(RULE_CONTROL_CHARACTER);
    expect(draftProblem("a\u0085b")).toBe(RULE_CONTROL_CHARACTER);
    expect(draftProblem("a\rb")).toBe(RULE_CONTROL_CHARACTER);
    expect(draftProblem(" \n ")).toBe(RULE_BLANK);
  });

  test("Reset is off for the default guide, with its reason", () => {
    expect(resetOffReason(viewOf({}))).toBe(RESET_OFF_REASON);
    expect(resetOffReason(viewOf({ source: "custom" }))).toBeNull();
  });

  test("the newer-default note shows only for a custom guide with the flag", () => {
    expect(showsNewerDefault(viewOf({ has_newer_default: true }))).toBe(false);
    expect(
      showsNewerDefault(viewOf({ source: "custom", has_newer_default: true })),
    ).toBe(true);
    expect(showsNewerDefault(viewOf({ source: "custom" }))).toBe(false);
  });
});
