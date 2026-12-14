// SPDX-License-Identifier: AGPL-3.0-or-later

import type { LaptopState } from "../../assets/characters/character-eyes";
import type { SceneBox, WorldPoint } from "./isometric-layout";
import { box } from "./room-furniture";

/*
 * The furniture of one desk as solid parts (0051/D18): a desk with a thick top
 * on four legs, a laptop on it, and a chair behind it where the character
 * stands. Units are world units, as in the layout.
 */

const DESK_TOP_THICKNESS = 7;
const DESK_LEG_WIDTH = 5;
/** From each edge of the top to its leg. */
const DESK_LEG_INSET = 3;

const LAPTOP_WIDTH = 30;
const LAPTOP_DEPTH = 14;
/** From the desk front to the front of the laptop on it. */
const LAPTOP_INSET = 6;
const LAPTOP_BASE_HEIGHT = 2;
/** A closed laptop is its base with the lid folded on it. */
const LAPTOP_CLOSED_HEIGHT = 3;
const LID_HEIGHT = 10;
const LID_THICKNESS = 1.5;
const SCREEN_GLOW_HEIGHT = 0.5;
const SCREEN_GLOW_DEPTH = 4;
const SCREEN_GLOW_INSET = 2;

const SEAT_WIDTH = 34;
const SEAT_DEPTH = 20;
const SEAT_THICKNESS = 5;
/** From the floor to the top of the seat. */
const SEAT_HEIGHT = 16;
/** The back of the chair is wider than its character, so it shows at its sides. */
const BACKREST_WIDTH = 52;
const BACKREST_HEIGHT = 34;
const BACKREST_THICKNESS = 5;
const STEM_WIDTH = 4;

type Extent = Omit<SceneBox, "tone">;

interface Span {
  left: number;
  right: number;
  bottom: number;
  top: number;
  back: number;
  front: number;
}

function spanOf({ center, size }: Extent): Span {
  return {
    left: center.x - size.x / 2,
    right: center.x + size.x / 2,
    bottom: center.y - size.y / 2,
    top: center.y + size.y / 2,
    back: center.z - size.z / 2,
    front: center.z + size.z / 2,
  };
}

/** A desk filling `deskBox`: its top on a leg at each corner. */
function deskBody(deskBox: Extent): SceneBox[] {
  const { left, right, bottom, top, back, front } = spanOf(deskBox);
  const underTop = top - DESK_TOP_THICKNESS;
  const leg = (legLeft: number, legBack: number) =>
    box(
      "desk",
      { x: legLeft, y: bottom, z: legBack },
      { x: legLeft + DESK_LEG_WIDTH, y: underTop, z: legBack + DESK_LEG_WIDTH },
    );
  const lefts = [
    left + DESK_LEG_INSET,
    right - DESK_LEG_INSET - DESK_LEG_WIDTH,
  ];
  const backs = [
    back + DESK_LEG_INSET,
    front - DESK_LEG_INSET - DESK_LEG_WIDTH,
  ];
  return [
    box(
      "desk",
      { x: left, y: underTop, z: back },
      { x: right, y: top, z: front },
    ),
    ...lefts.flatMap((legLeft) =>
      backs.map((legBack) => leg(legLeft, legBack)),
    ),
  ];
}

/**
 * The laptop on a desk: a base with its lid standing at the back, toward the
 * character, and a glow on the keys while the agent works; a closed laptop is
 * one thicker slab.
 */
function laptopOn(deskBox: Extent, laptop: LaptopState): SceneBox[] {
  const { top: deskTop, front: deskFront } = spanOf(deskBox);
  const { x } = deskBox.center;
  const left = x - LAPTOP_WIDTH / 2;
  const right = x + LAPTOP_WIDTH / 2;
  const front = deskFront - LAPTOP_INSET;
  const back = front - LAPTOP_DEPTH;
  if (laptop === "closed") {
    return [
      box(
        "laptop",
        { x: left, y: deskTop, z: back },
        { x: right, y: deskTop + LAPTOP_CLOSED_HEIGHT, z: front },
      ),
    ];
  }
  const baseTop = deskTop + LAPTOP_BASE_HEIGHT;
  const parts = [
    box(
      "laptop",
      { x: left, y: deskTop, z: back },
      { x: right, y: baseTop, z: front },
    ),
    box(
      "laptop",
      { x: left, y: baseTop, z: back },
      { x: right, y: baseTop + LID_HEIGHT, z: back + LID_THICKNESS },
    ),
  ];
  if (laptop !== "lit") return parts;
  const glowBack = back + LID_THICKNESS + SCREEN_GLOW_INSET;
  parts.push(
    box(
      "screen-lit",
      { x: left + SCREEN_GLOW_INSET, y: baseTop, z: glowBack },
      {
        x: right - SCREEN_GLOW_INSET,
        y: baseTop + SCREEN_GLOW_HEIGHT,
        z: glowBack + SCREEN_GLOW_DEPTH,
      },
    ),
  );
  return parts;
}

/**
 * A desk in `deskBox`, with a laptop in `laptop`'s state and the boxes of its
 * props on it, or none of them at an empty desk (0064/OD-10).
 */
export function deskFurniture(
  deskBox: Extent,
  laptop: LaptopState | null,
  propBoxes: readonly SceneBox[] = [],
): SceneBox[] {
  const body = deskBody(deskBox);
  return laptop === null
    ? body
    : [...body, ...laptopOn(deskBox, laptop), ...propBoxes];
}

/**
 * The chair of a desk, centred on `seat.x`, standing on the floor at `seat.y`,
 * with the front of its seat at `seat.z`, under where the character stands.
 */
export function chairAt(seat: WorldPoint): SceneBox[] {
  const left = seat.x - SEAT_WIDTH / 2;
  const right = seat.x + SEAT_WIDTH / 2;
  const seatTop = seat.y + SEAT_HEIGHT;
  const seatBottom = seatTop - SEAT_THICKNESS;
  const back = seat.z - SEAT_DEPTH;
  const middle = seat.z - SEAT_DEPTH / 2;
  return [
    box(
      "chair",
      { x: seat.x - STEM_WIDTH / 2, y: seat.y, z: middle - STEM_WIDTH / 2 },
      { x: seat.x + STEM_WIDTH / 2, y: seatBottom, z: middle + STEM_WIDTH / 2 },
    ),
    box(
      "chair",
      { x: left, y: seatBottom, z: back },
      { x: right, y: seatTop, z: seat.z },
    ),
    box(
      "chair",
      {
        x: seat.x - BACKREST_WIDTH / 2,
        y: seatBottom,
        z: back - BACKREST_THICKNESS,
      },
      { x: seat.x + BACKREST_WIDTH / 2, y: seatTop + BACKREST_HEIGHT, z: back },
    ),
  ];
}
