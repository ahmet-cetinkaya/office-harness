// SPDX-License-Identifier: AGPL-3.0-or-later

import { facingOf, type Facing } from "./arrangement";
import type { RoomKind } from "./furniture-kinds";
import type { SceneBox, WorldPoint } from "./isometric-layout";
import type { WorldBox } from "./prop-obstacles";
import type { PlacedRoomProp } from "./prop-placement";
import type { RoundPropKind, ScenePropPlacement } from "./room-furniture";
import type { SceneTone } from "./scene-colors";

/*
 * The shapes of the room props (0064/D4, D5): each kind is a few solid boxes,
 * and round parts where the design copy has them, built inside the footprint
 * box that the placement gave it. The owner picked one form for each kind
 * (0064/OD-12), so there is no look to choose and no look argument. A part is
 * only a tone and a place, never text. The numbers follow form A of
 * `design/furniture.html`: a form stands on x = 0, z = 0 at y = 0, in world
 * units, and a part at (x, y, z) goes to the footprint's centre plus (x, z)
 * and its bottom plus y. The wall board hangs, so its z of -2 to 2 is the
 * footprint's z of 0 to 4 the same way. A prop against a side wall turns a
 * quarter turn, so its front faces into the room and its back the wall
 * (0089).
 */

export interface PropParts {
  boxes: SceneBox[];
  shapes: ScenePropPlacement[];
}

/** Makes the parts of a kind inside `place`, facing `facing`, or null when it cannot. */
export type PropBuilder = (
  kind: RoomKind,
  place: WorldBox,
  facing: Facing,
) => PropParts | null;

/** A mark is a thin box on a face, so it shows as a line or a dot. */
const MARK_DEPTH = 0.5;

/** Where a form's origin lies in the world: its footprint's centre, at the footprint's bottom. */
export type Origin = WorldPoint;

export function solid(
  origin: Origin,
  tone: SceneTone,
  [left, front, width, depth]: readonly [number, number, number, number],
  [bottom, height]: readonly [number, number],
): SceneBox {
  return {
    tone,
    center: {
      x: origin.x + left + width / 2,
      y: origin.y + bottom + height / 2,
      z: origin.z + front + depth / 2,
    },
    size: { x: width, y: height, z: depth },
  };
}

/** A mark on the face at depth `z`: `left` and `bottom` are its corner. */
export function mark(
  origin: Origin,
  tone: SceneTone,
  [left, bottom, width, height]: readonly [number, number, number, number],
  z: number,
): SceneBox {
  return solid(origin, tone, [left, z, width, MARK_DEPTH], [bottom, height]);
}

export function roundPart(
  origin: Origin,
  kind: RoundPropKind,
  bottom: number,
): ScenePropPlacement {
  return { kind, base: { ...origin, y: origin.y + bottom } };
}

function cabinetOf(origin: Origin): PropParts {
  const faceZ = 11;
  return {
    boxes: [
      solid(origin, "desk", [-25, -11, 50, 22], [0, 38]),
      mark(origin, "laptop", [-0.75, 4, 1.5, 30], faceZ),
      mark(origin, "laptop", [-5, 18, 2.4, 2.4], faceZ),
      mark(origin, "laptop", [2.6, 18, 2.4, 2.4], faceZ),
    ],
    shapes: [],
  };
}

function seatingOf(origin: Origin): PropParts {
  return {
    boxes: [
      solid(origin, "chair", [-32, -15, 64, 30], [0, 11]),
      solid(origin, "chair", [-32, -15, 64, 10], [11, 19]),
      solid(origin, "chair", [-32, -5, 8, 20], [11, 11]),
      solid(origin, "chair", [24, -5, 8, 20], [11, 11]),
    ],
    shapes: [],
  };
}

function waterPointOf(origin: Origin): PropParts {
  const bodyHeight = 24;
  const faceZ = 9;
  return {
    boxes: [
      solid(origin, "paper", [-10, -9, 20, 18], [0, bodyHeight]),
      mark(origin, "laptop", [-3, 15, 6, 2], faceZ),
      mark(origin, "book-blue", [-1, 19, 2, 2], faceZ),
    ],
    shapes: [roundPart(origin, "water-jug", bodyHeight)],
  };
}

