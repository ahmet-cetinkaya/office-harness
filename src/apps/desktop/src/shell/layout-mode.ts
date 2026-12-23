// SPDX-License-Identifier: AGPL-3.0-or-later

/** The window width from which the three regions show with labels (D13). */
export const WIDE = 1300;
/** The window width below which one region shows at a time. */
export const NARROW = 960;
/** The window width from which the card page is a panel beside the board (0104). */
export const CARD_PANEL_MIN_WINDOW = 900;
/** The least width of the middle region and of the agent region, in CSS px. */
export const MIN_REGION = 360;
/**
 * Below this floor area height the CEO floor scrolls with the others: twice
 * the CEO floor's height of 302 px, measured by layout-measure.spec.ts: the
 * 54 px wall of the mockup, the compact floor, and the row of the pinned
 * label above it. The design brief gave 249 px and 500, the flat floors gave
 * 254 px and 508 (0032/A12), and the floor before the pinned label row gave
 * 282 px and 564. A CEO floor with temps is taller, so it is never pinned
 * (see `isFloorPinned`).
 */
export const CEO_PIN_MIN_HEIGHT = 604;

/** The window's layout: three regions, icons for the navigation, or one region. */
export type LayoutMode = "three" | "icons" | "one";

const WIDE_QUERY = `(min-width: ${WIDE}px)`;
const NARROW_QUERY = `(min-width: ${NARROW}px)`;

function modeOf(isWide: boolean, isNarrowOrMore: boolean): LayoutMode {
  if (isWide) return "three";
  return isNarrowOrMore ? "icons" : "one";
}

/** The layout for a window of this width in CSS px. */
export function layoutModeOf(width: number): LayoutMode {
  return modeOf(width >= WIDE, width >= NARROW);
}

type MediaWindow = Pick<Window, "matchMedia">;

/** The layout of the window now, from the same queries that `follow` watches. */
export function layoutModeNow(win: MediaWindow): LayoutMode {
  return modeOf(
    win.matchMedia(WIDE_QUERY).matches,
    win.matchMedia(NARROW_QUERY).matches,
  );
}

/** Calls `onchange` with each new layout; returns the function that stops it. */
export function followLayoutMode(
  win: MediaWindow,
  onchange: (mode: LayoutMode) => void,
): () => void {
  const queries = [win.matchMedia(WIDE_QUERY), win.matchMedia(NARROW_QUERY)];
  const update = () => onchange(modeOf(queries[0].matches, queries[1].matches));
  for (const query of queries) query.addEventListener("change", update);
  return () => {
    for (const query of queries) query.removeEventListener("change", update);
  };
}
