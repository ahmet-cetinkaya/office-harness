// SPDX-License-Identifier: AGPL-3.0-or-later

export type CardStatus = "todo" | "doing" | "blocked" | "done";

/** Who made the last change of a card (0030/FR-005). */
export type Changer =
  { kind: "person" } | { kind: "agent"; name: string } | { kind: "office" };

/** A card as `board.list`, an answer, and `board.card_changed` carry it. */
export interface Card {
  id: string;
  title: string;
  status: CardStatus;
  /** The project of the office that the card names, or none (0029). */
  projectId: string | null;
  /** The agent that the card is assigned to, or none (0029). */
  assigneeId: string | null;
  changer: Changer;
  /** Orders the cards of the board; the place in a column is the rank by it. */
  seq: number;
  /** Rises with each kept change by a window or an agent; a change names the
   * version it saw. */
  version: number;
  /** Rises with every kept change of the card, the office's clear of a gone
   * link included: of two states of one card, the higher revision is newer. */
  revision: number;
}

/** A card with its note, as `board.get` answers it. */
export interface CardDetails extends Card {
  note: string;
}

export interface Column {
  status: CardStatus;
  label: string;
}

/** The columns in board order, left to right. */
export const COLUMNS: readonly Column[] = [
  { status: "todo", label: "To do" },
  { status: "doing", label: "Doing" },
  { status: "blocked", label: "Blocked" },
  { status: "done", label: "Done" },
];

/** The fields that an edit changes; a field that is absent stays as it is. A
 * link that is `null` is cleared. */
export interface CardEdit {
  title?: string;
  note?: string;
  status?: CardStatus;
  projectId?: string | null;
  assigneeId?: string | null;
}

/** The names of the fields of an edit, for the announcement of a save. */
export const EDIT_FIELD_LABELS: Record<keyof CardEdit, string> = {
  title: "title",
  note: "note",
  status: "column",
  projectId: "project",
  assigneeId: "assignee",
};

export const FIRST_COLUMN_TEXT = "first column";
export const LAST_COLUMN_TEXT = "last column";
export const CARD_CAP = 200;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isStatus(value: unknown): value is CardStatus {
  return COLUMNS.some((column) => column.status === value);
}

function isLink(value: unknown): value is string | null {
  return value === null || typeof value === "string";
}

/** The changer from its wire form, or null when it is malformed. */
export function readChanger(value: unknown): Changer | null {
  if (!isRecord(value)) return null;
  if (value.kind === "person" || value.kind === "office") {
    return { kind: value.kind };
  }
  if (value.kind === "agent" && typeof value.name === "string") {
    return { kind: "agent", name: value.name };
  }
  return null;
}

/** The card inside an answer or an event, or null when it is malformed. */
export function readCard(value: unknown): Card | null {
  if (!isRecord(value)) return null;
  const changer = readChanger(value.changer);
  if (
    typeof value.id !== "string" ||
    typeof value.title !== "string" ||
    !isStatus(value.status) ||
    !isLink(value.project_id) ||
    !isLink(value.assignee_id) ||
    changer === null ||
    typeof value.seq !== "number" ||
    typeof value.version !== "number" ||
    typeof value.revision !== "number"
  ) {
    return null;
  }
  return {
    id: value.id,
    title: value.title,
    status: value.status,
    projectId: value.project_id,
    assigneeId: value.assignee_id,
    changer,
    seq: value.seq,
    version: value.version,
    revision: value.revision,
  };
}

/** The card with its note from a `board.get` answer, or null. */
export function readCardDetails(value: unknown): CardDetails | null {
  const card = readCard(value);
  if (card === null || !isRecord(value) || typeof value.note !== "string") {
    return null;
  }
  return { ...card, note: value.note };
}

/** The cards of a `board.list` answer; malformed entries are left out. */
export function readCards(result: unknown): Card[] {
  if (!isRecord(result) || !Array.isArray(result.cards)) return [];
  return result.cards
    .map(readCard)
    .filter((card): card is Card => card !== null);
}

export function columnLabel(status: CardStatus): string {
  return COLUMNS.find((column) => column.status === status)?.label ?? status;
}

/** The cards of one column, in board order (by `seq`). */
export function cardsIn(cards: readonly Card[], status: CardStatus): Card[] {
  return cards
    .filter((card) => card.status === status)
    .sort((first, second) => first.seq - second.seq);
}

/** True once the board is loaded and holds no card; before that it is unknown. */
export function isBoardEmpty(
  cards: readonly Card[],
  isLoaded: boolean,
): boolean {
  return isLoaded && cards.length === 0;
}

/** The place of a card: 1-based rank by `seq` in its column, and the count. */
export function placeOf(
  cards: readonly Card[],
  card: Card,
): { place: number; total: number } {
  const column = cardsIn(cards, card.status);
  return {
    place: column.findIndex((member) => member.id === card.id) + 1,
    total: column.length,
  };
}

