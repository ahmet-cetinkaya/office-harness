// SPDX-License-Identifier: AGPL-3.0-or-later

export type EyeShape = "open" | "half" | "closed" | "cross";

/** How lit the laptop is: lit while the agent works, closed after it exits. */
export type LaptopState = "lit" | "dim" | "closed";

export interface CharacterLook {
  shape: EyeShape;
  /** Where the pupils look, in eye radii from the centre. */
  gaze: { x: number; y: number };
  blinks: boolean;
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
    hasSleepSign: false,
    isFaded: false,
    laptop: "lit",
  },
  waiting_for_input: {
    shape: "open",
    gaze: FORWARD,
    blinks: true,
    hasSleepSign: false,
    isFaded: false,
    laptop: "dim",
  },
  failed: {
    shape: "cross",
    gaze: FORWARD,
    blinks: false,
    hasSleepSign: false,
    isFaded: false,
    laptop: "dim",
  },
  asleep: {
    shape: "closed",
    gaze: FORWARD,
    blinks: false,
    hasSleepSign: true,
    isFaded: false,
    laptop: "dim",
  },
  stopped: {
    shape: "open",
    gaze: FORWARD,
    blinks: false,
    hasSleepSign: false,
    isFaded: true,
    laptop: "dim",
  },
  starting: {
    shape: "half",
    gaze: FORWARD,
    blinks: false,
    hasSleepSign: false,
    isFaded: false,
    laptop: "dim",
  },
  exited: {
    shape: "closed",
    gaze: FORWARD,
    blinks: false,
    hasSleepSign: false,
    isFaded: false,
    laptop: "closed",
  },
  interrupted: {
    shape: "half",
    gaze: ASIDE,
    blinks: false,
    hasSleepSign: false,
    isFaded: false,
    laptop: "dim",
  },
};

/** The look of a status word of the server; a word that is new looks like `starting`. */
export function lookOf(status: string): CharacterLook {
  return LOOK_BY_STATUS[status] ?? LOOK_BY_STATUS.starting;
}
