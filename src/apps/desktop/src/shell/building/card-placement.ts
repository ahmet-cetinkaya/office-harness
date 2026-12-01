// SPDX-License-Identifier: AGPL-3.0-or-later

/** The width of the focus card when the view has room for it, in CSS px. */
export const CARD_WIDTH = 256;

interface Box {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export interface CardPlacementInput {
  /** The desk's box in the viewport. */
  desk: Box;
  /** The view's box in the viewport; the card stays inside its sides. */
  view: Box;
  cardHeight: number;
  viewportHeight: number;
}

export interface CardPlacement {
  width: number;
  /** The shift from the desk's left edge; negative moves the card left. */
  offsetX: number;
  /** True when the card sits above the desk because it does not fit below. */
  isAbove: boolean;
}

/**
 * Where the focus card goes: under the desk with its left edge on the desk's,
 * moved sideways until it is inside the view, and above the desk when the
 * viewport has no room below and has room above.
 */
export function placeCard(input: CardPlacementInput): CardPlacement {
  const { desk, view, cardHeight, viewportHeight } = input;
  const width = Math.min(CARD_WIDTH, view.right - view.left);
  const left = Math.max(view.left, Math.min(desk.left, view.right - width));
  const fitsBelow = desk.bottom + cardHeight <= viewportHeight;
  const fitsAbove = desk.top - cardHeight >= 0;
  return { width, offsetX: left - desk.left, isAbove: !fitsBelow && fitsAbove };
}
