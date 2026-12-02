// SPDX-License-Identifier: AGPL-3.0-or-later

import { MIN_REGION, type LayoutMode } from "./layout-mode";

/** The width of the agent region when the window opens; it is not stored. */
export const DEFAULT_AGENT_WIDTH = 500;
/** What one arrow key press on the separator changes. */
export const SEPARATOR_STEP = 20;

/** The width of the navigation region, labelled or as icons, in CSS px. */
export const NAVIGATION_WIDTH: Record<Exclude<LayoutMode, "one">, number> = {
  three: 248,
  icons: 80,
};

/** The most the agent region may take: the middle region keeps its minimum. */
export function maxAgentWidth(
  windowWidth: number,
  mode: Exclude<LayoutMode, "one">,
): number {
  return Math.max(
    MIN_REGION,
    windowWidth - NAVIGATION_WIDTH[mode] - MIN_REGION,
  );
}

/** The agent region width kept within the minimum of both regions. */
export function clampAgentWidth(
  width: number,
  windowWidth: number,
  mode: Exclude<LayoutMode, "one">,
): number {
  return Math.min(
    maxAgentWidth(windowWidth, mode),
    Math.max(MIN_REGION, Math.round(width)),
  );
}
