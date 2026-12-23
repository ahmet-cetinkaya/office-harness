// SPDX-License-Identifier: AGPL-3.0-or-later

/** The regions of the window in focus order (0033/FR-001). */
export const REGIONS = [
  "navigation",
  "middle",
  "card",
  "agent",
  "status",
] as const;
export type Region = (typeof REGIONS)[number];

export type Direction = 1 | -1;

/**
 * The region that F6 (forward) or Shift+F6 (backward) moves to, wrapping at
 * the ends. A region that cannot take focus now, such as a closed drawer, is
 * skipped. Without a current region, forward starts at the first and
 * backward at the last. Returns null when no region can take focus.
 */
export function regionAfter(
  current: Region | null,
  direction: Direction,
  canTakeFocus: (region: Region) => boolean,
): Region | null {
  const start =
    current === null
      ? direction === 1
        ? -1
        : REGIONS.length
      : REGIONS.indexOf(current);
  for (let step = 1; step <= REGIONS.length; step += 1) {
    const index =
      (((start + direction * step) % REGIONS.length) + REGIONS.length) %
      REGIONS.length;
    if (canTakeFocus(REGIONS[index])) return REGIONS[index];
  }
  return null;
}
