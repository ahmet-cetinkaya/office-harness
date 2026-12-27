// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  weeklyRepeat,
  weeklyReviewText,
  type WeeklyReview,
} from "./memory-checks";

const REVIEW: WeeklyReview = {
  schedule_id: "s",
  agent_id: "bo",
  agent_name: "Bo",
  repeat: weeklyRepeat("mon", " 09:00 "),
  is_on: true,
  off_reason: null,
};

describe("the weekly review in words", () => {
  test("names the agent, the day, and the time", () => {
    expect(weeklyReviewText(REVIEW)).toBe("Bo, every Monday at 09:00.");
  });

  test("is off when nobody set one", () => {
    expect(weeklyReviewText(null)).toBe("Off.");
  });

  test("says why the office switched it off", () => {
    expect(
      weeklyReviewText({
        ...REVIEW,
        is_on: false,
        off_reason: "scope_archived",
      }),
    ).toBe(
      "Bo, every Monday at 09:00. Switched off by the office: its team was archived; only you can switch it on again.",
    );
  });

  test("says that the person switched it off", () => {
    expect(weeklyReviewText({ ...REVIEW, is_on: false })).toBe(
      "Bo, every Monday at 09:00. Switched off.",
    );
  });
});
