// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient, ServerEvent } from "../../../core/api";
import type { MemoryScope, NewsByScope } from "../models/memory-scope";
import { createMemoryViewController } from "./memory-view-controller";
import { createMemoryService } from "../services/memory-service";
import {
  createMemoryTabController,
  type MemoryTabController,
} from "./memory-tab-controller";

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
 * also opens the state of a Memory tab and passes the events on to it, because
 * a listener of the core cannot leave.
 */
export function createMemoryController(client: CoreClient) {
  const service = createMemoryService(client);
  const view = createMemoryViewController(service);
  let snapshot: NewsByScope = NO_NEWS;
  const listeners = new Set<(snapshot: NewsByScope) => void>();
  const openTabs = new Set<MemoryTabController>();
  /** Nothing reads the whole office before the Memory view shows once. */
  let isViewUsed = false;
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
    for (const tab of openTabs) tab.handleEvent(event);
    if (isViewUsed) view.handleEvent(event);
  }

  return {
    load,
    /** The state of the Memory view, one for each window, so that its choices
     * stay while another view shows (0119/FR-012). */
    view,
    loadView(): Promise<void> {
      isViewUsed = true;
      return view.load();
    },
    watch: async (): Promise<void> => {
      try {
        await client.watchEvents(handleEvent);
      } catch {
        // Outside the desktop core there are no events; the load tells it.
      }
    },
    /** The state of one Memory tab, which closes it. */
    openTab(scope: MemoryScope): MemoryTabController {
      const tab = createMemoryTabController(service, scope, () =>
        openTabs.delete(tab),
      );
      openTabs.add(tab);
      return tab;
    },
    subscribe(listener: (snapshot: NewsByScope) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },
  };
}

export type MemoryController = ReturnType<typeof createMemoryController>;
