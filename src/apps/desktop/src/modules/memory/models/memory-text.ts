// SPDX-License-Identifier: AGPL-3.0-or-later

import type {
  EntryKind,
  ItemMark,
  MemoryAuthor,
  MemoryFlag,
  MemoryItem,
} from "./memory-item";

export const MARK_WORDS: Record<ItemMark, string> = {
  pinned: "pinned",
  new: "new",
  changed: "changed",
  waiting: "waiting",
  needs_look: "needs a look",
};

export const KIND_OPTIONS: { value: EntryKind; label: string }[] = [
  { value: "fact", label: "fact" },
  { value: "decision", label: "decision" },
  { value: "how-to", label: "how-to" },
  { value: "warning", label: "warning" },
];

/** What a row says in the place of the kind when it is a proposal. */
const PROPOSAL_WORDS: Record<MemoryItem["item_kind"], string | null> = {
  entry: null,
  proposed_entry: "new entry",
  change: "change",
  removal: "removal",
};

/** "how-to", or "change, how-to" for a proposal. */
export function itemKindText(item: MemoryItem): string {
  const proposal = PROPOSAL_WORDS[item.item_kind];
  return proposal === null ? item.kind : `${proposal}, ${item.kind}`;
}

/** The author with its kind, so that no name can pass for the person. */
export function authorText(author: MemoryAuthor): string {
  return author.kind === "person" ? "you" : `${author.name} (${author.kind})`;
}

/** Why an entry needs a look; `titleOf` names the entry with the similar title. */
export function flagText(
  flag: MemoryFlag,
  titleOf: (entryId: string) => string | null,
): string {
  switch (flag.reason) {
    case "similar_title": {
      const other =
        flag.other_entry_id === null ? null : titleOf(flag.other_entry_id);
      return other === null
        ? "Another entry has nearly the same title"
        : `Nearly the same title as "${other}"`;
    }
    case "not_read":
      return "Not read or confirmed for 90 days";
    case "source_gone":
      return "The source file does not exist any more";
  }
}

/** "3 entries", "1 entry". */
export function entryCountText(count: number): string {
  return `${count} ${count === 1 ? "entry" : "entries"}`;
}
