// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MemoryChecks, OpenReview } from "./memory-checks";

/** What an entry says: a fact, a decision, how to do something, or a warning. */
export type EntryKind = "fact" | "decision" | "how-to" | "warning";

export type EntryState = "active" | "proposed" | "rejected" | "archived";

export type ItemMark = "pinned" | "new" | "changed" | "waiting" | "needs_look";

export interface MemoryAuthor {
  kind: "person" | "agent" | "temp";
  id: string | null;
  name: string;
}

/** A reason of the daily check why an entry needs a look. */
export interface MemoryFlag {
  reason: "similar_title" | "not_read" | "source_gone";
  /** The entry with the similar title. */
  other_entry_id: string | null;
  found_at: number;
}

/** One row of the list: an entry, or a proposal about one (0101 contract). */
export interface MemoryItem {
  item_id: string;
  entry_id: string;
  proposal_id: string | null;
  item_kind: "entry" | "proposed_entry" | "change" | "removal";
  title: string;
  text: string;
  kind: EntryKind;
  source: string | null;
  state: EntryState;
  version: number;
  author: MemoryAuthor;
  changed_at: number;
  /** Why an agent wants the entry removed. */
  reason: string | null;
  /** The version that a change or a removal is about. */
  base_version: number | null;
  marks: ItemMark[];
  flags: MemoryFlag[];
}

/** The numbers of a scope, archived and rejected ones apart. */
export interface MemoryListCounts {
  active: number;
  waiting: number;
  needs_look: number;
  archived: number;
  rejected: number;
}

/** The whole list of one scope, put together from its pages. */
export interface MemoryList {
  items: MemoryItem[];
  counts: MemoryListCounts;
  checks: MemoryChecks;
  /** The review that runs now, or null. */
  review: OpenReview | null;
  /** The newest change that the first page held. */
  newest_change: number;
}

/** Newest change first; equal times keep the order of their ids. */
export function newestFirst(items: readonly MemoryItem[]): MemoryItem[] {
  return [...items].sort(
    (first, second) => second.changed_at - first.changed_at,
  );
}
