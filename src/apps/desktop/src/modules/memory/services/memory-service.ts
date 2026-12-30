// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import {
  entryOf,
  type EntryContent,
  type EntryHead,
  type EntryLinks,
  type EntryPart,
  type MemoryEntry,
} from "../models/memory-entry";
import {
  INITIAL_CHECKS,
  type MemoryChecks,
  type ReviewAgent,
  type WeeklyReviewChoice,
} from "../models/memory-checks";
import type { GraphEntry, MemoryGraph } from "../models/memory-graph";
import type { MemoryList } from "../models/memory-item";
import {
  readScopeNews,
  type MemoryScope,
  type NewsByScope,
} from "../models/memory-scope";
import type { UndoPreview } from "../models/memory-undo";
import { readPages, type MemoryPage } from "./memory-pages";

/** An office without the daily check sends only the time of the last one. */
type ListPage = Omit<MemoryList, "checks"> &
  MemoryPage & { checks: Partial<MemoryChecks> };
type EntryPage = EntryHead &
  Partial<EntryLinks> &
  MemoryPage & { parts: EntryPart[] };

type GraphPage = MemoryPage & { revision: string; entries: GraphEntry[] };

/** The answer to a search; its revision is compared with that of the graph. */
export interface GraphMatches {
  revision: string;
  entry_ids: string[];
}

/** The entry that a change is about, in the version that the window shows. */
export interface EntryAtVersion {
  entry_id: string;
  version: number;
}

export type Decision = "approve" | "approve_edited" | "reject";

/** Where a save goes: a new entry of a scope, or a new version of an entry. */
export type SaveTarget = { scope: MemoryScope } | EntryAtVersion;

/** Whose writes an undo takes back, and since when (Unix ms). */
export interface UndoTarget {
  agent_id: string;
  since: number;
}

/** The typed face of the `memory.*` requests of the person (0101 contract). */
export function createMemoryService(client: CoreClient) {
  const send = (kind: string, fields?: Record<string, unknown>) =>
    client.sendRequest(kind, fields);
  /** Only the two fields, because the office refuses others by name. */
  const atVersion = ({ entry_id, version }: EntryAtVersion) => ({
    entry_id,
    version,
  });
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
      const { checks, review, counts, newest_change } = pages[0];
      return {
        items: pages.flatMap((page) => page.items),
        checks: { ...INITIAL_CHECKS, ...checks },
        review,
        counts,
        newest_change,
      };
    },

    /** Each active and proposed entry of the office (0119 contract). */
    graph: async (): Promise<MemoryGraph> => {
      const pages = await readPages(
        async (after) => (await send("memory.graph", from(after))) as GraphPage,
      );
      return {
        revision: pages[0].revision,
        entries: pages.flatMap((page) => page.entries),
      };
    },
    /** The entries of `graph` that hold every word, in the text too. */
    searchGraph: async (query: string): Promise<GraphMatches> =>
      (await send("memory.graph.search", { query })) as GraphMatches,

    entry: async (entryId: string): Promise<MemoryEntry> => {
      const pages = await readPages(
        async (after) =>
          (await send("memory.entry", {
            entry_id: entryId,
            ...from(after),
          })) as EntryPage,
      );
      return entryOf(
        pages[0],
        pages.flatMap((page) => page.parts),
      );
    },

    save: async (target: SaveTarget, content: EntryContent): Promise<void> => {
      await send("memory.save", { ...target, ...content });
    },

    pin: async (entry: EntryAtVersion, isPinned: boolean): Promise<void> => {
      await send("memory.pin", { ...atVersion(entry), is_pinned: isPinned });
    },
    confirm: async (entry: EntryAtVersion): Promise<void> => {
      await send("memory.confirm", atVersion(entry));
    },
    archive: async (entry: EntryAtVersion): Promise<void> => {
      await send("memory.archive", atVersion(entry));
    },
    restore: async (entry: EntryAtVersion): Promise<void> => {
      await send("memory.restore", atVersion(entry));
    },
    /** Deletes the entry with its versions and proposals, for good. */
    remove: async (entry: EntryAtVersion): Promise<void> => {
      await send("memory.delete", atVersion(entry));
    },

    /** `version` is that of the entry; `content` is what the person wrote. */
    decide: async (
      itemId: string,
      version: number,
      decision: Decision,
      content?: EntryContent,
    ): Promise<void> => {
      await send("memory.decide", {
        item_id: itemId,
        version,
        decision,
        ...content,
      });
    },

    /** What an undo would do. Without a target only who wrote (0101/FR-004). */
    previewUndo: async (
      scope: MemoryScope,
      target: UndoTarget | null,
    ): Promise<UndoPreview> =>
      (await send("memory.undo.preview", { scope, ...target })) as UndoPreview,
    runUndo: async (
      scope: MemoryScope,
      target: UndoTarget,
      planId: string,
    ): Promise<void> => {
      await send("memory.undo.run", { scope, ...target, plan_id: planId });
    },

    setDailyCheck: async (scope: MemoryScope, isOn: boolean): Promise<void> => {
      await send("memory.checks.set", { scope, daily_check: isOn });
    },
    /** Null turns the weekly review off. */
    setWeeklyReview: async (
      scope: MemoryScope,
      choice: WeeklyReviewChoice | null,
    ): Promise<void> => {
      await send("memory.weekly_review.set", {
        scope,
        ...(choice ?? { is_on: false }),
      });
    },
    reviewAgents: async (scope: MemoryScope): Promise<ReviewAgent[]> => {
      const answer = await send("memory.review.agents", { scope });
      return (answer as { agents: ReviewAgent[] }).agents;
    },
    startReview: async (scope: MemoryScope, agentId: string): Promise<void> => {
      await send("memory.review.start", { scope, agent_id: agentId });
    },
    endReview: async (reviewId: string): Promise<void> => {
      await send("memory.review.end", { review_id: reviewId });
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
