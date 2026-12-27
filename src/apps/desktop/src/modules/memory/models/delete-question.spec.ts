// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { deletedEntriesText, deleteQuestionText } from "./delete-question";

describe("the memory line of a delete question (0100/FR-007)", () => {
  test("it names the number of entries", () => {
    expect(deletedEntriesText(12)).toBe(
      "12 memory entries are deleted with it",
    );
    expect(deletedEntriesText(1)).toBe("1 memory entry is deleted with it");
    expect(deletedEntriesText(0)).toBe("No memory entries");
  });

  test("a question that is asked again says that the number changed", () => {
    expect(deleteQuestionText({ phase: "counted", entryCount: 13 }, true)).toBe(
      "The number of memory entries changed. 13 memory entries are deleted with it",
    );
  });

  test("a failed count says why nothing can be deleted", () => {
    expect(
      deleteQuestionText(
        { phase: "failed", reason: "the disk is full" },
        false,
      ),
    ).toContain("nothing can be deleted now: the disk is full");
  });
});
