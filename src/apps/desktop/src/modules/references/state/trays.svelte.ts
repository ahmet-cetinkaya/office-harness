// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import { createFileViewService, type ReferenceDraft } from "../../files";
import type { WaitingController } from "../../waiting";
import type { Reference } from "../models/reference";
import {
  EMPTY_SEND,
  lockedIdsOf,
  moveUnlocked,
  sendBlock,
  waitingText,
  withoutReferences,
  type SendState,
} from "../models/send";
import {
  addedText,
  addReferences,
  editNote,
  keepTraysOfAgents,
  removeReference,
  trayOf,
  withTray,
  type MoveStep,
  type Trays,
} from "../models/tray";
import { staleQuestion } from "../models/stale";
import { createSendConfirmation } from "./send-confirmation";
import { createSendController } from "./send-controller";
import { createStaleCheck, createStaleSources } from "./stale-check";

const NO_STALE_IDS: ReadonlySet<string> = new Set();

const LOCKED_TEXT = "The reference is locked while its message waits";

/** The reason that the last add was refused, and the tray of the agent it was for. */
interface Refusal {
  agentId: string;
  text: string;
}

export interface TraysDeps {
  client: CoreClient;
  waiting: Pick<WaitingController, "load" | "subscribe">;
  agentNameOf: (agentId: string) => string;
  /** Says a text for the window's live region to speak. */
  onannounce: (text: string) => void;
}

/**
 * The trays of one window, by agent. The app creates it once, so a tray stays
 * while another agent is selected or the connection is lost, and goes only
 * with its references, its agent, or the window (0091/A8).
 */
