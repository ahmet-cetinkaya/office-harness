// SPDX-License-Identifier: AGPL-3.0-or-later

import type { EntryKind, ItemMark, MemoryAuthor } from "./memory-item";
import { scopeKey, type MemoryScope } from "./memory-scope";

/** One entry of the office without its text (0119 contract). */
export interface GraphEntry {
  entry_id: string;
  scope: MemoryScope;
  title: string;
  kind: EntryKind;
  state: "active" | "proposed";
  author: MemoryAuthor;
  changed_at: number;
  marks: ItemMark[];
  /** The entries that its text links to. */
  links: string[];
}

/** Every entry of the office, all as of one moment. */
export interface MemoryGraph {
  revision: string;
  entries: GraphEntry[];
}

/** The marks that the person can filter by. */
export type GraphMarkFilter = "waiting" | "needs_look" | "pinned";

/** What the person looks for. All of it holds together (0119/FR-009). */
export interface GraphLook {
  query: string;
  /** None chosen means every kind. */
  kinds: ReadonlySet<EntryKind>;
  marks: ReadonlySet<GraphMarkFilter>;
  /** The chosen memory; null for the whole office. */
  scope: MemoryScope | null;
}

export const WHOLE_OFFICE: GraphLook = {
  query: "",
  kinds: new Set(),
  marks: new Set(),
  scope: null,
};

/** True while the search or a filter leaves something out. */
export function isLooking(look: GraphLook): boolean {
  return look.query.trim() !== "" || look.kinds.size > 0 || look.marks.size > 0;
}

/** A proposed entry waits as a whole; an active one waits with a change. */
export function isWaiting(entry: GraphEntry): boolean {
  return entry.state === "proposed" || entry.marks.includes("waiting");
}

function hasMark(entry: GraphEntry, mark: GraphMarkFilter): boolean {
  return mark === "waiting" ? isWaiting(entry) : entry.marks.includes(mark);
}

/**
 * The entries that the list shows and the graph lights, the newest change
 * first. `found` holds the matches of the search; null while there is none.
 */
export function entriesFor(
  entries: readonly GraphEntry[],
  look: GraphLook,
  found: ReadonlySet<string> | null,
): GraphEntry[] {
  const chosen = look.scope === null ? null : scopeKey(look.scope);
  return entries
    .filter(
      (entry) =>
        (chosen === null || scopeKey(entry.scope) === chosen) &&
        (look.kinds.size === 0 || look.kinds.has(entry.kind)) &&
        [...look.marks].every((mark) => hasMark(entry, mark)) &&
        (found === null || found.has(entry.entry_id)),
    )
    .sort((first, second) => second.changed_at - first.changed_at);
}

/** The set with the value when it had none, and without it when it had. */
export function toggled<T>(chosen: ReadonlySet<T>, value: T): ReadonlySet<T> {
  const next = new Set(chosen);
  if (!next.delete(value)) next.add(value);
  return next;
}
