// SPDX-License-Identifier: AGPL-3.0-or-later

import type { LaptopState } from "../../assets/characters/character-eyes";
import type { SceneBox, WorldPoint } from "./isometric-layout";
import { box } from "./room-furniture";
import type { SceneTone } from "./scene-colors";

/*
 * The furniture of one desk as solid parts (0051/D18): a desk with a thick top
 * on four legs, a laptop on it, and a chair behind it where the character
 * stands. Units are world units, as in the layout.
 */

export const DESK_TOP_THICKNESS = 7;
const DESK_LEG_WIDTH = 5;
/** From each edge of the top to its leg. */
const DESK_LEG_INSET = 3;

const LAPTOP_WIDTH = 30;
/** Deep enough that the back of the keyboard shows over the open lid. */
const LAPTOP_DEPTH = 18;
/** From the desk front to the front of the laptop on it. */
const LAPTOP_INSET = 6;
const LAPTOP_BASE_HEIGHT = 2;
/** A closed laptop is its base with the lid folded flat on it. */
const CLOSED_LID_THICKNESS = 1;
/**
 * The body of the laptop, its base and the back of its lid, is the slate of
 * the chairs, and its keys the dark of the laptop, so the keys show between
 * the lid and the character.
 */
const BODY_TONE: SceneTone = "chair";
const KEYS_TONE: SceneTone = "laptop";
/** The keyboard: a dark field on the base, inset from its edges. */
const KEYBOARD_INSET = 2;
const KEYBOARD_HEIGHT = 0.3;
/**
 * The open lid rises from a hinge at the front of the base and leans toward
 * the viewer, at about 110 degrees from the keyboard. A box cannot lean, so
 * the lid is a few slabs, each a step further forward.
 */
const LID_RISE = 9.5;
const LID_LEAN = 3.6;
const LID_STEPS = 3;
const LID_THICKNESS = 1.5;
/** The lit logo on the back of the lid, and the light of the screen over its top edge. */
const LOGO_WIDTH = 3;
const GLOW_THICKNESS = 0.3;
const GLOW_INSET = 2;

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

interface LaptopFrame {
  left: number;
  right: number;
  /** The front of the base, toward the viewer, where the hinge is. */
  front: number;
  /** The back of the base, toward the character. */
  back: number;
  deskTop: number;
}

function laptopFrameOf(deskBox: Extent): LaptopFrame {
  const { top: deskTop, front: deskFront } = spanOf(deskBox);
  const { x } = deskBox.center;
  const front = deskFront - LAPTOP_INSET;
  return {
    left: x - LAPTOP_WIDTH / 2,
    right: x + LAPTOP_WIDTH / 2,
    front,
    back: front - LAPTOP_DEPTH,
    deskTop,
  };
}

/** The base with the keyboard on it, toward the character. */
function laptopBase({ left, right, front, back, deskTop }: LaptopFrame) {
  const baseTop = deskTop + LAPTOP_BASE_HEIGHT;
  return [
    box(
      BODY_TONE,
      { x: left, y: deskTop, z: back },
      { x: right, y: baseTop, z: front },
    ),
    box(
      KEYS_TONE,
      { x: left + KEYBOARD_INSET, y: baseTop, z: back + KEYBOARD_INSET },
      {
        x: right - KEYBOARD_INSET,
        y: baseTop + KEYBOARD_HEIGHT,
        z: front - KEYBOARD_INSET,
      },
    ),
  ];
}

/**
 * The open lid, stepped forward as it rises: its screen faces the character
 * and its back faces the viewer.
 */
function laptopLid({ left, right, front, deskTop }: LaptopFrame): SceneBox[] {
  const baseTop = deskTop + LAPTOP_BASE_HEIGHT;
  const stepRise = LID_RISE / LID_STEPS;
  return Array.from({ length: LID_STEPS }, (_, step) => {
    const stepFront = front + (LID_LEAN * (step + 1)) / LID_STEPS;
    return box(
      BODY_TONE,
      { x: left, y: baseTop + step * stepRise, z: stepFront - LID_THICKNESS },
      { x: right, y: baseTop + (step + 1) * stepRise, z: stepFront },
    );
  });
}

/** The light of a working laptop: a logo on the back of the lid and the screen's glow over its top. */
function laptopGlow({ left, right, front, deskTop }: LaptopFrame): SceneBox[] {
  const x = (left + right) / 2;
  const lidTop = deskTop + LAPTOP_BASE_HEIGHT + LID_RISE;
  const lidFront = front + LID_LEAN;
  // The logo covers the middle step of the lid, on its back.
  const middleStep = Math.floor(LID_STEPS / 2);
  const stepRise = LID_RISE / LID_STEPS;
  const logoFront = front + (LID_LEAN * (middleStep + 1)) / LID_STEPS;
  const logoBottom = deskTop + LAPTOP_BASE_HEIGHT + middleStep * stepRise;
  return [
    box(
      "screen-lit",
      { x: x - LOGO_WIDTH / 2, y: logoBottom, z: logoFront },
      {
        x: x + LOGO_WIDTH / 2,
        y: logoBottom + stepRise,
        z: logoFront + GLOW_THICKNESS,
      },
    ),
    box(
      "screen-lit",
      { x: left + GLOW_INSET, y: lidTop, z: lidFront - LID_THICKNESS },
      { x: right - GLOW_INSET, y: lidTop + GLOW_THICKNESS, z: lidFront },
    ),
  ];
}

/**
 * The laptop on a desk, seen from the front: the keyboard toward the
 * character, the lid open toward the viewer so that its screen faces the
 * character, and a glow while the agent works; a closed laptop is one
 * thicker slab (0089).
 */
function laptopOn(deskBox: Extent, laptop: LaptopState): SceneBox[] {
  const frame = laptopFrameOf(deskBox);
  const { left, right, front, back, deskTop } = frame;
  const [base, keyboard] = laptopBase(frame);
  if (laptop === "closed") {
    const baseTop = deskTop + LAPTOP_BASE_HEIGHT;
    const closedLid = box(
      BODY_TONE,
      { x: left, y: baseTop, z: back },
      { x: right, y: baseTop + CLOSED_LID_THICKNESS, z: front },
    );
    return [base, closedLid];
  }
  const parts = [base, keyboard, ...laptopLid(frame)];
  return laptop === "lit" ? [...parts, ...laptopGlow(frame)] : parts;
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
