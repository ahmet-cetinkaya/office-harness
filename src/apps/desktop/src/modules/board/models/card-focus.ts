// SPDX-License-Identifier: AGPL-3.0-or-later

/** Marks the title button of a card, the control that keeps focus. */
export const CARD_TITLE_ATTRIBUTE = "data-card-title";
/** Marks the list item of a card, so a focused control names its card. */
export const CARD_ITEM_ATTRIBUTE = "data-card-id";

/**
 * The card that must hold focus after a render: the one the person moved,
 * until focus goes to another card or control. A move draws the card again in
 * its new column, which drops focus to the page.
 */
export function cardToRefocus(
  movedCardId: string | null,
  focusedCardId: string | null,
): string | null {
  return movedCardId !== null && movedCardId !== focusedCardId
    ? movedCardId
    : null;
}

/**
 * The moved card after focus landed on a control: still the moved card when
 * focus is on it, none when the person chose another place.
 */
export function movedCardAfterFocus(
  movedCardId: string | null,
  focusedCardId: string | null,
): string | null {
  return movedCardId !== null && movedCardId === focusedCardId
    ? movedCardId
    : null;
}

/** Where focus goes when a card is deleted from a column (0029/FR-004): the
 * next card of the column, else the previous one, else the column's button
 * that adds a card. */
export type FocusAfterDelete = { kind: "card"; id: string } | { kind: "add" };

export function focusAfterDelete(
  columnCardIds: readonly string[],
  deletedId: string,
): FocusAfterDelete {
  const index = columnCardIds.indexOf(deletedId);
  const neighbour = columnCardIds[index + 1] ?? columnCardIds[index - 1];
  return index === -1 || neighbour === undefined
    ? { kind: "add" }
    : { kind: "card", id: neighbour };
}

/** Where an arrow key, Home, or End moves the focus from a card. */
export type FocusStep = "up" | "down" | "left" | "right" | "first" | "last";

const STEP_OF_KEY: Record<string, FocusStep> = {
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
  Home: "first",
  End: "last",
};

interface KeyPress {
  key: string;
  altKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
}

/** The step of a key press on a card, or null. A key with a modifier is
 * another shortcut, such as Alt+Arrow, which moves the card. */
export function focusStepOf(press: KeyPress): FocusStep | null {
  const hasModifier =
    press.altKey || press.ctrlKey || press.metaKey || press.shiftKey;
  return hasModifier ? null : (STEP_OF_KEY[press.key] ?? null);
}

/** The card at the same place of the nearest column in that direction that
 * holds cards, or its last card when it is shorter. */
function cardBeside(
  columns: readonly (readonly string[])[],
  columnIndex: number,
  place: number,
  direction: -1 | 1,
): string | null {
  let index = columnIndex + direction;
  while (columns[index]?.length === 0) index += direction;
  const beside = columns[index];
  return beside?.[Math.min(place, beside.length - 1)] ?? null;
}

/**
 * The card that takes focus after a step from `cardId`, or null when there is
 * none that way (0090/FR-016). `columns` holds the card ids of each column in
 * the order of the board; a column with no card is passed over.
 */
export function cardAfterStep(
  columns: readonly (readonly string[])[],
  cardId: string,
  step: FocusStep,
): string | null {
  const columnIndex = columns.findIndex((ids) => ids.includes(cardId));
  const column = columns[columnIndex];
  if (column === undefined) return null;
  const place = column.indexOf(cardId);
  switch (step) {
    case "up":
      return column[place - 1] ?? null;
    case "down":
      return column[place + 1] ?? null;
    case "first":
      return column[0] ?? null;
    case "last":
      return column.at(-1) ?? null;
    case "left":
      return cardBeside(columns, columnIndex, place, -1);
    case "right":
      return cardBeside(columns, columnIndex, place, 1);
  }
}

/** The drag data type of a card, beside its id as plain text. */
export const CARD_DRAG_TYPE = "application/x-board-card";
