// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  facingOf,
  floorFootprintOf,
  slotCentreOf,
  type ArrangedProp,
  type Arrangement,
  type Facing,
} from "./arrangement";
import { ROOM_FOOTPRINTS } from "./furniture-kinds";
import type { ReservedPlace, ScreenBox } from "./isometric-layout";
import {
  isPropVisible,
  screenBoxesOverlap,
  worldBoxesOverlap,
  type WorldBox,
} from "./prop-obstacles";
import type { RoomFrame } from "./room-furniture";

/*
 * The second layer of the room props (0064/D2, D3): it turns the named slots
 * of an arrangement into places in the world, leaves out each prop that would
 * cross or cover an obstacle, and says which placed props show. Every slot is
 * judged alone, against the obstacles of the floor and never against another
 * prop, so leaving one prop out never moves or changes another.
 */

export interface PlacementFrame {
  room: RoomFrame;
  /** Where a world box shows on screen, in the perspective of the floor. */
  screenBoxOf: (box: WorldBox) => ScreenBox;
  /** How far a world box lies toward the viewer; larger is nearer. */
  depthOf: (box: WorldBox) => number;
}

export interface PropObstacles {
  /** Boxes that a prop may not share space with. */
  world: readonly WorldBox[];
  /** Places on screen that a prop may not overlap. */
  screen: readonly ScreenBox[];
  /** Boxes that can stand in front of a prop and hide part of it. */
  hiding: readonly WorldBox[];
}

export interface PlacedRoomProp extends ArrangedProp {
  /** The space the prop takes on its floor, or null when FR-005 left it out. */
  box: WorldBox | null;
  /** True while the prop is placed and at most half of it lies under something nearer. */
  isVisible: boolean;
}

/** What a cached placement keeps of a prop: whether it is placed and whether it shows (0064/D8). */
export interface PlacementVerdict extends ArrangedProp {
  isPlaced: boolean;
  isVisible: boolean;
}

/** Which way the centre of a prop lies from its slot point, across the room: away from its wall. */
const WALL_SIDE_OF_CENTRE: Record<Facing, number> = {
  front: 0,
  left: -1,
  right: 1,
};

/** What the `data-furniture` text says for a prop that is not placed, or not visible. */
const LEFT_OUT_MARK = "left-out";
const HIDDEN_MARK = "hidden";

/** The name the wall board of 0064/D12 goes by; it has no slot of an arrangement. */
export const WALL_BOARD_SLOT = "back-wall:second-strip";

/**
 * The reserved places that a room prop and the wall board keep clear of, and
 * that can hide them: all but the focus marks, because a focus mark is a 2 px
 * ring that shows on the focused desk only and hides no prop (0064/D3, M1). A
 * desk prop keeps clear of every reserved place.
 */
export function roomPropPlacesOf(
  places: readonly ReservedPlace[],
): ScreenBox[] {
  return places
    .filter(({ kind }) => kind !== "focus-mark")
    .map(({ box }) => box);
}

/** The space a prop takes at its slot: a prop against a side wall has its back at the wall. */
function footprintBoxAt(prop: ArrangedProp, frame: PlacementFrame): WorldBox {
  const { room } = frame;
  const { x, z } = slotCentreOf(room.right - room.left)(prop.slot);
  const facing = facingOf(prop.slot);
  const footprint = floorFootprintOf(prop.kind, facing);
  const { height } = ROOM_FOOTPRINTS[prop.kind];
  const centreX = x + WALL_SIDE_OF_CENTRE[facing] * (footprint.x / 2);
  return {
    center: { x: room.left + centreX, y: room.floorY + height / 2, z },
    size: { x: footprint.x, y: height, z: footprint.z },
  };
}

function isInsideRoom(box: WorldBox, room: RoomFrame): boolean {
  const { center, size } = box;
  return (
    center.x - size.x / 2 >= room.left &&
    center.x + size.x / 2 <= room.right &&
    center.z - size.z / 2 >= 0 &&
    center.z + size.z / 2 <= room.depth &&
    center.y + size.y / 2 <= room.wallTop
  );
}

function isClear(
  box: WorldBox,
  frame: PlacementFrame,
  obstacles: PropObstacles,
): boolean {
  if (!isInsideRoom(box, frame.room)) return false;
  if (obstacles.world.some((other) => worldBoxesOverlap(box, other))) {
    return false;
  }
  const onScreen = frame.screenBoxOf(box);
  return !obstacles.screen.some((place) => screenBoxesOverlap(onScreen, place));
}

