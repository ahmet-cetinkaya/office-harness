// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ServerEvent } from "../../../core/api";
import { isActive } from "../../agent";
import {
  readWaitReason,
  waitingVisibleText,
  waitReasonText,
  type WaitReason,
  type WaitingEntry,
} from "../../waiting";
import type { Reference } from "./reference";
import { moveReference, type MoveStep } from "./tray";

/** How long the tray waits for the outcome event after its entry left the waiting list. */
export const SETTLE_GRACE_MS = 5_000;

export const SETTLED_EVENT = "agent.references.settled";

export const NOT_RUNNING_TEXT = "The agent does not run";
export const MESSAGE_WAITS_TEXT = "A references message waits";
export const SENDING_TEXT = "Sending the references";
export const OUTCOME_UNKNOWN_TEXT = "The outcome is not known";
export const NOT_SUBMITTED_TEXT =
  "The text is in the terminal input line and was not sent.";

const NOT_SENT_PREFIX = "Not sent: ";
const OUTCOME_SUBMITTED = "submitted";
const OUTCOME_NOT_SUBMITTED = "not_submitted";
const STATUS_ASLEEP = "asleep";
const REFERENCES_ENTRY_KIND = "references";
const PERSON_SENDER_KIND = "person";

/** Where a waiting references message stands in the queue of its agent. */
export interface WaitingPlace {
  place: number;
  reasonText: string;
}

/** The message that Send put in the queue, and the references it holds. */
export interface PendingSend {
  /** The id of the queued entry, or null while the answer that names it is lost. */
  entryId: string | null;
  referenceIds: readonly string[];
  /**
   * True while the message waits. False once its outcome is not known: the
   * references are free again, and the id stays for a late event.
   */
  isLocked: boolean;
  waiting: WaitingPlace | null;
}

/** What the tray of one agent shows about sending. */
export interface SendState {
  /** The words before the references; the person's own text. */
  message: string;
  /** True from the press of Send to the answer of the request. */
  isSending: boolean;
  pending: PendingSend | null;
  /** The last outcome that the tray keeps showing, as text, or null. */
  outcome: string | null;
}

export const EMPTY_SEND: SendState = {
  message: "",
  isSending: false,
  pending: null,
  outcome: null,
};

/** The answer of `agent.references.send` (contract section 2). */
export interface SendAnswer {
  entryId: string;
  position: number;
  reason: WaitReason;
}

/** The event `agent.references.settled` (contract section 7). */
export interface SettledEvent {
  agentId: string;
  entryId: string;
  outcome: string;
  reason: string | null;
}

/** What a settled event did: the new state, the references to drop, and the text to announce. */
export interface SendChange {
  state: SendState;
  removedIds: readonly string[];
  announcement: string | null;
}

/** The waiting list read for a locked message: the state, and whether its entry is gone. */
export interface WaitingFollow {
  state: SendState;
  isEntryMissing: boolean;
}

/** Why Send is not offered, or null when it is. */
export function sendBlock(status: string, send: SendState): string | null {
  if (send.pending?.isLocked) return MESSAGE_WAITS_TEXT;
  if (send.isSending) return SENDING_TEXT;
  const isRunning = isActive(status) || status === STATUS_ASLEEP;
  return isRunning ? null : NOT_RUNNING_TEXT;
}

export function lockedIdsOf(send: SendState): readonly string[] {
  return send.pending?.isLocked ? send.pending.referenceIds : [];
}

/** "Waiting, place <n>, <reason>" while a message waits, or null. */
export function waitingText(send: SendState): string | null {
  const pending = send.pending;
  if (pending === null || !pending.isLocked) return null;
  if (pending.waiting === null) return "Waiting";
  return `Waiting, place ${pending.waiting.place}, ${pending.waiting.reasonText}`;
}

export function beginSend(send: SendState): SendState {
  return { ...send, isSending: true, outcome: null };
}

/** The tray after the office queued the message: its references are locked. */
export function sendQueued(
  send: SendState,
  answer: SendAnswer,
  referenceIds: readonly string[],
): SendState {
  return {
    ...send,
    isSending: false,
    outcome: null,
    pending: {
      entryId: answer.entryId,
      referenceIds,
      isLocked: true,
      waiting: {
        place: answer.position,
        reasonText: waitReasonText(answer.reason),
      },
    },
  };
}

function notSentText(reason: string): string {
  return `${NOT_SENT_PREFIX}${waitingVisibleText(reason)}`;
}

/** The tray after the office refused the request: nothing is locked, and the reason shows. */
export function sendRefused(send: SendState, reason: string): SendState {
  return { ...send, isSending: false, outcome: notSentText(reason) };
}

/**
 * The tray after the answer of the request was lost: the office may hold the
 * message, so its references stay locked until the waiting list tells.
 */
export function sendUnanswered(
  send: SendState,
  referenceIds: readonly string[],
): SendState {
  return {
    ...send,
    isSending: false,
    pending: { entryId: null, referenceIds, isLocked: true, waiting: null },
  };
}

