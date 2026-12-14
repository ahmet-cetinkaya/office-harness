// SPDX-License-Identifier: AGPL-3.0-or-later

import type { PlacementVerdict } from "./prop-placement";

/*
 * The placed room props of the floors (0064/D8). A rebuild of the building
 * that changes nothing a floor shows, such as a wait time of Needs you,
 * finds the props of each floor here and places none again. The key of a
 * floor holds every input of the placement in terms of the floor itself and
 * never its height in the building, so a floor that only moved down or up is
 * a hit and its props take the boxes of their new frame. A floor keeps the
 * kind, the slot, and whether each prop is placed and shows.
 *
 * Only the entries of the last two builds stay, so the cache cannot grow
 * with the widths that a resize passes through.
 */

/** Only what a hit reads: the boxes are rebuilt from the slots in the frame of the floor. */
export interface PlacedFurniture {
  roomProps: readonly PlacementVerdict[];
  /** Null where the floor has no wall board. */
  wallBoard: PlacementVerdict | null;
}

export interface FurnishingCacheStats {
  hits: number;
  misses: number;
  size: number;
}

let previousBuild = new Map<string, PlacedFurniture>();
let currentBuild = new Map<string, PlacedFurniture>();
let hits = 0;
let misses = 0;

/** The furniture kept under `key`, or what `place` makes of it. */
export function furnitureFor(
  key: string,
  place: () => PlacedFurniture,
): PlacedFurniture {
  const kept = currentBuild.get(key) ?? previousBuild.get(key);
  if (kept !== undefined) {
    hits += 1;
    currentBuild.set(key, kept);
    return kept;
  }
  misses += 1;
  const placed = place();
  currentBuild.set(key, placed);
  return placed;
}

/** Ends a build: the entries it did not use are dropped at the next one. */
export function endFurnishingBuild(): void {
  previousBuild = currentBuild;
  currentBuild = new Map();
}

/** For tests: forget every entry and count again. */
export function resetFurnishingCache(): void {
  previousBuild = new Map();
  currentBuild = new Map();
  hits = 0;
  misses = 0;
}

export function furnishingCacheStats(): FurnishingCacheStats {
  return { hits, misses, size: previousBuild.size + currentBuild.size };
}
