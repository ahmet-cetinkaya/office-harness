// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  toCoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import {
  notDoneText,
  refusalText,
  savedText,
  withdrawnText,
  type WaitingEntry,
  type WaitingList,
} from "../models/waiting-entry";
import { createWaitingService } from "../services/waiting-service";

export type WaitingPhase = "loading" | "ready" | "error";

/** What one agent's waiting list shows. */
export interface WaitingSnapshot {
  phase: WaitingPhase;
  entries: WaitingEntry[];
  /** The newest refusal or result of the person's own action, for the announcer. */
  announcement: string | null;
  /** Grows with each announcement, so the same text is spoken again. */
  announcementCount: number;
}

export const INITIAL_WAITING: WaitingSnapshot = {
  phase: "loading",
  entries: [],
  announcement: null,
  announcementCount: 0,
};

const EVENT_WAITING_CHANGED = "directive.waiting.changed";
const EVENT_RESYNC = "client.resync";

/**
 * Owns the waiting lists, one state per agent. An agent has a state once its
 * list was asked for; an event for such an agent reads the list again. A list
 * that comes from an action replaces the copy unless a read started after the
 * action was sent, and an answer without a list makes a new read.
 */
export function createWaitingController(client: CoreClient) {
  const service = createWaitingService(client);
  const snapshots = new Map<string, WaitingSnapshot>();
  const listeners = new Map<string, Set<(snapshot: WaitingSnapshot) => void>>();
  // A newer answer ends the right of an older read to publish.
  const newestReads = new Map<string, number>();

  function snapshotOf(agentId: string): WaitingSnapshot {
    return snapshots.get(agentId) ?? INITIAL_WAITING;
  }

  function publish(agentId: string, changes: Partial<WaitingSnapshot>): void {
    const next = { ...snapshotOf(agentId), ...changes };
    snapshots.set(agentId, next);
    for (const listener of listeners.get(agentId) ?? []) listener(next);
  }

  function startRead(agentId: string): number {
    const readId = (newestReads.get(agentId) ?? 0) + 1;
    newestReads.set(agentId, readId);
    return readId;
  }

  function adopt(agentId: string, list: WaitingList): void {
    publish(agentId, { phase: "ready", entries: list.entries });
  }

  async function read(agentId: string): Promise<void> {
    const readId = startRead(agentId);
    try {
      const list = await service.list(agentId);
      if (readId === newestReads.get(agentId)) adopt(agentId, list);
    } catch {
      // A failed read behind a shown list keeps it, so an open edit field
      // and the text typed in it stay.
      const isShown = snapshotOf(agentId).phase === "ready";
      if (readId === newestReads.get(agentId) && !isShown) {
        publish(agentId, { phase: "error" });
      }
    }
  }

  /** Reads the list of an agent, as the Details tab does when it opens. */
  async function load(agentId: string): Promise<void> {
    publish(agentId, { phase: "loading" });
    await read(agentId);
  }

  function announce(agentId: string, announcement: string): void {
    publish(agentId, {
      announcement,
      announcementCount: snapshotOf(agentId).announcementCount + 1,
    });
  }

  /**
   * Takes the list of an answer unless a read started after the action was
   * sent, or reads again when the answer has none.
   */
  async function settle(
    agentId: string,
    readId: number,
    list: WaitingList | null,
    announcement: string,
  ): Promise<void> {
    announce(agentId, announcement);
    if (list === null) {
      await read(agentId);
      return;
    }
    if (readId === newestReads.get(agentId)) adopt(agentId, list);
  }

  async function failed(agentId: string, rejection: unknown): Promise<void> {
    const failure = toCoreRequestError(rejection);
    announce(agentId, notDoneText(failure.message));
    await read(agentId);
  }

  function handleEvent(event: ServerEvent): void {
    if (event.type === EVENT_RESYNC) {
      for (const agentId of snapshots.keys()) void read(agentId);
      return;
    }
    if (event.type !== EVENT_WAITING_CHANGED) return;
    const agentId = event.agent_id;
    if (typeof agentId === "string" && snapshots.has(agentId)) {
      void read(agentId);
    }
  }

  return {
    snapshotOf,

    /**
     * Calls back on each change of one agent's state, starting with the
     * current one. Returns the stop function, as Svelte effects expect.
     */
    subscribe(
      agentId: string,
      listener: (snapshot: WaitingSnapshot) => void,
    ): () => void {
      const forAgent = listeners.get(agentId) ?? new Set();
      forAgent.add(listener);
      listeners.set(agentId, forAgent);
      listener(snapshotOf(agentId));
      return () => forAgent.delete(listener);
    },

    /** Listens for the server's events. Call it once. */
    watch: async (): Promise<void> => {
      try {
        await client.watchEvents(handleEvent);
      } catch {
        // Without events the list stays as the last read left it.
      }
    },

    load,

    /** The Retry button: the same as a load. */
    retry: load,

    /** Withdraws an entry; true when the server withdrew it. */
    withdraw: async (
      agentId: string,
      entry: WaitingEntry,
    ): Promise<boolean> => {
      const readId = startRead(agentId);
      try {
        const answer = await service.withdraw(
          agentId,
          entry.entryId,
          entry.version,
        );
        const announcement = answer.withdrawn
          ? withdrawnText(entry)
          : refusalText(answer.refusal, null);
        await settle(agentId, readId, answer.list, announcement);
        return answer.withdrawn;
      } catch (rejection) {
        await failed(agentId, rejection);
        return false;
      }
    },

    /** Saves a new text for an entry; true when the server saved it. */
    edit: async (
      agentId: string,
      entry: WaitingEntry,
      text: string,
    ): Promise<boolean> => {
      const readId = startRead(agentId);
      try {
        const answer = await service.edit(
          agentId,
          entry.entryId,
          entry.version,
          text,
        );
        const announcement = answer.edited
          ? savedText(entry)
          : refusalText(answer.refusal, answer.rule);
        await settle(agentId, readId, answer.list, announcement);
        return answer.edited;
      } catch (rejection) {
        await failed(agentId, rejection);
        return false;
      }
    },
  };
}

export type WaitingController = ReturnType<typeof createWaitingController>;
