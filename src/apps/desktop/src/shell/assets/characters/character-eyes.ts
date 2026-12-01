// SPDX-License-Identifier: AGPL-3.0-or-later

/** How the whole character moves in place while motion is on. */
export type Movement = "bob" | "breathe" | "still";

export type EyeShape = "open" | "half" | "closed" | "cross";

/** How lit the laptop is: lit while the agent works, closed after it exits. */
export type LaptopState = "lit" | "dim" | "closed";

export interface CharacterLook {
  shape: EyeShape;
  /** Where the pupils look, in eye radii from the centre. */
  gaze: { x: number; y: number };
  blinks: boolean;
  movement: Movement;
  hasSleepSign: boolean;
  isFaded: boolean;
  laptop: LaptopState;
}

const FORWARD = { x: 0, y: 0 };
const DOWN = { x: 0, y: 0.4 };
const ASIDE = { x: 0.5, y: 0 };

const LOOK_BY_STATUS: Record<string, CharacterLook> = {
  working: {
    shape: "open",
    gaze: DOWN,
    blinks: true,
    movement: "bob",
    hasSleepSign: false,
    isFaded: false,
    laptop: "lit",
  },
  waiting_for_input: {
    shape: "open",
    gaze: FORWARD,
    blinks: true,
    movement: "breathe",
    hasSleepSign: false,
    isFaded: false,
    laptop: "dim",
  },
  failed: {
    shape: "cross",
    gaze: FORWARD,
    blinks: false,
    movement: "still",
    hasSleepSign: false,
    isFaded: false,
    laptop: "dim",
  },
  asleep: {
    shape: "closed",
    gaze: FORWARD,
    blinks: false,
    movement: "breathe",
    hasSleepSign: true,
    isFaded: false,
    laptop: "dim",
  },
  stopped: {
    shape: "open",
    gaze: FORWARD,
    blinks: false,
    movement: "still",
    hasSleepSign: false,
    isFaded: true,
    laptop: "dim",
  },
  starting: {
    shape: "half",
    gaze: FORWARD,
    blinks: false,
    movement: "still",
    hasSleepSign: false,
    isFaded: false,
    laptop: "dim",
  },
  exited: {
    shape: "closed",
    gaze: FORWARD,
    blinks: false,
    movement: "still",
    hasSleepSign: false,
    isFaded: false,
    laptop: "closed",
  },
  interrupted: {
    shape: "half",
    gaze: ASIDE,
    blinks: false,
    movement: "still",
    hasSleepSign: false,
    isFaded: false,
    laptop: "dim",
  },
};

/** The look of a status word of the server; a word that is new looks like `starting`. */
export function lookOf(status: string): CharacterLook {
  return LOOK_BY_STATUS[status] ?? LOOK_BY_STATUS.starting;
}
