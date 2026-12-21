// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ReferenceDraft, ReferenceSource } from "../../files";
import type { Reference } from "./reference";

export const TRAY_LIMIT = 50;
export const NOTE_LIMIT = 300;

export const TRAY_FULL_TEXT = `The tray holds ${TRAY_LIMIT} references`;
export const PATH_CONTROL_TEXT = "The path holds a control character";
export const NOTE_TOO_LONG_TEXT = `A note holds at most ${NOTE_LIMIT} characters`;
export const NOTE_CONTROL_TEXT =
  "A note holds no line break or control character";

// \p{Cc} is C0, DEL, and C1, and so holds the line feed (0055/FR-002).
const CONTROL_CHARACTER = /\p{Cc}/u;

const SOURCE_TEXTS: Record<ReferenceSource, string | null> = {
  file: null,
  since_last_commit: "since the last commit",
  against_base: "against the base",
};

/** The references of each agent, by agent id; an agent without one has no entry. */
export type Trays = Readonly<Record<string, readonly Reference[]>>;

/** A tray after a change, and why the change was refused when it was. */
export interface TrayChange {
  tray: readonly Reference[];
  refusal: string | null;
}

/** 1 or -1: one place up or down the tray. */
export type MoveStep = -1 | 1;

/**
 * Appends the drafts in order. The tray takes all of them or none, so a
 * selection with two sides is never added by halves.
 */
export function addReferences(
  tray: readonly Reference[],
  agentId: string,
  drafts: readonly ReferenceDraft[],
  createId: () => string,
): TrayChange {
  if (drafts.some((draft) => CONTROL_CHARACTER.test(draft.path))) {
    return { tray, refusal: PATH_CONTROL_TEXT };
  }
  if (tray.length + drafts.length > TRAY_LIMIT) {
    return { tray, refusal: TRAY_FULL_TEXT };
  }
  const added = drafts.map((draft) => ({
    ...draft,
    id: createId(),
    agentId,
    note: "",
  }));
  return { tray: [...tray, ...added], refusal: null };
}

export function moveReference(
  tray: readonly Reference[],
  id: string,
  step: MoveStep,
): readonly Reference[] {
  const from = tray.findIndex((reference) => reference.id === id);
  const to = from + step;
  if (from === -1 || to < 0 || to >= tray.length) return tray;
  const moved = [...tray];
  [moved[from], moved[to]] = [moved[to]!, moved[from]!];
  return moved;
}

export function removeReference(
  tray: readonly Reference[],
  id: string,
): readonly Reference[] {
  return tray.filter((reference) => reference.id !== id);
}

/** The reason a note is refused, or null for a note the tray takes. */
export function noteRefusal(note: string): string | null {
  if (CONTROL_CHARACTER.test(note)) return NOTE_CONTROL_TEXT;
  if (Array.from(note).length > NOTE_LIMIT) return NOTE_TOO_LONG_TEXT;
  return null;
}

export function editNote(
  tray: readonly Reference[],
  id: string,
  note: string,
): TrayChange {
  const refusal = noteRefusal(note);
  if (refusal !== null) return { tray, refusal };
  const edited = tray.map((reference) =>
    reference.id === id ? { ...reference, note } : reference,
  );
  return { tray: edited, refusal: null };
}

/** The question that Remove all asks first; its shape is the one of the shared confirm dialog. */
export function removeAllQuestion(count: number, agentName: string) {
  const noun = count === 1 ? "reference" : "references";
  return {
    title: "Remove all references?",
    body: `Remove the ${count} ${noun} in the tray of ${agentName}?`,
    confirmLabel: "Remove all",
    isDestructive: true,
  };
}

/** The first line of the reference, or null for a secret-looking file and for no line. */
export function firstLineOf(reference: Reference): string | null {
  if (reference.isSecret) return null;
  return reference.text[0] ?? null;
}

function linesText(first: number, last: number): string {
  return first === last ? `line ${first}` : `lines ${first} to ${last}`;
}

/** The path and lines of a reference, and its side and source when it is not a file reference. */
export function referenceSummary(reference: Reference): string {
  const parts = [
    reference.path,
    linesText(reference.first, reference.last),
    reference.side === "old" ? "old side" : null,
    SOURCE_TEXTS[reference.source],
  ];
  return parts.filter((part) => part !== null).join(", ");
}

export function trayCountText(count: number): string {
  return `${count} ${count === 1 ? "reference" : "references"}`;
}

/** The announcement of an add; it names the agent of the tab that took the lines. */
export function addedText(
  addedCount: number,
  trayCount: number,
  agentName: string,
): string {
  const lead = addedCount === 1 ? "Reference added" : "References added";
  return `${lead}, ${trayCount} in the tray of ${agentName}`;
}

export function trayOf(trays: Trays, agentId: string): readonly Reference[] {
  return trays[agentId] ?? [];
}

/** The trays with one tray set; an empty tray leaves no entry. */
export function withTray(
  trays: Trays,
  agentId: string,
  tray: readonly Reference[],
): Trays {
  const others = Object.entries(trays).filter(([id]) => id !== agentId);
  const next = tray.length === 0 ? others : [...others, [agentId, tray]];
  return Object.fromEntries(next);
}

/**
 * The trays of the agents that still exist and are not archived. The same
 * object comes back when no tray goes, so a caller can tell.
 */
export function keepTraysOfAgents(
  trays: Trays,
  agentIds: readonly string[],
  archivedAgentIds: readonly string[],
): Trays {
  const kept = Object.entries(trays).filter(
    ([agentId]) =>
      agentIds.includes(agentId) && !archivedAgentIds.includes(agentId),
  );
  return kept.length === Object.keys(trays).length
    ? trays
    : Object.fromEntries(kept);
}
