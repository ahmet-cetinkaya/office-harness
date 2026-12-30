// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ServerEvent } from "../../../core/api";
import {
  entriesFor,
  WHOLE_OFFICE,
  type GraphEntry,
  type GraphLook,
} from "../models/memory-graph";
import { scopeKey, type MemoryScope } from "../models/memory-scope";
import type { TypedEntry } from "../models/typed-entry";
import type { MemoryService } from "../services/memory-service";
import {
  createOpenEntryController,
  failureText,
  type OpenEntry,
} from "./open-entry-controller";

/** The two ways to see the same entries. */
export type MemoryShape = "graph" | "list";

export interface MemoryViewSnapshot {
  phase: "loading" | "ready" | "failed";
  /** Why the last reading failed, or null. The last picture stays. */
  failure: string | null;
  /** Every active and proposed entry of the office. */
  entries: GraphEntry[];
  /** Those that match the search and the filters, the newest change first. */
  matches: GraphEntry[];
  look: GraphLook;
  /** What the person chose to see; null until then. */
  chosenShape: MemoryShape | null;
  /** The form for a new entry is open. */
  isAdding: boolean;
  /** The memory that the new entry goes to, by its key; null until the person
   * chose one. */
  addedTo: string | null;
  /** The person wants to leave a form with text that is not saved. */
  isAskingToDiscard: boolean;
  /** What the last change did. */
  resultText: string | null;
  isSearching: boolean;
  /** Why the last search failed, or null. The matches before it stay. */
  searchFailure: string | null;
  /** The entries of agents that came with the last reading, after the first;
   * a new object for each reading. */
  arrival: { entryIds: string[] };
  open: OpenEntry | null;
}

export const INITIAL_MEMORY_VIEW: MemoryViewSnapshot = {
  phase: "loading",
  failure: null,
  entries: [],
  matches: [],
  look: WHOLE_OFFICE,
  chosenShape: null,
  isAdding: false,
  addedTo: null,
  isAskingToDiscard: false,
  resultText: null,
  isSearching: false,
  searchFailure: null,
  arrival: { entryIds: [] },
  open: null,
};

/** After each of these the picture can be another one. */
const PICTURE_EVENTS: readonly string[] = [
  "memory.changed",
  "memory.scope_removed",
  "client.resync",
];

/**
 * Owns what the Memory view shows of the whole office: the entries, the search
 * and the filters, and the open entry. One reading marks nothing as seen
 * (0119/FR-003).
 */
