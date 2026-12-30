// SPDX-License-Identifier: AGPL-3.0-or-later

import { toCoreRequestError, type ServerEvent } from "../../../core/api";
import type { EntryContent } from "../models/memory-entry";
import {
  INITIAL_CHECKS,
  type MemoryChecks,
  type OpenReview,
  type ReviewAgent,
  type WeeklyReviewChoice,
} from "../models/memory-checks";
import {
  newestFirst,
  type MemoryItem,
  type MemoryListCounts,
} from "../models/memory-item";
import { scopeKey, type MemoryScope } from "../models/memory-scope";
import type { UndoPreview } from "../models/memory-undo";
import type { MemoryService, UndoTarget } from "../services/memory-service";
import {
  createOpenEntryController,
  failureText,
  type ActionResult,
  type OpenEntry,
} from "./open-entry-controller";

export type { ActionResult, OpenEntry };

export type UndoPreviewAnswer =
  { kind: "ready"; preview: UndoPreview } | { kind: "failed"; message: string };

export type ReviewAgentsAnswer =
  | { kind: "ready"; agents: ReviewAgent[] }
  | { kind: "failed"; message: string };

/** What an undo came to; "changed" when its list is not true any more. */
export type UndoResult =
  | { kind: "done" }
  | { kind: "changed"; preview: UndoPreview }
  | { kind: "failed"; message: string };

export interface MemoryTabSnapshot {
  phase: "loading" | "ready" | "failed";
  /** Why the last reading failed, or null. */
  failure: string | null;
  /** The items, the newest change first. */
  items: MemoryItem[];
  counts: MemoryListCounts;
  checks: MemoryChecks;
  /** The review that runs now, or null. */
  review: OpenReview | null;
  /** The entries of agents that came with the last reading, after the first;
   * a new object for each reading. */
  arrival: { count: number };
  open: OpenEntry | null;
}

export const INITIAL_MEMORY_TAB: MemoryTabSnapshot = {
  phase: "loading",
  failure: null,
  items: [],
  counts: { active: 0, waiting: 0, needs_look: 0, archived: 0, rejected: 0 },
  checks: INITIAL_CHECKS,
  review: null,
  arrival: { count: 0 },
  open: null,
};

const EVENT_CHANGED = "memory.changed";
const EVENT_RESYNC = "client.resync";
const CONFLICT = "conflict";

/** The list as it is now, from the refusal of an undo whose list was old. */
function newUndoPreview(rejection: unknown): UndoPreview | null {
  const { code, fields } = toCoreRequestError(rejection);
  if (code !== CONFLICT) return null;
  return (fields as { preview?: UndoPreview } | undefined)?.preview ?? null;
}

/**
 * Owns the list and the open entry of one Memory tab while it is open. It reads
 * both again after each change, and tells the office what the person has now
 * seen, which is only what stood on the screen. An entry that was new or
 * changed at one reading keeps that mark here until the tab closes, although
 * the office counts it as seen (0101/FR-006).
 */
export function createMemoryTabController(
  service: MemoryService,
  scope: MemoryScope,
  onClose: () => void,
) {
  const key = scopeKey(scope);
  const listeners = new Set<(snapshot: MemoryTabSnapshot) => void>();
  const freshMarks = new Map<string, "new" | "changed">();
  let snapshot = INITIAL_MEMORY_TAB;
  let isOpen = true;
  let newestRead = 0;
  let seenChange = -1;
  /** The newest change of the list that shows. */
  let shownChange = -1;
  let isOnScreen = false;

  function publish(changes: Partial<MemoryTabSnapshot>): void {
    snapshot = { ...snapshot, ...changes };
    for (const listener of listeners) listener(snapshot);
  }

  const openEntry = createOpenEntryController(service, (open) =>
    publish({ open }),
  );
  const { act } = openEntry;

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

  async function markSeen(): Promise<void> {
    if (!isOnScreen || shownChange <= seenChange) return;
    seenChange = shownChange;
    try {
      await service.markSeen(scope, shownChange);
    } catch {
      // The mark then stays in the tree; the next reading tells the office.
      seenChange = -1;
    }
  }

  /** The entries of agents that the reading before this one did not have. */
  function countArrived(items: readonly MemoryItem[]): number {
    if (snapshot.phase !== "ready") return 0;
    const known = new Set(snapshot.items.map((item) => item.item_id));
    return items.filter(
      (item) => !known.has(item.item_id) && item.author.kind !== "person",
    ).length;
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
        checks: list.checks,
        review: list.review,
        arrival: { count: countArrived(list.items) },
      });
      shownChange = list.newest_change;
      await markSeen();
    } catch (rejection) {
      if (isStale()) return;
      // A list that shows stays, with the reason above it, so that no typed
      // text goes with it.
      publish({
        phase: snapshot.phase === "ready" ? "ready" : "failed",
        failure: failureText(rejection),
      });
    }
  }

  function handleEvent(event: ServerEvent): void {
    const isOwnChange =
      event.type === EVENT_CHANGED &&
      scopeKey(event.scope as MemoryScope) === key;
    if (!isOwnChange && event.type !== EVENT_RESYNC) return;
    void load();
    void openEntry.reload();
  }

  return {
    load,
    handleEvent,
    /** The list came on the screen, or something hides it now. */
    setOnScreen(next: boolean): void {
      isOnScreen = next;
      void markSeen();
    },
    openEntry: openEntry.open,
    reloadEntry: openEntry.reload,
    closeEntry: openEntry.close,

    add: (content: EntryContent) => openEntry.add(scope, content),
    ...openEntry.changes,

    setDailyCheck: (isOn: boolean) =>
      act(() => service.setDailyCheck(scope, isOn)),
    /** Null turns the weekly review off. */
    setWeeklyReview: (choice: WeeklyReviewChoice | null) =>
      act(() => service.setWeeklyReview(scope, choice)),
    startReview: (agentId: string) =>
      act(() => service.startReview(scope, agentId)),
    endReview: (reviewId: string) => act(() => service.endReview(reviewId)),
    reviewAgents: async (): Promise<ReviewAgentsAnswer> => {
      try {
        return { kind: "ready", agents: await service.reviewAgents(scope) };
      } catch (rejection) {
        return { kind: "failed", message: failureText(rejection) };
      }
    },

    /** Without a target the preview names only who wrote here. */
    previewUndo: async (
      target: UndoTarget | null,
    ): Promise<UndoPreviewAnswer> => {
      try {
        return {
          kind: "ready",
          preview: await service.previewUndo(scope, target),
        };
      } catch (rejection) {
        return { kind: "failed", message: failureText(rejection) };
      }
    },
    runUndo: async (
      target: UndoTarget,
      planId: string,
    ): Promise<UndoResult> => {
      try {
        await service.runUndo(scope, target, planId);
        return { kind: "done" };
      } catch (rejection) {
        const preview = newUndoPreview(rejection);
        return preview === null
          ? { kind: "failed", message: failureText(rejection) }
          : { kind: "changed", preview };
      }
    },

    /** The tab closed: nothing is read or marked as seen any more. */
    close(): void {
      isOpen = false;
      openEntry.end();
      onClose();
    },
    subscribe(listener: (snapshot: MemoryTabSnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },
  };
}

export type MemoryTabController = ReturnType<typeof createMemoryTabController>;
