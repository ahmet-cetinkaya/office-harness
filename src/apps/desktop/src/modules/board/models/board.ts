// SPDX-License-Identifier: AGPL-3.0-or-later

export type CardStatus = "todo" | "doing" | "blocked" | "done";

/** A card as `board.list`, an answer, and `board.card_changed` carry it. */
export interface Card {
  id: string;
  title: string;
  status: CardStatus;
  /** Orders the cards of the board; the place in a column is the rank by it. */
  seq: number;
  /** Rises with each kept change; a change names the version it saw. */
  version: number;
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

export const FIRST_COLUMN_TEXT = "first column";
export const LAST_COLUMN_TEXT = "last column";
export const CARD_CAP = 200;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isStatus(value: unknown): value is CardStatus {
  return COLUMNS.some((column) => column.status === value);
}

function isCardShape(value: Record<string, unknown>): boolean {
  return (
    typeof value.id === "string" &&
    typeof value.title === "string" &&
    isStatus(value.status) &&
    typeof value.seq === "number" &&
    typeof value.version === "number"
  );
}

/** The card inside an answer or an event, or null when it is malformed. */
export function readCard(value: unknown): Card | null {
  if (!isRecord(value) || !isCardShape(value)) return null;
  const { id, title, status, seq, version } = value as unknown as Card;
  return { id, title, status, seq, version };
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

/**
 * Where a drop on a column sends a card: nothing when the column is the
 * card's own, so a drop never stores a change (0027/FR-007).
 */
export function dropStatus(card: Card, target: CardStatus): CardStatus | null {
  return card.status === target ? null : target;
}

/** The statuses a card can move to from the Actions list, in column order. */
export function moveTargets(card: Card): Column[] {
  return COLUMNS.filter((column) => column.status !== card.status);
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
