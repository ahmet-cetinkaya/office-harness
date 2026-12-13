// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient, ServerEvent } from "../../../core/api";
import {
  readCompactionView,
  type CompactionRule,
  type CompactionView,
} from "../models/compaction";

const MALFORMED_ANSWER =
  "The server answered with a compaction state that is unreadable.";
const EVENT_COMPACTION_CHANGED = "compaction.changed";
const EVENT_RESYNC = "client.resync";

export type CompactNowOutcome = "waiting" | "skipped";

export interface CompactNowResult {
  outcome: CompactNowOutcome;
  reason: string | null;
  view: CompactionView;
}

function viewOf(answer: unknown): CompactionView {
  const view = readCompactionView(answer);
  if (view === null) throw new Error(MALFORMED_ANSWER);
  return view;
}

function fieldOf(answer: unknown, name: string): unknown {
  return typeof answer === "object" && answer !== null
    ? (answer as Record<string, unknown>)[name]
    : undefined;
}

/** The typed face of the `compaction.*` requests and event (0060). */
export function createCompactionService(client: CoreClient) {
  const changeListeners = new Set<(event: ServerEvent) => void>();
  let isWatching = false;

  async function watchEvents(): Promise<void> {
    if (isWatching) return;
    isWatching = true;
    try {
      await client.watchEvents((event) => {
        for (const listener of changeListeners) listener(event);
      });
    } catch {
      isWatching = false;
    }
  }

  const get = async (agentId: string): Promise<CompactionView> =>
    viewOf(await client.sendRequest("compaction.get", { agent_id: agentId }));

  return {
    get,
    setRule: async (
      agentId: string,
      rule: CompactionRule,
    ): Promise<CompactionView> =>
      viewOf(
        await client.sendRequest("compaction.set_rule", {
          agent_id: agentId,
          share_level: rule.share_level,
          daily_time: rule.daily_time,
        }),
      ),
    compactNow: async (agentId: string): Promise<CompactNowResult> => {
      const answer = await client.sendRequest("compaction.compact_now", {
        agent_id: agentId,
      });
      const reason = fieldOf(answer, "reason");
      return {
        outcome:
          fieldOf(answer, "outcome") === "skipped" ? "skipped" : "waiting",
        reason: typeof reason === "string" ? reason : null,
        view: viewOf(fieldOf(answer, "view")),
      };
    },
    /**
     * Reads the view now and again after each `compaction.changed` for the
     * agent and after a resync. A read that a newer read overtook is dropped.
     * Returns the stop function, as Svelte effects expect.
     */
    watch(agentId: string, onView: (view: CompactionView) => void): () => void {
      let newestRead = 0;
      let isStopped = false;
      const read = async (): Promise<void> => {
        const readId = ++newestRead;
        try {
          const view = await get(agentId);
          if (!isStopped && readId === newestRead) onView(view);
        } catch {
          // A failed read keeps the view it has; the next change reads again.
        }
      };
      const listener = (event: ServerEvent): void => {
        const isOwnChange =
          event.type === EVENT_COMPACTION_CHANGED && event.agent_id === agentId;
        if (isOwnChange || event.type === EVENT_RESYNC) void read();
      };
      changeListeners.add(listener);
      void watchEvents();
      void read();
      return () => {
        isStopped = true;
        changeListeners.delete(listener);
      };
    },
  };
}

export type CompactionService = ReturnType<typeof createCompactionService>;

const servicesByClient = new WeakMap<CoreClient, CompactionService>();

/**
 * The one service of a client, so that the components of both tabs share one
 * event listener; the client has no way to remove a listener.
 */
export function compactionServiceOf(client: CoreClient): CompactionService {
  let service = servicesByClient.get(client);
  if (service === undefined) {
    service = createCompactionService(client);
    servicesByClient.set(client, service);
  }
  return service;
}