/** Whether at most half of `box` lies under something nearer, or under a reserved place. */
function isShown(
  box: WorldBox,
  placed: readonly WorldBox[],
  frame: PlacementFrame,
  obstacles: PropObstacles,
): boolean {
  const depth = frame.depthOf(box);
  // Nearer is the depth of the box centre. A short box in front of a tall one
  // can count as behind it, so the rule is approximate; the sweeps of the
  // visibility checks use the same rule, so they measure what the app does.
  const isNearer = (other: WorldBox) =>
    other !== box && frame.depthOf(other) > depth;
  const covers = [
    ...obstacles.hiding.filter(isNearer),
    ...placed.filter(isNearer),
  ].map(frame.screenBoxOf);
  return isPropVisible(frame.screenBoxOf(box), [
    ...covers,
    ...obstacles.screen,
  ]);
}

/**
 * Places each prop of the arrangement at its slot, or leaves it out (box
 * null). The order of the result is the order of the arrangement.
 */
export function placeRoomProps(
  arrangement: Arrangement,
  frame: PlacementFrame,
  obstacles: PropObstacles,
): PlacedRoomProp[] {
  const fitted = arrangement.map((prop) => {
    const box = footprintBoxAt(prop, frame);
    return { ...prop, box: isClear(box, frame, obstacles) ? box : null };
  });
  const placed = fitted.flatMap(({ box }) => box ?? []);
  return fitted.map((prop) => ({
    ...prop,
    isVisible: prop.box !== null && isShown(prop.box, placed, frame, obstacles),
  }));
}

export function verdictOf({
  kind,
  slot,
  box,
  isVisible,
}: PlacedRoomProp): PlacementVerdict {
  return { kind, slot, isPlaced: box !== null, isVisible };
}

/**
 * The props of an earlier placement with their boxes in `frame` again. Whether
 * a prop is placed and shows depends on the shape of its floor and not on the
 * floor's height in the building, so a floor that only moved keeps the
 * verdicts and takes the boxes of its own frame (0064/D8).
 */
export function relocatedRoomProps(
  verdicts: readonly PlacementVerdict[],
  frame: PlacementFrame,
): PlacedRoomProp[] {
  return verdicts.map(({ kind, slot, isPlaced, isVisible }) => ({
    kind,
    slot,
    box: isPlaced ? footprintBoxAt({ kind, slot }, frame) : null,
    isVisible,
  }));
}

/**
 * The wall board of 0064/D12 at `board`, judged as a room prop and also kept
 * clear of the placed room props, in the world and on screen. It shows only
 * when it passes and is visible; otherwise it is left out (box null), so a
 * hidden board never takes the place of a window. `obstacles` must not hold
 * the window strip that the board would replace.
 */
export function placeWallBoard(
  board: WorldBox,
  roomProps: readonly PlacedRoomProp[],
  frame: PlacementFrame,
  obstacles: PropObstacles,
): PlacedRoomProp {
  const propBoxes = roomProps.flatMap(({ box }) => box ?? []);
  const withProps: PropObstacles = {
    world: [...obstacles.world, ...propBoxes],
    screen: [...obstacles.screen, ...propBoxes.map(frame.screenBoxOf)],
    hiding: obstacles.hiding,
  };
  const isShowing =
    isClear(board, frame, withProps) &&
    isShown(board, propBoxes, frame, withProps);
  return {
    kind: "wall-board",
    slot: WALL_BOARD_SLOT,
    box: isShowing ? board : null,
    isVisible: isShowing,
  };
}

/**
 * The text of the arrangement that a test reads from the page: `kind@slot` for
 * each placed prop that shows, with `=left-out` for a prop that FR-005 left
 * out and `=hidden` for a placed prop that is not visible.
 */
export function furnitureTextOf(props: readonly PlacedRoomProp[]): string {
  return props
    .map(({ kind, slot, box, isVisible }) => {
      const name = `${kind}@${slot}`;
      if (box === null) return `${name}=${LEFT_OUT_MARK}`;
      return isVisible ? name : `${name}=${HIDDEN_MARK}`;
    })
    .join(" ");
}
