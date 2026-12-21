// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import type { ReferenceDraft } from "../../files";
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
import { createSendController } from "./send-controller";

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
 * The trays of one window, by agent. The window creates it once, so a tray
 * stays while another agent is selected and goes only with its references,
 * its agent, or the window (0091/A8).
 */
export function createTrays(deps: TraysDeps) {
  let trays = $state.raw<Trays>({});
  let sends = $state.raw<Readonly<Record<string, SendState>>>({});
  let refusal = $state.raw<Refusal | null>(null);
  let createdCount = 0;

  const sending = createSendController({
    ...deps,
    onsubmitted: (agentId, referenceIds) =>
      setTray(agentId, withoutReferences(trayOf(trays, agentId), referenceIds)),
    onchange: (agentId, state) => {
      sends = { ...sends, [agentId]: state };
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
    if (tray.length === 0) sending.forget(agentId);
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
    /** Puts the references of the tray in the agent's queue; they stay, locked, until the outcome. */
    send(agentId: string): Promise<void> {
      return sending.send(agentId, trayOf(trays, agentId));
    },
    /** Listens for the outcome events. Call it once. */
    watch: sending.watch,
    /** Drops the trays of agents that were deleted or archived; true when one went. */
    forgetMissingAgent(
      agentIds: readonly string[],
      archivedAgentIds: readonly string[],
    ): boolean {
      const kept = keepTraysOfAgents(trays, agentIds, archivedAgentIds);
      if (kept === trays) return false;
      for (const agentId of Object.keys(trays)) {
        if (!(agentId in kept)) sending.forget(agentId);
      }
      trays = kept;
      return true;
    },
  };
}

export type TrayStore = ReturnType<typeof createTrays>;
