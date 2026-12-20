// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  NO_PENDING_CHANGE,
  pendingChangeTexts,
  readPendingChange,
} from "./pending-change";

describe("pending change", () => {
  test("an answer with values is a change, and null values are none", () => {
    expect(
      readPendingChange({ pending_command: "tool --x", pending_folder: null }),
    ).toEqual({ command: "tool --x", workingFolder: null });
    expect(
      readPendingChange({ pending_command: null, pending_folder: null }),
    ).toEqual(NO_PENDING_CHANGE);
  });

  test("a bad answer is no change", () => {
    expect(readPendingChange(undefined)).toEqual(NO_PENDING_CHANGE);
    expect(readPendingChange({ pending_command: 5 })).toEqual(
      NO_PENDING_CHANGE,
    );
  });

  test("each waiting field reads as one sentence", () => {
    expect(
      pendingChangeTexts({ command: "tool --x", workingFolder: "/work" }),
    ).toEqual([
      "Pending change of command: tool --x. Applies after the agent stops.",
      "Pending change of working folder: /work. Applies after the agent stops.",
    ]);
  });

  test("no change gives no sentence", () => {
    expect(pendingChangeTexts(NO_PENDING_CHANGE)).toEqual([]);
  });

  test("a control character in the value is shown as text", () => {
    const [text] = pendingChangeTexts({
      command: "a‮b",
      workingFolder: null,
    });
    expect(text).not.toContain("‮");
  });
});
