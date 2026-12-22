// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  CORE_UNAVAILABLE,
  NOT_CONNECTED,
  toCoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import {
  createWaitingService,
  type WaitingController,
  type WaitingSnapshot,
} from "../../waiting";
import type { Reference } from "../models/reference";
import {
  beginSend,
  EMPTY_SEND,
  followWaitingList,
  messageOf,
  OUTCOME_UNKNOWN_TEXT,
  readSettled,
  sendQueued,
  sendRefused,
  sendUnanswered,
  SETTLE_GRACE_MS,
  settle,
  unlockUnknown,
  type SendState,
  type SettledEvent,
} from "../models/send";
import { createReferencesService } from "../services/references-service";

const EVENT_RESYNC = "client.resync";
/** The failures that come without an answer of the office, which may have queued the message. */
const UNANSWERED_CODES = [NOT_CONNECTED, CORE_UNAVAILABLE];

/** Starts a timer and returns the function that cancels it. */
export type Schedule = (callback: () => void, delayMs: number) => () => void;

export const scheduleWithTimeout: Schedule = (callback, delayMs) => {
  const timer = setTimeout(callback, delayMs);
  return () => clearTimeout(timer);
};

export interface SendControllerDeps {
  client: CoreClient;
  waiting: Pick<WaitingController, "load" | "subscribe">;
  agentNameOf: (agentId: string) => string;
  /** Says a text for the window's live region to speak. */
  onannounce: (text: string) => void;
  /** Takes the references that a submitted message held out of the tray. */
  onsubmitted: (agentId: string, referenceIds: readonly string[]) => void;
  /** Tells the new state of an agent's sending, so a view can show it. */
  onchange: (agentId: string, state: SendState) => void;
  schedule?: Schedule;
}

/**
 * Owns the sending of the trays, one state per agent: Send, the lock while the
 * message waits, and its outcome by event, by the waiting list, or, when
 * neither tells, as "not known" after a grace time (0091/D14).
 */
