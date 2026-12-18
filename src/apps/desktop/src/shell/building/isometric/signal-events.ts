// SPDX-License-Identifier: AGPL-3.0-or-later

import { ACTION_OK, type ActionEntry } from "../../../modules/audit";

/** The actor text of an entry that an agent made: `agent:<id>`. */
const AGENT_ACTOR_PREFIX = "agent:";

/** The kinds of action of one agent toward another that show a signal (0081/FR-001). */
export const SIGNAL_KINDS: readonly string[] = [
  "directive",
  "report",
  "create",
  "start",
  "stop",
  "new_task",
  "continue",
  "definition_change",
];

/** The two agents of a signal event; the signal runs from sender to receiver. */
export interface SignalPair {
  sender: string;
  receiver: string;
}

/**
 * The sender and the receiver of an action record entry that shows a signal,
 * or null: a refused or failed entry, an entry of the person, a schedule, or
 * the office, an entry with no target or with one agent on both sides, and
 * every other kind show none (0081/FR-001).
 */
export function signalPairOf(entry: ActionEntry): SignalPair | null {
  if (entry.result !== ACTION_OK) return null;
  if (!SIGNAL_KINDS.includes(entry.action)) return null;
  if (!entry.actor.startsWith(AGENT_ACTOR_PREFIX)) return null;
  const sender = entry.actor.slice(AGENT_ACTOR_PREFIX.length);
  const receiver = entry.agent_id;
  if (receiver === null || sender === "" || sender === receiver) return null;
  return { sender, receiver };
}
