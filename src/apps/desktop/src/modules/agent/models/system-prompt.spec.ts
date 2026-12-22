// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  restoreOffReason,
  SYSTEM_PROMPT_BLANK_TEXT,
  SYSTEM_PROMPT_CONTROL_TEXT,
  SYSTEM_PROMPT_MAX_CHARACTERS,
  SYSTEM_PROMPT_NEAR_LIMIT,
  SYSTEM_PROMPT_TOO_LONG_TEXT,
  systemPromptCountText,
  systemPromptProblem,
  systemPromptSourceText,
  systemPromptSpokenCount,
  type SystemPromptView,
} from "./system-prompt";

const DEFAULT_VIEW: SystemPromptView = {
  agent_id: "a",
  text: "The member text.",
  source: "default",
  length: 3926,
  max_length: SYSTEM_PROMPT_MAX_CHARACTERS,
  is_expert_mode: false,
  can_restore: false,
};

describe("system prompt rules (0079/SC-004)", () => {
  test("keeps a text of exactly 4,000 characters and refuses 4,001", () => {
    const longest = "a".repeat(SYSTEM_PROMPT_MAX_CHARACTERS);
    expect(systemPromptProblem(longest)).toBeNull();
    expect(systemPromptProblem(`${longest}a`)).toBe(
      SYSTEM_PROMPT_TOO_LONG_TEXT,
    );
  });

  test("keeps line breaks and refuses every other control character", () => {
    expect(systemPromptProblem("One.\nTwo.\r\nThree.")).toBeNull();
    for (const refused of ["a\rb", "a\u0001b", "a\u007fb", "a\u0085b"]) {
      expect(systemPromptProblem(refused)).toBe(SYSTEM_PROMPT_CONTROL_TEXT);
    }
  });

  test("refuses a blank text, one of line breaks only included", () => {
    for (const blank of ["", "  ", "\n\n"]) {
      expect(systemPromptProblem(blank)).toBe(SYSTEM_PROMPT_BLANK_TEXT);
    }
  });
});

describe("system prompt texts", () => {
  test("the source line names the source and the length in both states", () => {
    expect(systemPromptSourceText(DEFAULT_VIEW)).toBe(
      "Source: Default, 3,926 of 4,000 characters",
    );
    expect(
      systemPromptSourceText({ ...DEFAULT_VIEW, source: "custom", length: 12 }),
    ).toBe("Source: Custom, 12 of 4,000 characters");
  });

  test("the count is spoken only above 3,800", () => {
    const quiet = "a".repeat(SYSTEM_PROMPT_NEAR_LIMIT);
    expect(systemPromptCountText(quiet)).toBe("3,800 of 4,000 characters");
    expect(systemPromptSpokenCount(quiet)).toBe("");
    expect(systemPromptSpokenCount(`${quiet}a`)).toBe(
      "3,801 of 4,000 characters",
    );
  });

  test("Restore default says why it is off for a default text", () => {
    expect(restoreOffReason(DEFAULT_VIEW)).toBe(
      "The text is already the default",
    );
    expect(restoreOffReason({ ...DEFAULT_VIEW, can_restore: true })).toBeNull();
  });
});