export function createTrays(deps: TraysDeps) {
  let trays = $state.raw<Trays>({});
  let sends = $state.raw<Readonly<Record<string, SendState>>>({});
  let refusal = $state.raw<Refusal | null>(null);
  // The references that the last check found changed, and the agents whose
  // Send waits for an answer, each with the count that it asks about.
  let staleIds = $state.raw<Readonly<Record<string, ReadonlySet<string>>>>({});
  let staleCounts = $state.raw<Readonly<Record<string, number>>>({});
  let createdCount = 0;
  const fileService = createFileViewService(deps.client);

  const sending = createSendController({
    ...deps,
    onsubmitted: (agentId, referenceIds) =>
      setTray(agentId, withoutReferences(trayOf(trays, agentId), referenceIds)),
    onchange: (agentId, state) => {
      sends = { ...sends, [agentId]: state };
    },
  });

  const staleCheck = createStaleCheck({
    sourcesOf: (agentId) => createStaleSources(agentId, fileService),
    onchange: (agentId, ids) => {
      staleIds = { ...staleIds, [agentId]: ids };
    },
  });

  const confirmation = createSendConfirmation({
    check: staleCheck.check,
    send: (agentId) => sending.send(agentId, trayOf(trays, agentId)),
    onchange: (agentId, count) => {
      const next = { ...staleCounts };
      if (count === null) delete next[agentId];
      else next[agentId] = count;
      staleCounts = next;
    },
  });

  function createId(): string {
    createdCount += 1;
    return `reference-${createdCount}`;
  }

  // An empty tray has nothing left to send, so its outcome goes with it.
  function setTray(agentId: string, tray: readonly Reference[]): void {
    trays = withTray(trays, agentId, tray);
    refusal = null;
    if (tray.length === 0) forgetTray(agentId);
  }

  function forgetTray(agentId: string): void {
    sending.forget(agentId);
    confirmation.cancel(agentId);
  }

  function sendOf(agentId: string): SendState {
    return sends[agentId] ?? EMPTY_SEND;
  }

  function isLocked(agentId: string, id: string): boolean {
    return lockedIdsOf(sendOf(agentId)).includes(id);
  }

  return {
    trayOf(agentId: string): readonly Reference[] {
      return trayOf(trays, agentId);
    },
    /** The reason that the last add for this agent was refused, or null. */
    refusalOf(agentId: string): string | null {
      return refusal?.agentId === agentId ? refusal.text : null;
    },
    /** Adds the drafts to the tray of the agent; returns the text to announce. */
    add(
      agentId: string,
      agentName: string,
      drafts: readonly ReferenceDraft[],
    ): string {
      const change = addReferences(
        trayOf(trays, agentId),
        agentId,
        drafts,
        createId,
      );
      if (change.refusal !== null) {
        refusal = { agentId, text: change.refusal };
        return change.refusal;
      }
      setTray(agentId, change.tray);
      return addedText(drafts.length, change.tray.length, agentName);
    },
    /** Sets a note; returns the reason it was refused, or null. */
    setNote(agentId: string, id: string, note: string): string | null {
      if (isLocked(agentId, id)) return LOCKED_TEXT;
      const change = editNote(trayOf(trays, agentId), id, note);
      if (change.refusal === null) setTray(agentId, change.tray);
      return change.refusal;
    },
    move(agentId: string, id: string, step: MoveStep): void {
      const lockedIds = lockedIdsOf(sendOf(agentId));
      setTray(
        agentId,
        moveUnlocked(trayOf(trays, agentId), id, step, lockedIds),
      );
    },
    remove(agentId: string, id: string): void {
      if (isLocked(agentId, id)) return;
      setTray(agentId, removeReference(trayOf(trays, agentId), id));
    },
    /** Removes the references that no waiting message holds. */
    removeAll(agentId: string): void {
      const lockedIds = lockedIdsOf(sendOf(agentId));
      const locked = trayOf(trays, agentId).filter(({ id }) =>
        lockedIds.includes(id),
      );
      setTray(agentId, locked);
    },
    isLocked,
    sendOf,
    /** Why Send is not offered for an agent in this status, or null. */
    sendBlockOf(agentId: string, status: string): string | null {
      return sendBlock(status, sendOf(agentId));
    },
    /** "Waiting, place <n>, <reason>" while a message of this tray waits, or null. */
    waitingTextOf(agentId: string): string | null {
      return waitingText(sendOf(agentId));
    },
    setMessage(agentId: string, message: string): void {
      sending.setMessage(agentId, message);
    },
    /**
     * Checks the references and puts them in the agent's queue, or asks first
     * when one changed; they stay, locked, until the outcome.
     */
    send(agentId: string): Promise<void> {
      const state = sendOf(agentId);
      if (state.isSending || state.pending?.isLocked) return Promise.resolve();
      return confirmation.request(agentId, trayOf(trays, agentId));
    },
    /** The question that Send asks while references changed, or null. */
    sendQuestionOf(agentId: string) {
      const count = staleCounts[agentId];
      return count === undefined ? null : staleQuestion(count);
    },
    confirmSend(agentId: string): Promise<void> {
      return confirmation.confirm(agentId);
    },
    cancelSend(agentId: string): void {
      confirmation.cancel(agentId);
    },
    /** Whether the last check found the reference changed; never for a locked one. */
    isStale(agentId: string, id: string): boolean {
      return (
        !isLocked(agentId, id) && (staleIds[agentId] ?? NO_STALE_IDS).has(id)
      );
    },
    /** Checks the unlocked references now and every 5 seconds; returns the function that stops it. */
    watchStale(agentId: string): () => void {
      return staleCheck.watch(agentId, () =>
        trayOf(trays, agentId).filter(({ id }) => !isLocked(agentId, id)),
      );
    },
    /** Listens for the outcome events. Call it once. */
    watch: sending.watch,
    /** Asks again about the messages that wait. Call it on each new connection. */
    recheckLocked: sending.recheckLocked,
    /** Drops the trays of agents that were deleted or archived; true when one went. */
    forgetMissingAgent(
      agentIds: readonly string[],
      archivedAgentIds: readonly string[],
    ): boolean {
      const kept = keepTraysOfAgents(trays, agentIds, archivedAgentIds);
      if (kept === trays) return false;
      for (const agentId of Object.keys(trays)) {
        if (!(agentId in kept)) forgetTray(agentId);
      }
      trays = kept;
      return true;
    },
  };
}

export type TrayStore = ReturnType<typeof createTrays>;
