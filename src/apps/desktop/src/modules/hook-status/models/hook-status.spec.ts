// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  HOOK_STATUS_HELP_TEXT,
  HOOK_STATUS_SUMMARY,
  SWITCH_ON_TEXT,
  isSwitchOn,
  switchValueOf,
} from "./hook-status";

describe("hook status setting", () => {
  test("only off reads as off; an empty value is the default, on", () => {
    expect(isSwitchOn("off")).toBe(false);
    expect(isSwitchOn("on")).toBe(true);
    expect(isSwitchOn("")).toBe(true);
  });

  test("the switch stores on or off", () => {
    expect(switchValueOf(true)).toBe("on");
    expect(switchValueOf(false)).toBe("off");
  });
});

describe("hook status texts (0053 D12)", () => {
  test("they name claude, codex, and pi", () => {
    expect(HOOK_STATUS_HELP_TEXT).toBe(
      "claude, codex, and pi agents report their turns, questions, and permission requests to the office, so the status is exact. Off: the office guesses the status from the quiet period. The change applies from the next session start of each agent.",
    );
    expect(HOOK_STATUS_SUMMARY).toBe(
      "claude, codex, and pi agents report their status to the office.",
    );
    expect(SWITCH_ON_TEXT).toBe(
      "On: claude, codex, and pi sessions report their status.",
    );
  });
});
