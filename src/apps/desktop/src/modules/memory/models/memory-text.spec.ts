// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { memoryItem } from "./memory-fixture";
import { authorText, flagText, itemKindText } from "./memory-text";

describe("the words of a memory", () => {
  test("a proposal says what it proposes beside the kind of its entry", () => {
    expect(itemKindText(memoryItem("a", { kind: "how-to" }))).toBe("how-to");
    expect(itemKindText(memoryItem("a", { item_kind: "removal" }))).toBe(
      "removal, fact",
    );
  });

  test("an agent that is named like the person is still an agent (0101/FR-001)", () => {
    expect(authorText({ kind: "person", id: null, name: "Ahmet" })).toBe("you");
    expect(authorText({ kind: "agent", id: "a", name: "you" })).toBe(
      "you (agent)",
    );
  });

  test("a similar title names the other entry when the list has it", () => {
    const flag = {
      reason: "similar_title",
      other_entry_id: "b",
      found_at: 1,
    } as const;

    expect(flagText(flag, () => "Port")).toBe(
      'Nearly the same title as "Port"',
    );
    expect(flagText(flag, () => null)).toBe(
      "Another entry has nearly the same title",
    );
  });
});
