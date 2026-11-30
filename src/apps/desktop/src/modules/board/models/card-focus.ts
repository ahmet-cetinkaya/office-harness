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
