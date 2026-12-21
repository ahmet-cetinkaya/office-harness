// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ReferenceDraft } from "../../files";
import type { Reference } from "../models/reference";
import {
  addedText,
  addReferences,
  editNote,
  keepTraysOfAgents,
  moveReference,
  removeReference,
  trayOf,
  withTray,
  type MoveStep,
  type Trays,
} from "../models/tray";

/** The reason that the last add was refused, and the tray of the agent it was for. */
interface Refusal {
  agentId: string;
  text: string;
}

/**
 * The trays of one window, by agent. The window creates it once, so a tray
 * stays while another agent is selected and goes only with its references,
 * its agent, or the window (0091/A8).
 */
export function createTrays() {
  let trays = $state.raw<Trays>({});
  let refusal = $state.raw<Refusal | null>(null);
  let createdCount = 0;

  function createId(): string {
    createdCount += 1;
    return `reference-${createdCount}`;
  }

  function setTray(agentId: string, tray: readonly Reference[]): void {
    trays = withTray(trays, agentId, tray);
    refusal = null;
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
      const change = editNote(trayOf(trays, agentId), id, note);
      if (change.refusal === null) setTray(agentId, change.tray);
      return change.refusal;
    },
    move(agentId: string, id: string, step: MoveStep): void {
      setTray(agentId, moveReference(trayOf(trays, agentId), id, step));
    },
    remove(agentId: string, id: string): void {
      setTray(agentId, removeReference(trayOf(trays, agentId), id));
    },
    removeAll(agentId: string): void {
      setTray(agentId, []);
    },
    /** Drops the trays of agents that were deleted or archived; true when one went. */
    forgetMissingAgent(
      agentIds: readonly string[],
      archivedAgentIds: readonly string[],
    ): boolean {
      const kept = keepTraysOfAgents(trays, agentIds, archivedAgentIds);
      if (kept === trays) return false;
      trays = kept;
      return true;
    },
  };
}

export type TrayStore = ReturnType<typeof createTrays>;