/** The words before the references; they are kept as typed and sent as none when blank. */
export function messageOf(send: SendState): string | null {
  return send.message.trim() === "" ? null : send.message;
}

/** The request `agent.references.send` for the references of a tray (contract section 1). */
export function sendRequestFields(
  agentId: string,
  message: string | null,
  references: readonly Reference[],
): Record<string, unknown> {
  return {
    agent_id: agentId,
    message,
    references: references.map((reference) => ({
      path: reference.path,
      side: reference.side,
      source: reference.source,
      first: reference.first,
      last: reference.last,
      note: reference.note === "" ? null : reference.note,
      commit: reference.commit,
    })),
  };
}

export function readSendAnswer(answer: unknown): SendAnswer {
  const record = answer as Record<string, unknown> | null;
  if (
    typeof record?.entry_id !== "string" ||
    typeof record.position !== "number"
  ) {
    throw new Error("the references answer is malformed");
  }
  return {
    entryId: record.entry_id,
    position: record.position,
    reason: readWaitReason(record.reason),
  };
}

/** Reads a server event as a settled event, or null when it is another event or malformed. */
export function readSettled(event: ServerEvent): SettledEvent | null {
  if (event.type !== SETTLED_EVENT) return null;
  const { agent_id: agentId, entry_id: entryId, outcome, reason } = event;
  if (
    typeof agentId !== "string" ||
    typeof entryId !== "string" ||
    typeof outcome !== "string"
  ) {
    return null;
  }
  return {
    agentId,
    entryId,
    outcome,
    reason: typeof reason === "string" ? reason : null,
  };
}

function unsentText(event: SettledEvent): string {
  if (event.outcome === OUTCOME_NOT_SUBMITTED) return NOT_SUBMITTED_TEXT;
  return notSentText(event.reason ?? event.outcome);
}

/**
 * Applies the outcome of a message. `submitted` drops exactly the references
 * that it held; any other outcome unlocks them in place with its reason. An
 * event for another entry changes nothing.
 */
export function settle(
  send: SendState,
  event: SettledEvent,
  agentName: string,
): SendChange {
  const pending = send.pending;
  if (pending === null || pending.entryId !== event.entryId) {
    return { state: send, removedIds: [], announcement: null };
  }
  if (event.outcome === OUTCOME_SUBMITTED) {
    return {
      state: { ...send, message: "", pending: null, outcome: null },
      removedIds: pending.referenceIds,
      announcement: `References sent to ${agentName}`,
    };
  }
  const text = unsentText(event);
  return {
    state: { ...send, pending: null, outcome: text },
    removedIds: [],
    announcement: text,
  };
}

/**
 * The entry of the locked message. When its id is not known, it is the newest
 * references entry of the person: the tray puts in one message at a time.
 */
function lockedEntryOf(
  pending: PendingSend,
  entries: readonly WaitingEntry[],
): WaitingEntry | undefined {
  if (pending.entryId !== null) {
    return entries.find(({ entryId }) => entryId === pending.entryId);
  }
  const ownEntries = entries.filter(
    ({ kind, sender }) =>
      kind === REFERENCES_ENTRY_KIND && sender.kind === PERSON_SENDER_KIND,
  );
  return ownEntries[ownEntries.length - 1];
}

/** Follows the waiting list: the place and reason of the locked entry, or that it is gone. */
export function followWaitingList(
  send: SendState,
  entries: readonly WaitingEntry[],
): WaitingFollow {
  const pending = send.pending;
  if (pending === null || !pending.isLocked) {
    return { state: send, isEntryMissing: false };
  }
  const entry = lockedEntryOf(pending, entries);
  if (entry === undefined) return { state: send, isEntryMissing: true };
  const waiting = {
    place: entry.place,
    reasonText: waitReasonText(entry.reason),
  };
  return {
    state: {
      ...send,
      pending: { ...pending, entryId: entry.entryId, waiting },
    },
    isEntryMissing: false,
  };
}

/** Frees the locked references in place when no outcome came; a late event still applies. */
export function unlockUnknown(send: SendState): SendState {
  const pending = send.pending;
  if (pending === null || !pending.isLocked) return send;
  return {
    ...send,
    pending: { ...pending, isLocked: false, waiting: null },
    outcome: OUTCOME_UNKNOWN_TEXT,
  };
}

/** Moves an unlocked reference one place, but never over a locked one. */
export function moveUnlocked(
  tray: readonly Reference[],
  id: string,
  step: MoveStep,
  lockedIds: readonly string[],
): readonly Reference[] {
  const from = tray.findIndex((reference) => reference.id === id);
  const target = tray[from + step];
  if (from === -1 || target === undefined) return tray;
  if (lockedIds.includes(id) || lockedIds.includes(target.id)) return tray;
  return moveReference(tray, id, step);
}

export function withoutReferences(
  tray: readonly Reference[],
  ids: readonly string[],
): readonly Reference[] {
  return tray.filter((reference) => !ids.includes(reference.id));
}