function floorLampOf(origin: Origin): PropParts {
  const baseHeight = 2;
  const poleHeight = 38;
  return {
    boxes: [solid(origin, "laptop", [-1, -1, 2, 2], [baseHeight, poleHeight])],
    shapes: [
      roundPart(origin, "lamp-base", 0),
      roundPart(origin, "lamp-shade", baseHeight + poleHeight),
    ],
  };
}

/** The dark rim around the paper of a wall board. */
export const WALL_BOARD_RIM = 3;
const WALL_BOARD_PAPER_FRONT = 1.5;
/** The front of a wall board with its marks, from the middle of its depth. */
export const WALL_BOARD_FRONT = WALL_BOARD_PAPER_FRONT + MARK_DEPTH;

/** The board fills its place; a name board covers the marks with its names. */
function wallBoardOf(origin: Origin, { x, y }: WorldPoint): PropParts {
  const markZ = WALL_BOARD_PAPER_FRONT;
  return {
    boxes: [
      solid(origin, "laptop", [-x / 2, -2, x, 2.8], [0, y]),
      solid(
        origin,
        "paper",
        [-x / 2 + WALL_BOARD_RIM, 0.8, x - 2 * WALL_BOARD_RIM, 0.7],
        [WALL_BOARD_RIM, y - 2 * WALL_BOARD_RIM],
      ),
      mark(origin, "laptop", [-17, 19, 18, 2], markZ),
      mark(origin, "laptop", [-17, 14, 24, 2], markZ),
      mark(origin, "laptop", [9, 19, 3, 3], markZ),
      mark(origin, "laptop", [14, 19, 3, 3], markZ),
    ],
    shapes: [],
  };
}

/** Each form stands on `origin`; only the wall board follows the size of its place. */
const FORMS: Record<RoomKind, (origin: Origin, size: WorldPoint) => PropParts> =
  {
    cabinet: cabinetOf,
    seating: seatingOf,
    "water-point": waterPointOf,
    "floor-lamp": floorLampOf,
    "wall-board": wallBoardOf,
  };

function hasVolume({ size }: WorldBox): boolean {
  return size.x > 0 && size.y > 0 && size.z > 0;
}

/** For a quarter turn, the sign that takes the front (+z) of a form to the x of its facing. */
const TURN_SIGN: Record<Exclude<Facing, "front">, number> = {
  left: -1,
  right: 1,
};

/**
 * A part turned a quarter turn about `origin`, so that what faced the viewer
 * (+z) faces `facing` and what faced the back faces the wall.
 */
function turned(
  part: SceneBox,
  origin: Origin,
  facing: Exclude<Facing, "front">,
): SceneBox {
  const { center, size } = part;
  const sign = TURN_SIGN[facing];
  return {
    ...part,
    center: {
      x: origin.x + sign * (center.z - origin.z),
      y: center.y,
      z: origin.z - sign * (center.x - origin.x),
    },
    size: { x: size.z, y: size.y, z: size.x },
  };
}

/** The parts of a room prop of `kind` inside `place`, or null for a place with no volume. */
export function buildProp(
  kind: RoomKind,
  place: WorldBox,
  facing: Facing = "front",
): PropParts | null {
  if (!hasVolume(place)) return null;
  const { center, size } = place;
  const origin = { ...center, y: center.y - size.y / 2 };
  const parts = FORMS[kind](origin, size);
  if (facing === "front") return parts;
  // Round parts stand on the origin, so the turn leaves them where they are.
  return {
    boxes: parts.boxes.map((part) => turned(part, origin, facing)),
    shapes: parts.shapes,
  };
}

/**
 * The parts of every placed prop that has a place. A prop that cannot be
 * built, because the builder fails or gives nothing, is left out and the
 * others still draw (0051/FR-008).
 */
export function propPartsOf(
  props: readonly PlacedRoomProp[],
  build: PropBuilder = buildProp,
): PropParts {
  const parts: PropParts = { boxes: [], shapes: [] };
  for (const { kind, slot, box } of props) {
    if (box === null) continue;
    const built = tryBuild(build, kind, box, facingOf(slot));
    if (built === null) continue;
    parts.boxes.push(...built.boxes);
    parts.shapes.push(...built.shapes);
  }
  return parts;
}

function tryBuild(
  build: PropBuilder,
  kind: RoomKind,
  place: WorldBox,
  facing: Facing,
): PropParts | null {
  try {
    return build(kind, place, facing);
  } catch {
    // The prop is left out on purpose; the room draws without it.
    return null;
  }
}
