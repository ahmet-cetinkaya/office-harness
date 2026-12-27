// SPDX-License-Identifier: AGPL-3.0-or-later

import { toCoreRequestError, type ServerEvent } from "../../../core/api";
import {
  newestFirst,
  type MemoryItem,
  type MemoryListCounts,
} from "../models/memory-item";
import { scopeKey, type MemoryScope } from "../models/memory-scope";
import type { MemoryService } from "../services/memory-service";

export interface MemoryListSnapshot {
  phase: "loading" | "ready" | "failed";
  /** Why the last reading failed, or null. */
  failure: string | null;
  /** The items, the newest change first. */
  items: MemoryItem[];
  counts: MemoryListCounts;
}

export const INITIAL_MEMORY_LIST: MemoryListSnapshot = {
  phase: "loading",
  failure: null,
  items: [],
  counts: { active: 0, waiting: 0, needs_look: 0, archived: 0, rejected: 0 },
};

const EVENT_CHANGED = "memory.changed";
const EVENT_RESYNC = "client.resync";
const REQUEST_FAILED = "The request failed.";

/**
 * Owns the list of one Memory tab while it is open. It reads the list again
 * after each change, and tells the office what the person has now seen. An
 * entry that was new or changed at one reading keeps that mark here until the
 * tab closes, although the office counts it as seen (0101/FR-006).
 */
export function createMemoryListController(
  service: MemoryService,
  scope: MemoryScope,
  onClose: () => void,
) {
  const key = scopeKey(scope);
  const listeners = new Set<(snapshot: MemoryListSnapshot) => void>();
  const freshMarks = new Map<string, "new" | "changed">();
  let snapshot = INITIAL_MEMORY_LIST;
  let isOpen = true;
  let newestRead = 0;
  let seenChange = -1;

  function publish(changes: Partial<MemoryListSnapshot>): void {
    snapshot = { ...snapshot, ...changes };
    for (const listener of listeners) listener(snapshot);
  }

  function keepFreshMark(item: MemoryItem): MemoryItem {
    const mark = item.marks.find(
      (known) => known === "new" || known === "changed",
    );
    if (mark !== undefined) {
      freshMarks.set(item.item_id, mark);
      return item;
    }
    const kept = freshMarks.get(item.item_id);
    return kept === undefined
      ? item
      : { ...item, marks: [kept, ...item.marks] };
  }

  async function markSeen(newestChange: number): Promise<void> {
    if (newestChange <= seenChange) return;
    seenChange = newestChange;
    try {
      await service.markSeen(scope, newestChange);
    } catch {
      // The mark then stays in the tree; the next reading tells the office.
      seenChange = -1;
    }
  }

  async function load(): Promise<void> {
    const readId = ++newestRead;
    const isStale = () => !isOpen || readId !== newestRead;
    try {
      const list = await service.list(scope);
      if (isStale()) return;
      publish({
        phase: "ready",
        failure: null,
        items: newestFirst(list.items.map(keepFreshMark)),
        counts: list.counts,
      });
      await markSeen(list.newest_change);
    } catch (rejection) {
      if (isStale()) return;
      publish({
        phase: "failed",
        failure: toCoreRequestError(rejection).message || REQUEST_FAILED,
      });
    }
  }

  function handleEvent(event: ServerEvent): void {
    const isOwnChange =
      event.type === EVENT_CHANGED &&
      scopeKey(event.scope as MemoryScope) === key;
    if (isOwnChange || event.type === EVENT_RESYNC) void load();
  }

  return {
    load,
    handleEvent,
    /** The tab closed: nothing is read or marked as seen any more. */
    close(): void {
      isOpen = false;
      onClose();
    },
    subscribe(listener: (snapshot: MemoryListSnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },
  };
}

export type MemoryListController = ReturnType<
  typeof createMemoryListController
>;
