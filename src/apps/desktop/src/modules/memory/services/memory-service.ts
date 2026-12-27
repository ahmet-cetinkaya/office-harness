// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import type { MemoryList } from "../models/memory-item";
import {
  readScopeNews,
  type MemoryScope,
  type NewsByScope,
} from "../models/memory-scope";
import { readPages, type MemoryPage } from "./memory-pages";

type ListPage = MemoryList & MemoryPage;

/** The typed face of the `memory.*` requests of the person (0101 contract). */
export function createMemoryService(client: CoreClient) {
  const send = (kind: string, fields?: Record<string, unknown>) =>
    client.sendRequest(kind, fields);
  /** The field of a page after the first one. */
  const from = (after: string | null) => (after === null ? {} : { after });

  return {
    news: async (): Promise<NewsByScope> =>
      readScopeNews(await send("memory.scopes")),

    list: async (scope: MemoryScope): Promise<MemoryList> => {
      const pages = await readPages(
        async (after) =>
          (await send("memory.list", { scope, ...from(after) })) as ListPage,
      );
      const { counts, newest_change } = pages[0];
      return {
        items: pages.flatMap((page) => page.items),
        counts,
        newest_change,
      };
    },

    /** Marks what a list held as seen, up to its newest change. */
    markSeen: async (
      scope: MemoryScope,
      newestChange: number,
    ): Promise<void> => {
      await send("memory.seen", { scope, newest_change: newestChange });
    },
  };
}

export type MemoryService = ReturnType<typeof createMemoryService>;
