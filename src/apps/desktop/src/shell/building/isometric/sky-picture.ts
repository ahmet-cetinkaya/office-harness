// SPDX-License-Identifier: AGPL-3.0-or-later

import { channelsOf, hexOf, mixedWith } from "../../../shared/color-mix";
import { SKY_LIGHT } from "./art/sky-colors";
import { NIGHT_STEP } from "./office-look";
import { STRIP_PANES } from "./room-furniture";
import type { SceneColors } from "./scene-colors";

/*
 * The sky in the windows (0092/FR-009): one flat color, with at most one soft
 * cloud by day and a few dim stars at night in each window, painted with 2D
 * calls so that no image file ships. It stays quiet on purpose, so that it
 * does not draw the eye away from the agents. The picture is still, and the
 * same step paints the same picture.
 */

/** The part of a window picture that one pane shows. */
const PANE_WIDTH = 64;
const PANE_HEIGHT = 48;
const WINDOW_WIDTH = STRIP_PANES * PANE_WIDTH;

const DUSK_STEP = NIGHT_STEP / 2;
const CHANNEL_MAX = 255;
/** How far a star stands from the sky toward white: visible, and dim. */
const STAR_LIFT = 0.35;
const STAR_SIZE = 2;

/** An ellipse of a cloud, in pixels of a window picture. */
interface CloudPuff {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface Star {
  x: number;
  y: number;
}

interface WindowPicture {
  cloud: readonly CloudPuff[];
  stars: readonly Star[];
}

/** The pictures that the windows take turns to show, so neighbours differ. */
const WINDOW_PICTURES: readonly WindowPicture[] = [
  {
    cloud: [
      { x: 44, y: 17, width: 34, height: 10 },
      { x: 30, y: 20, width: 24, height: 8 },
      { x: 59, y: 20, width: 22, height: 8 },
    ],
    stars: [
      { x: 18, y: 12 },
      { x: 76, y: 30 },
      { x: 118, y: 10 },
      { x: 170, y: 24 },
    ],
  },
  {
    cloud: [
      { x: 146, y: 27, width: 32, height: 9 },
      { x: 133, y: 30, width: 22, height: 7 },
      { x: 160, y: 30, width: 20, height: 7 },
    ],
    stars: [
      { x: 32, y: 26 },
      { x: 82, y: 11 },
      { x: 140, y: 34 },
      { x: 178, y: 9 },
      { x: 10, y: 8 },
    ],
  },
  {
    cloud: [],
    stars: [
      { x: 48, y: 14 },
      { x: 108, y: 28 },
      { x: 164, y: 13 },
    ],
  },
];

export const SKY_PICTURE_COUNT = WINDOW_PICTURES.length;
export const SKY_WIDTH = WINDOW_WIDTH;
export const SKY_HEIGHT = SKY_PICTURE_COUNT * PANE_HEIGHT;

export type SkyColors = Pick<
  SceneColors,
  "sky-day" | "sky-night" | "sky-cloud"
>;

/** The color of the whole sky at a step: the day blue, the night blue, or the mix of both. */
export function skyColorAt(step: number, colors: SkyColors): string {
  const share = Math.min(1, Math.max(0, step / NIGHT_STEP));
  return mixedWith(colors["sky-day"], colors["sky-night"], share);
}

/** How much of the clouds shows: all by day, none from the dusk step on. */
export function cloudShareOf(step: number): number {
  return Math.max(0, 1 - step / DUSK_STEP);
}

/**
 * The cloud at a step. The theme gives the cloud of its day sky; each channel
 * keeps its share of the way to white into dusk, where the cloud fades out.
 */
export function cloudColorAt(step: number, colors: SkyColors): string {
  const day = channelsOf(colors["sky-day"]);
  const cloud = channelsOf(colors["sky-cloud"]);
  const share = cloudShareOf(step);
  return hexOf(
    channelsOf(skyColorAt(step, colors)).map((channel, index) => {
      const lift = (cloud[index] - day[index]) / (CHANNEL_MAX - day[index]);
      return channel + (CHANNEL_MAX - channel) * lift * share;
    }),
  );
}

/** How much of the stars shows: none until the dusk step, all at night. */
export function starShareOf(step: number): number {
  return Math.max(0, (step - DUSK_STEP) / DUSK_STEP);
}

/** A star at a step: the sky, lifted a little toward white. */
export function starColorAt(step: number, colors: SkyColors): string {
  return mixedWith(
    skyColorAt(step, colors),
    SKY_LIGHT,
    starShareOf(step) * STAR_LIFT,
  );
}

/** The part of the 2D context that the picture needs, so a test can record it. */
export type SkyContext = Pick<
  CanvasRenderingContext2D,
  "fillRect" | "beginPath" | "ellipse" | "fill" | "fillStyle"
>;

function paintCloud(
  context: SkyContext,
  cloud: readonly CloudPuff[],
  top: number,
): void {
  for (const { x, y, width, height } of cloud) {
    context.beginPath();
    context.ellipse(x, top + y, width / 2, height / 2, 0, 0, 2 * Math.PI);
    context.fill();
  }
}

function paintStars(
  context: SkyContext,
  stars: readonly Star[],
  top: number,
): void {
  for (const { x, y } of stars) {
    context.fillRect(x, top + y, STAR_SIZE, STAR_SIZE);
  }
}

/** Paints every window picture of a step, one below the other. */
export function paintSky(
  context: SkyContext,
  step: number,
  colors: SkyColors,
): void {
  const cloudShare = cloudShareOf(step);
  const starShare = starShareOf(step);
  context.fillStyle = skyColorAt(step, colors);
  context.fillRect(0, 0, SKY_WIDTH, SKY_HEIGHT);
  WINDOW_PICTURES.forEach(({ cloud, stars }, index) => {
    const top = index * PANE_HEIGHT;
    if (cloudShare > 0) {
      context.fillStyle = cloudColorAt(step, colors);
      paintCloud(context, cloud, top);
    }
    if (starShare > 0) {
      context.fillStyle = starColorAt(step, colors);
      paintStars(context, stars, top);
    }
  });
}