export function createSendController(deps: SendControllerDeps) {
  const schedule = deps.schedule ?? scheduleWithTimeout;
  const referencesService = createReferencesService(deps.client);
  const waitingService = createWaitingService(deps.client);
  const states = new Map<string, SendState>();
  const waitingStops = new Map<string, () => void>();
  const graceCancels = new Map<string, () => void>();
  // An event can come before the answer that names its entry.
  const eventsWhileSending = new Map<string, SettledEvent[]>();

  function stateOf(agentId: string): SendState {
    return states.get(agentId) ?? EMPTY_SEND;
  }

  function stopGrace(agentId: string): void {
    graceCancels.get(agentId)?.();
    graceCancels.delete(agentId);
  }

  function stopWatchingWaiting(agentId: string): void {
    waitingStops.get(agentId)?.();
    waitingStops.delete(agentId);
    stopGrace(agentId);
  }

  function startGrace(agentId: string): void {
    if (graceCancels.has(agentId)) return;
    graceCancels.set(
      agentId,
      schedule(() => {
        graceCancels.delete(agentId);
        unlock(agentId);
      }, SETTLE_GRACE_MS),
    );
  }

  function followList(agentId: string, snapshot: WaitingSnapshot): void {
    if (snapshot.phase !== "ready") return;
    const follow = followWaitingList(stateOf(agentId), snapshot.entries);
    publish(agentId, follow.state);
    if (follow.isEntryMissing) startGrace(agentId);
    else stopGrace(agentId);
  }

  // The list is read first, so the first state that the tray sees is a
  // loading one and not a copy from before the send.
  function startWatchingWaiting(agentId: string): void {
    waitingStops.set(agentId, () => {});
    void deps.waiting.load(agentId);
    const stop = deps.waiting.subscribe(agentId, (snapshot) =>
      followList(agentId, snapshot),
    );
    if (waitingStops.has(agentId)) waitingStops.set(agentId, stop);
    else stop();
  }

  function publish(agentId: string, state: SendState): void {
    states.set(agentId, state);
    const isLocked = state.pending?.isLocked === true;
    if (isLocked && !waitingStops.has(agentId)) startWatchingWaiting(agentId);
    if (!isLocked) stopWatchingWaiting(agentId);
    deps.onchange(agentId, state);
  }

  function unlock(agentId: string): void {
    const unlocked = unlockUnknown(stateOf(agentId));
    if (unlocked === stateOf(agentId)) return;
    publish(agentId, unlocked);
    deps.onannounce(OUTCOME_UNKNOWN_TEXT);
  }

  function apply(event: SettledEvent): void {
    const change = settle(
      stateOf(event.agentId),
      event,
      deps.agentNameOf(event.agentId),
    );
    publish(event.agentId, change.state);
    if (change.announcement !== null) deps.onannounce(change.announcement);
    if (change.removedIds.length > 0) {
      deps.onsubmitted(event.agentId, change.removedIds);
    }
  }

  // After a resync an event may have been lost, so a locked entry that the
  // waiting list no longer holds has no outcome to wait for.
  async function recheck(agentId: string): Promise<void> {
    try {
      const list = await waitingService.list(agentId);
      const follow = followWaitingList(stateOf(agentId), list.entries);
      if (follow.isEntryMissing) unlock(agentId);
      else publish(agentId, follow.state);
    } catch {
      // The list stays as it was; the grace time or the next resync decides.
    }
  }

  function recheckLocked(): void {
    for (const [agentId, state] of states) {
      if (state.pending?.isLocked) void recheck(agentId);
    }
  }

  function handleEvent(event: ServerEvent): void {
    if (event.type === EVENT_RESYNC) {
      recheckLocked();
      return;
    }
    const settled = readSettled(event);
    if (settled === null) return;
    if (!stateOf(settled.agentId).isSending) {
      apply(settled);
      return;
    }
    const buffered = eventsWhileSending.get(settled.agentId) ?? [];
    eventsWhileSending.set(settled.agentId, [...buffered, settled]);
  }

  function applyEventsWhileSending(agentId: string): void {
    const buffered = eventsWhileSending.get(agentId) ?? [];
    eventsWhileSending.delete(agentId);
    buffered.forEach(apply);
  }

  return {
    stateOf,

    setMessage(agentId: string, message: string): void {
      publish(agentId, { ...stateOf(agentId), message });
    },

    /** Puts the references in the queue; the references stay in the tray, locked. */
    async send(
      agentId: string,
      references: readonly Reference[],
    ): Promise<void> {
      const before = stateOf(agentId);
      if (before.isSending || before.pending?.isLocked) return;
      publish(agentId, beginSend(before));
      const ids = references.map(({ id }) => id);
      try {
        const answer = await referencesService.send(
          agentId,
          messageOf(before),
          references,
        );
        publish(agentId, sendQueued(stateOf(agentId), answer, ids));
        applyEventsWhileSending(agentId);
      } catch (rejection) {
        eventsWhileSending.delete(agentId);
        const failure = toCoreRequestError(rejection);
        if (UNANSWERED_CODES.includes(failure.code)) {
          publish(agentId, sendUnanswered(stateOf(agentId), ids));
          await recheck(agentId);
          return;
        }
        const refused = sendRefused(stateOf(agentId), failure.message);
        publish(agentId, refused);
        if (refused.outcome !== null) deps.onannounce(refused.outcome);
      }
    },

    /** Drops what the tray of an agent kept about sending, as its tray ends. */
    forget(agentId: string): void {
      stopWatchingWaiting(agentId);
      eventsWhileSending.delete(agentId);
      states.delete(agentId);
      deps.onchange(agentId, EMPTY_SEND);
    },

    /**
     * Reads the waiting list again for each locked message. Call it on each new
     * connection, because an outcome that came while there was none is lost.
     */
    recheckLocked,

    /** Listens for the server's events. Call it once. */
    watch: async (): Promise<void> => {
      try {
        await deps.client.watchEvents(handleEvent);
      } catch {
        // Without events the grace time frees a locked message.
      }
    },
  };
}

export type SendController = ReturnType<typeof createSendController>;
