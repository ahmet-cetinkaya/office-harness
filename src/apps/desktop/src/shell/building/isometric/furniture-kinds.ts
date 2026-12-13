// SPDX-License-Identifier: AGPL-3.0-or-later

/*
 * The two closed lists of furniture kinds of 0064/D4 and the footprint cap of
 * each, in world units. The names keep clear of the 0051 `PropKind`, which
 * names the instanced shapes of the room. Tones come with the shapes.
 */

export const ROOM_KINDS = [
  "cabinet",
  "seating",
  "water-point",
  "wall-board",
  "floor-lamp",
] as const;
export type RoomKind = (typeof ROOM_KINDS)[number];

export const DESK_KINDS = [
  "cup",
  "desk-lamp",
  "paper-stack",
  "small-plant",
  "book",
] as const;
export type DeskKind = (typeof DESK_KINDS)[number];

export type Mounting = "standing" | "hung";

export interface KindFootprint {
  width: number;
  depth: number;
  height: number;
  mounting: Mounting;
}

export interface RoomKindFootprint extends KindFootprint {
  /** False when no slot of any arrangement can hold the kind (research R1). */
  hasSlot: boolean;
}

/** A hung piece keeps one edge visible beside its front (0051/FR-008). */
export const MIN_HUNG_DEPTH = 3;

export const ROOM_FOOTPRINTS: Record<RoomKind, RoomKindFootprint> = {
  cabinet: {
    width: 56,
    depth: 24,
    height: 40,
    mounting: "standing",
    hasSlot: true,
  },
  seating: {
    width: 64,
    depth: 30,
    height: 30,
    mounting: "standing",
    hasSlot: true,
  },
  "water-point": {
    width: 24,
    depth: 22,
    height: 44,
    mounting: "standing",
    hasSlot: true,
  },
  "wall-board": {
    width: 52,
    depth: 4,
    height: 30,
    mounting: "hung",
    hasSlot: false,
  },
  "floor-lamp": {
    width: 14,
    depth: 14,
    height: 56,
    mounting: "standing",
    hasSlot: true,
  },
};

export const DESK_FOOTPRINTS: Record<DeskKind, KindFootprint> = {
  cup: { width: 10, depth: 10, height: 9, mounting: "standing" },
  "desk-lamp": { width: 14, depth: 14, height: 14, mounting: "standing" },
  "paper-stack": { width: 18, depth: 14, height: 6, mounting: "standing" },
  "small-plant": { width: 14, depth: 14, height: 14, mounting: "standing" },
  book: { width: 18, depth: 13, height: 4, mounting: "standing" },
};

/** The room kinds an arrangement may place: those that have a slot. */
export const PLACEABLE_ROOM_KINDS: readonly RoomKind[] = ROOM_KINDS.filter(
  (kind) => ROOM_FOOTPRINTS[kind].hasSlot,
);
