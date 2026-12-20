// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  PROTECTION_FAILED_TEXT,
  protectionLine,
  readProtection,
  type ProtectionView,
} from "./protection";

const read = (
  state: "not_hidden" | "no_session" | "hidden_file_reads",
  reason: string | null,
): ProtectionView => ({ kind: "read", protection: { state, reason } });

describe("protectionLine", () => {
  test("each state has its line and its reason as a sentence", () => {
    expect(
      protectionLine(read("not_hidden", "this system does not allow it")),
    ).toBe(
      "Private files: agents on this machine can read them. This system does not allow it.",
    );
    expect(protectionLine(read("not_hidden", "the move did not finish"))).toBe(
      "Private files: agents on this machine can read them. The move did not finish.",
    );
    expect(protectionLine(read("no_session", null))).toBe(
      "Private files: no agent session is running",
    );
    expect(
      protectionLine(read("no_session", "Windows does not offer this yet")),
    ).toBe(
      "Private files: no agent session is running. Windows does not offer this yet.",
    );
    expect(protectionLine(read("hidden_file_reads", null))).toBe(
      "Private files: hidden from agent file reads",
    );
    expect(protectionLine({ kind: "failed" })).toBe(PROTECTION_FAILED_TEXT);
    expect(protectionLine({ kind: "loading" })).toBe(
      "Loading the protection state",
    );
  });

  // SC-010: no line claims more than the hiding closes (0080 A7).
  test("no state says a plain hidden or hidden from agents", () => {
    const views: ProtectionView[] = [
      read("not_hidden", "this system does not allow it"),
      read("no_session", "Windows does not offer this yet"),
      read("no_session", null),
      read("hidden_file_reads", null),
      { kind: "failed" },
      { kind: "loading" },
    ];
    for (const view of views) {
      const line = protectionLine(view);
      expect(line).not.toContain("hidden from agents");
      const hiddenWithoutItsClaim = line.replace(
        "hidden from agent file reads",
        "",
      );
      expect(hiddenWithoutItsClaim).not.toMatch(/hidden/i);
    }
    expect(protectionLine(read("hidden_file_reads", null))).toContain(
      "hidden from agent file reads",
    );
  });
});

describe("readProtection", () => {
  test("it takes a known state with a reason or null", () => {
    expect(readProtection({ state: "no_session", reason: null })).toEqual({
      state: "no_session",
      reason: null,
    });
    expect(
      readProtection({
        type: "protection.changed",
        state: "not_hidden",
        reason: "x",
      }),
    ).toEqual({ state: "not_hidden", reason: "x" });
  });

  test("it refuses an unknown state or a reason that is not text", () => {
    expect(readProtection({ state: "hidden", reason: null })).toBeNull();
    expect(readProtection({ state: "no_session", reason: 3 })).toBeNull();
    expect(readProtection(null)).toBeNull();
    expect(readProtection("no_session")).toBeNull();
  });
});
