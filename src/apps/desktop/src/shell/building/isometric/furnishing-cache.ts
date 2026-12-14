// SPDX-License-Identifier: AGPL-3.0-or-later

import type { PlacementVerdict } from "./prop-placement";

/*
 * The placed props of the building (0064/D8). A rebuild of the building that
 * changes nothing a floor or a desk shows, such as a wait time of Needs you,
 * finds the props here and places or builds none again.
 *
 * Room props: the key of a floor holds every input of the placement in terms
 * of the floor itself and never its height in the building, so a floor that
 * only moved down or up is a hit and its props take the boxes of their new
 * frame. A floor keeps the kind, the slot, and whether each prop is placed
 * and shows.
 *
 * Each cache keeps only the entries of its last two builds, so it cannot grow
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

/** Values kept from the last two builds of the building, by key. */
export interface BuildCache<Value> {
  /** The value kept under `key`, or what `make` makes of it. */
  valueFor(key: string, make: () => Value): Value;
  /** Ends a build: the entries it did not use are dropped at the next one. */
  endBuild(): void;
  stats(): FurnishingCacheStats;
}

const resets: Array<() => void> = [];

export function createBuildCache<Value>(): BuildCache<Value> {
  let previousBuild = new Map<string, Value>();
  let currentBuild = new Map<string, Value>();
  let hits = 0;
  let misses = 0;
  resets.push(() => {
    previousBuild = new Map();
    currentBuild = new Map();
    hits = 0;
    misses = 0;
  });
  return {
    valueFor(key, make) {
      const kept = currentBuild.get(key) ?? previousBuild.get(key);
      if (kept !== undefined) {
        hits += 1;
        currentBuild.set(key, kept);
        return kept;
      }
      misses += 1;
      const made = make();
      currentBuild.set(key, made);
      return made;
    },
    endBuild() {
      previousBuild = currentBuild;
      currentBuild = new Map();
    },
    stats: () => ({
      hits,
      misses,
      size: previousBuild.size + currentBuild.size,
    }),
  };
}

const roomFurniture = createBuildCache<PlacedFurniture>();

/** The furniture kept under `key`, or what `place` makes of it. */
export function furnitureFor(
  key: string,
  place: () => PlacedFurniture,
): PlacedFurniture {
  return roomFurniture.valueFor(key, place);
}

export function endFurnishingBuild(): void {
  roomFurniture.endBuild();
}

/** For tests: forget every entry of every cache and count again. */
export function resetFurnishingCache(): void {
  for (const reset of resets) reset();
}

/** The counts of the room prop cache. */
export function furnishingCacheStats(): FurnishingCacheStats {
  return roomFurniture.stats();
}
