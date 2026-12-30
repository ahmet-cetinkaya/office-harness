// SPDX-License-Identifier: AGPL-3.0-or-later

import { MIN_REGION, type LayoutMode } from "./layout-mode";

/** The width of the agent region when the window opens; it is not stored. */
export const DEFAULT_AGENT_WIDTH = 500;
/** The least width of the Memory view in which the graph shows first. */
export const MIN_GRAPH_WIDTH = 560;
/** The width of the detail of the Memory view: the graph needs the room. */
export const DEFAULT_MEMORY_WIDTH = 372;
/** What one arrow key press on the separator changes. */
export const SEPARATOR_STEP = 20;

/** The width of the navigation region, labelled or as icons, in CSS px. */
export const NAVIGATION_WIDTH: Record<Exclude<LayoutMode, "one">, number> = {
  three: 224,
  icons: 80,
};

/** The space outside the cards and between them, in CSS px. */
export const CARD_GAP = 6;
/** The 1 px border on each side of the middle card. */
const CARD_BORDERS = 2;
/** What the cards' frame takes from the middle region: both sides, the gap, and the card border. */
export const CARDS_FRAME = 3 * CARD_GAP + CARD_BORDERS;

/** What stays for the middle and the agent region together. */
const roomOf = (windowWidth: number, mode: Exclude<LayoutMode, "one">) =>
  windowWidth - NAVIGATION_WIDTH[mode] - CARDS_FRAME;

/** True when the graph and what stands beside it both have room (0119/FR-013). */
export function hasRoomBesideGraph(
  windowWidth: number,
  mode: LayoutMode,
): boolean {
  return (
    mode !== "one" && roomOf(windowWidth, mode) >= MIN_GRAPH_WIDTH + MIN_REGION
  );
}

/** The most the agent region may take: the middle region keeps its minimum. */
export function maxAgentWidth(
  windowWidth: number,
  mode: Exclude<LayoutMode, "one">,
  minMiddle = MIN_REGION,
): number {
  return Math.max(MIN_REGION, roomOf(windowWidth, mode) - minMiddle);
}

/** The agent region width kept within the minimum of both regions. */
export function clampAgentWidth(
  width: number,
  windowWidth: number,
  mode: Exclude<LayoutMode, "one">,
  minMiddle = MIN_REGION,
): number {
  return Math.min(
    maxAgentWidth(windowWidth, mode, minMiddle),
    Math.max(MIN_REGION, Math.round(width)),
  );
}
