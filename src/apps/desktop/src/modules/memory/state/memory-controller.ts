// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient, ServerEvent } from "../../../core/api";
import type { MemoryScope, NewsByScope } from "../models/memory-scope";
import { createMemoryService } from "../services/memory-service";
import {
  createMemoryListController,
  type MemoryListController,
} from "./memory-list-controller";

/** After each of these the numbers can be others than the ones that show. */
const NEWS_EVENTS: readonly string[] = [
  "memory.changed",
  "memory.scope_removed",
  "client.resync",
];

export const NO_NEWS: NewsByScope = new Map();

/**
 * Owns what is new, changed, or waiting in each memory. It reads
 * `memory.scopes` on load and again after each change, so the marks of the
 * tree and the line of a page stay current in every window (0101/FR-006). It
 * also opens the list of a Memory tab and passes the events on to it, because
 * a listener of the core cannot leave.
 */
export function createMemoryController(client: CoreClient) {
  const service = createMemoryService(client);
  let snapshot: NewsByScope = NO_NEWS;
  const listeners = new Set<(snapshot: NewsByScope) => void>();
  const openLists = new Set<MemoryListController>();
  // Reads can overlap; only the newest one may publish.
  let newestRead = 0;

  async function load(): Promise<void> {
    const readId = ++newestRead;
    try {
      const news = await service.news();
      if (readId !== newestRead) return;
      snapshot = news;
      for (const listener of listeners) listener(snapshot);
    } catch {
      // The marks stay as they are; the next change or connection reads again.
    }
  }

  function handleEvent(event: ServerEvent): void {
    if (NEWS_EVENTS.includes(event.type)) void load();
    for (const list of openLists) list.handleEvent(event);
  }

  return {
    load,
    watch: async (): Promise<void> => {
      try {
        await client.watchEvents(handleEvent);
      } catch {
        // Outside the desktop core there are no events; the load tells it.
      }
    },
    /** The list of a scope for one Memory tab, which closes it. */
    openList(scope: MemoryScope): MemoryListController {
      const list = createMemoryListController(service, scope, () =>
        openLists.delete(list),
      );
      openLists.add(list);
      return list;
    },
    subscribe(listener: (snapshot: NewsByScope) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },
  };
}

export type MemoryController = ReturnType<typeof createMemoryController>;
