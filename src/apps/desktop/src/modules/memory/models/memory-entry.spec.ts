// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  changedFields,
  entryOf,
  type EntryHead,
  type EntryProposal,
  type EntryVersion,
} from "./memory-entry";

const AUTHOR = { kind: "agent", id: "a", name: "Ada" } as const;
const CONTENT = {
  title: "Port",
  text: "4100",
  kind: "fact",
  source: null,
} as const;
const HEAD: EntryHead = {
  ...CONTENT,
  entry_id: "entry",
  state: "active",
  version: 2,
  author: AUTHOR,
  changed_at: 5,
  has_person_word: false,
  is_pinned: false,
  flags: [],
  last_read_at: null,
};

const version = (number: number): EntryVersion => ({
  ...CONTENT,
  part_kind: "version",
  number,
  author: AUTHOR,
  written_at: number,
  has_person_word: false,
});

const proposal = (
  id: string,
  madeAt: number,
  state: EntryProposal["state"] = "waiting",
): EntryProposal => ({
  ...CONTENT,
  part_kind: "proposal",
  item_id: id,
  action: "change",
  state,
  base_version: 2,
  reason: null,
  author: AUTHOR,
  made_at: madeAt,
});

describe("an entry of a memory", () => {
  test("has its newest version first and its oldest waiting proposal first", () => {
    const entry = entryOf(HEAD, [
      version(1),
      version(2),
      proposal("late", 9),
      proposal("decided", 1, "rejected"),
      proposal("early", 4),
    ]);

    expect(entry.versions.map((kept) => kept.number)).toEqual([2, 1]);
    expect(entry.waiting.map((kept) => kept.item_id)).toEqual([
      "early",
      "late",
    ]);
    expect(entry.rejected.map((kept) => kept.item_id)).toEqual(["decided"]);
  });

  test("names the fields that a proposal changes", () => {
    const changed = changedFields(CONTENT, {
      ...CONTENT,
      text: "4200",
      source: "docs/run.md",
    });

    expect([...changed]).toEqual(["text", "source"]);
  });
});