export function createMemoryViewController(service: MemoryService) {
  const listeners = new Set<(snapshot: MemoryViewSnapshot) => void>();
  let snapshot = INITIAL_MEMORY_VIEW;
  let revision: string | null = null;
  /** The matches of the last search that came back; null without a search. */
  let found: ReadonlySet<string> | null = null;
  let newestRead = 0;
  let newestSearch = 0;

  function publish(changes: Partial<MemoryViewSnapshot>): void {
    snapshot = { ...snapshot, ...changes };
    snapshot.matches = entriesFor(snapshot.entries, snapshot.look, found);
    for (const listener of listeners) listener(snapshot);
  }

  let typed: TypedEntry | null = null;
  /** What the person asked for while the form held text. */
  let pendingLeave: (() => void) | null = null;

  const openEntry = createOpenEntryController(service, (open) =>
    publish({ open }),
  );

  function arrivedFrom(entries: readonly GraphEntry[]): string[] {
    if (snapshot.phase !== "ready") return [];
    const known = new Set(snapshot.entries.map((entry) => entry.entry_id));
    return entries
      .filter(
        (entry) => !known.has(entry.entry_id) && entry.author.kind !== "person",
      )
      .map((entry) => entry.entry_id);
  }

  async function load(): Promise<void> {
    const readId = ++newestRead;
    try {
      const graph = await service.graph();
      if (readId !== newestRead) return;
      revision = graph.revision;
      publish({
        phase: "ready",
        failure: null,
        entries: graph.entries,
        arrival: { entryIds: arrivedFrom(graph.entries) },
      });
      // The words can stand in other entries now.
      if (snapshot.look.query.trim() !== "") await search();
    } catch (rejection) {
      if (readId !== newestRead) return;
      publish({
        phase: snapshot.phase === "ready" ? "ready" : "failed",
        failure: failureText(rejection),
      });
    }
  }

  async function search(): Promise<void> {
    const searchId = ++newestSearch;
    const query = snapshot.look.query.trim();
    if (query === "") {
      found = null;
      publish({ isSearching: false, searchFailure: null });
      return;
    }
    publish({ isSearching: true });
    try {
      const answer = await service.searchGraph(query);
      if (searchId !== newestSearch) return;
      found = new Set(answer.entry_ids);
      publish({ isSearching: false, searchFailure: null });
      // The answer is about a newer office, whose event is still on its way.
      if (answer.revision !== revision) void reloadOnce(answer.revision);
    } catch (rejection) {
      if (searchId !== newestSearch) return;
      publish({ isSearching: false, searchFailure: failureText(rejection) });
    }
  }

  /** The revision that a search already asked a reading for, so that an office
   * that changes all the time does not make the two call each other forever. */
  let askedRevision: string | null = null;
  async function reloadOnce(newer: string): Promise<void> {
    if (askedRevision === newer) return;
    askedRevision = newer;
    await load();
  }

  function endAdding(resultText: string | null): void {
    typed = null;
    publish({ isAdding: false, resultText });
  }

  /** Runs `leave`, which takes the form away. With text that is not saved it
   * runs only once the person agrees to discard it. */
  function leaveForm(leave: () => void): void {
    if (typed === null) return leave();
    pendingLeave = leave;
    publish({ isAskingToDiscard: true });
  }

  /** Takes away the open entry or the form for a new one, then runs `next`. */
  function leaveDetail(next: () => void): void {
    leaveForm(() => {
      if (snapshot.isAdding) endAdding(null);
      openEntry.close();
      next();
    });
  }

  return {
    load,
    handleEvent(event: ServerEvent): void {
      if (!PICTURE_EVENTS.includes(event.type)) return;
      void load();
      void openEntry.reload();
    },
    /** Changes a part of the search and the filters; the rest stays. */
    look(changes: Partial<GraphLook>): Promise<void> {
      const isNewQuery =
        changes.query !== undefined && changes.query !== snapshot.look.query;
      publish({ look: { ...snapshot.look, ...changes } });
      return isNewQuery ? search() : Promise.resolve();
    },
    /** Takes away the search and the filters, not the chosen memory. */
    clearLook(): Promise<void> {
      publish({ look: { ...WHOLE_OFFICE, scope: snapshot.look.scope } });
      return search();
    },
    /** Null chooses the whole office. */
    choose: (scope: MemoryScope | null): void =>
      leaveDetail(() => publish({ look: { ...snapshot.look, scope } })),
    /** Goes back to the whole office when the chosen memory is none of these;
     * an open entry or form stays (0119, edge cases). */
    keepChoiceAmong(scopes: readonly MemoryScope[]): void {
      const { scope } = snapshot.look;
      if (scope === null) return;
      if (scopes.some((known) => scopeKey(known) === scopeKey(scope))) return;
      publish({ look: { ...snapshot.look, scope: null } });
    },
    leaveDetail,
    searchAgain: search,
    showAs: (chosenShape: MemoryShape) => publish({ chosenShape }),
    startAdding(): void {
      if (snapshot.isAdding) return;
      openEntry.close();
      publish({ isAdding: true, addedTo: null, resultText: null });
    },
    addTo: (addedTo: string) => publish({ addedTo }),
    endAdding,
    /** What the form held when it last showed, so that a look at another view
     * takes no text away. */
    typedText: () => typed,
    keepTyped(next: TypedEntry | null): void {
      typed = next;
    },
    leaveForm,
    keepWriting(): void {
      pendingLeave = null;
      publish({ isAskingToDiscard: false });
    },
    discardAndLeave(): void {
      const leave = pendingLeave;
      pendingLeave = typed = null;
      publish({ isAskingToDiscard: false });
      leave?.();
    },
    showResult: (resultText: string) => publish({ resultText }),
    openEntry(entryId: string): Promise<void> {
      publish({ isAdding: false, resultText: null });
      return openEntry.open(entryId);
    },
    reloadEntry: openEntry.reload,
    closeEntry: openEntry.close,
    add: openEntry.add,
    ...openEntry.changes,
    subscribe(listener: (snapshot: MemoryViewSnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },
  };
}

export type MemoryViewController = ReturnType<
  typeof createMemoryViewController
>;