/** "Column, n of m": the description of a card for assistive tech. */
export function placeText(cards: readonly Card[], card: Card): string {
  const { place, total } = placeOf(cards, card);
  return `${columnLabel(card.status)}, ${place} of ${total}`;
}

/** The status that lies `step` columns from this one, or null at an edge. */
export function neighbourStatus(
  status: CardStatus,
  step: -1 | 1,
): CardStatus | null {
  const index = COLUMNS.findIndex((column) => column.status === status);
  return COLUMNS[index + step]?.status ?? null;
}

/** The statuses a card can move to from the Actions list, in column order. */
export function moveTargets(card: Card): Column[] {
  return COLUMNS.filter((column) => column.status !== card.status);
}

/** The cards that the board view shows under the project choice (0029/FR-008):
 * all of them for All projects (`null`), else only the cards of that project,
 * so a card with no project shows under All projects only. */
export function visibleCards(
  cards: readonly Card[],
  projectChoice: string | null,
): Card[] {
  return projectChoice === null
    ? [...cards]
    : cards.filter((card) => card.projectId === projectChoice);
}

/** Who changed a card last, as text: "Changed by you", "Changed by NAME",
 * or "Changed by the office" (0030/FR-005). */
export function changerText(changer: Changer): string {
  switch (changer.kind) {
    case "person":
      return "Changed by you";
    case "agent":
      return `Changed by ${changer.name}`;
    case "office":
      return "Changed by the office";
  }
}

/** The muted recency line of a card: who last changed it, in few words. */
export function shortChangerText(changer: Changer): string {
  switch (changer.kind) {
    case "person":
      return "by you";
    case "agent":
      return `by ${changer.name}`;
    case "office":
      return "by the office";
  }
}

export function savedText(title: string, fields: readonly string[]): string {
  return fields.length === 0
    ? `${title}, nothing to change`
    : `${title}, saved: ${fields.join(", ")}`;
}

export function deletedText(title: string): string {
  return `${title}, deleted`;
}

export function deletedByAgentText(name: string, title: string): string {
  return `${name} deleted ${title}`;
}

export function deletedElsewhereText(title: string): string {
  return `${title} was deleted in another window`;
}

export function editRefusedText(title: string, reason: string): string {
  return `${title} was not saved, ${reason}`;
}

export function editNotConfirmedText(title: string, reason: string): string {
  return `Not confirmed: ${title} may not have been saved. ${reason}`;
}

export function deleteRefusedText(title: string, reason: string): string {
  return `${title} was not deleted, ${reason}`;
}

export function deleteNotConfirmedText(title: string, reason: string): string {
  return `Not confirmed: ${title} may not have been deleted. ${reason}`;
}

/** The refusal of a change that another sender got in before, in words that
 * name an agent that made the change (0030/FR-005). */
export function conflictText(current: Card | null, fallback: string): string {
  if (current?.changer.kind === "agent") {
    return `The card was changed by ${current.changer.name}, so your change was not kept.`;
  }
  if (current?.changer.kind === "office") {
    return "The card was changed by the office, so your change was not kept.";
  }
  return fallback;
}

/** The text that a card kept under another project than the choice is not
 * shown (0029/FR-010). */
export function notVisibleText(title: string, projectLabel: string): string {
  return `${title} is kept and is not visible under ${projectLabel}`;
}

/** The card cap refusal, which names all projects (0029/FR-009). */
export function capText(cap: number, projectLabel: string): string {
  return `The board holds ${cap} cards in all projects, not only in ${projectLabel}.`;
}

export function movedText(
  title: string,
  status: CardStatus,
  place: number,
  total: number,
): string {
  return `${title}, moved to ${columnLabel(status)}, ${place} of ${total}`;
}

export function addedText(title: string, status: CardStatus): string {
  return `${title}, added to ${columnLabel(status)}`;
}

export function alreadyInText(title: string, status: CardStatus): string {
  return `${title} is already in ${columnLabel(status)}`;
}

export function atEdgeText(title: string, step: -1 | 1): string {
  const edge = step === -1 ? FIRST_COLUMN_TEXT : LAST_COLUMN_TEXT;
  return `${title} is already in the ${edge}`;
}

export function moveRefusedText(title: string, reason: string): string {
  return `${title} was not moved, ${reason}`;
}

export function moveNotConfirmedText(title: string, reason: string): string {
  return `Not confirmed: ${title} may not have moved. ${reason}`;
}

export function addRefusedText(title: string, reason: string): string {
  return `${title} was not added, ${reason}`;
}

export function addNotConfirmedText(title: string, reason: string): string {
  return `Not confirmed: ${title} may not have been added. ${reason}`;
}

/** What a form says after a new card got no answer. */
export const ADD_NOT_CONFIRMED_HINT =
  "The card may have been saved. Save again to check: a repeated save keeps one card.";

/** What a form says after an edit got no answer: a save has no request key,
 * so a second one is not a safe check. */
export const EDIT_NOT_CONFIRMED_HINT =
  "The change may have been kept, and the window shows the board again when the server answers. Saving again may be refused as changed in another window.";
