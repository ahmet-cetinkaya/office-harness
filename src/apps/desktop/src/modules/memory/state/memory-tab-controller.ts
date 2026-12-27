// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  fieldFailures,
  reasonText,
  toCoreRequestError,
  type ServerEvent,
} from "../../../core/api";
import type { EntryContent, MemoryEntry } from "../models/memory-entry";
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
import type {
  Decision,
  EntryAtVersion,
  MemoryService,
  UndoTarget,
} from "../services/memory-service";

/** The entry whose page shows in the place of the list. */
export interface OpenEntry {
  entryId: string;
  /** "gone" when it was deleted, here or in another window. */
  phase: "loading" | "ready" | "failed" | "gone";
  failure: string | null;
  entry: MemoryEntry | null;
}

/**
 * What a change of the person came to. A refusal names the field that broke a
 * rule, when there is one, and whether the entry has another version now.
 */
export type ActionResult =
  | { kind: "done" }
  | {
      kind: "refused";
      field: string | null;
      message: string;
      isOutdated: boolean;
    };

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
const REQUEST_FAILED = "The request failed.";
const CONFLICT = "conflict";
const NOT_FOUND = "not_found";

const failureText = (rejection: unknown): string =>
  toCoreRequestError(rejection).message || REQUEST_FAILED;

/** The list as it is now, from the refusal of an undo whose list was old. */
function newUndoPreview(rejection: unknown): UndoPreview | null {
  const { code, fields } = toCoreRequestError(rejection);
  if (code !== CONFLICT) return null;
  return (fields as { preview?: UndoPreview } | undefined)?.preview ?? null;
}

/**
 * Owns the list and the open entry of one Memory tab while it is open. It reads both
 * again after each change, and tells the office what the person has now seen. An
 * entry that was new or changed at one reading keeps that mark here until the
 * tab closes, although the office counts it as seen (0101/FR-006).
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
  let newestEntryRead = 0;
  let seenChange = -1;

  function publish(changes: Partial<MemoryTabSnapshot>): void {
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
      await markSeen(list.newest_change);
    } catch (rejection) {
      if (isStale()) return;
      // A list that shows stays, with the reason above it, so that no typed
      // text goes with it.
      publish({
        phase: snapshot.phase === "ready" ? "ready" : "failed",
        failure: toCoreRequestError(rejection).message || REQUEST_FAILED,
      });
    }
  }

  function publishOpen(changes: Partial<OpenEntry>): void {
    if (snapshot.open === null) return;
    publish({ open: { ...snapshot.open, ...changes } });
  }

  async function loadEntry(): Promise<void> {
    const entryId = snapshot.open?.entryId;
    if (entryId === undefined) return;
    const readId = ++newestEntryRead;
    const isStale = () =>
      !isOpen ||
      readId !== newestEntryRead ||
      snapshot.open?.entryId !== entryId;
    try {
      const entry = await service.entry(entryId);
      if (!isStale()) publishOpen({ phase: "ready", failure: null, entry });
    } catch (rejection) {
      if (isStale()) return;
      const error = toCoreRequestError(rejection);
      const isGone = error.code === NOT_FOUND;
      // An entry that shows stays, for the text that the person types about it.
      if (!isGone && snapshot.open?.entry != null) return;
      publishOpen({
        phase: isGone ? "gone" : "failed",
        failure: isGone ? null : error.message || REQUEST_FAILED,
      });
    }
  }

  /** Runs one change. The event of the office then brings the new state. */
  async function act(work: () => Promise<unknown>): Promise<ActionResult> {
    try {
      await work();
      return { kind: "done" };
    } catch (rejection) {
      const error = toCoreRequestError(rejection);
      const isOutdated = error.code === CONFLICT;
      if (isOutdated) await loadEntry();
      return {
        kind: "refused",
        field: fieldFailures(error)[0]?.field ?? null,
        message: reasonText(error) || REQUEST_FAILED,
        isOutdated,
      };
    }
  }

  function handleEvent(event: ServerEvent): void {
    const isOwnChange =
      event.type === EVENT_CHANGED &&
      scopeKey(event.scope as MemoryScope) === key;
    if (!isOwnChange && event.type !== EVENT_RESYNC) return;
    void load();
    void loadEntry();
  }

  return {
    load,
    handleEvent,
    openEntry(entryId: string): Promise<void> {
      publish({
        open: { entryId, phase: "loading", failure: null, entry: null },
      });
      return loadEntry();
    },
    reloadEntry: loadEntry,
    closeEntry(): void {
      publish({ open: null });
    },

    add: (content: EntryContent) => act(() => service.save({ scope }, content)),
    edit: (entry: EntryAtVersion, content: EntryContent) =>
      act(() =>
        service.save(
          { entry_id: entry.entry_id, version: entry.version },
          content,
        ),
      ),
    pin: (entry: EntryAtVersion, isPinned: boolean) =>
      act(() => service.pin(entry, isPinned)),
    confirm: (entry: EntryAtVersion) => act(() => service.confirm(entry)),
    archive: (entry: EntryAtVersion) => act(() => service.archive(entry)),
    restore: (entry: EntryAtVersion) => act(() => service.restore(entry)),
    remove: (entry: EntryAtVersion) => act(() => service.remove(entry)),
    decide: (
      itemId: string,
      version: number,
      decision: Decision,
      content?: EntryContent,
    ) => act(() => service.decide(itemId, version, decision, content)),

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
