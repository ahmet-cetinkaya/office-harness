// SPDX-License-Identifier: AGPL-3.0-or-later

import { mixedWith } from "../../../shared/color-mix";
import { SKY_COLORS } from "./art/sky-colors";
import { NIGHT_STEP } from "./office-look";

/*
 * The sky in the window panes (0092/FR-009): a gradient from the zenith to
 * the horizon, light clouds by day, and stars at night, painted with 2D calls
 * so that no image file ships. The picture is still, and the same picture is
 * painted for the same step, so a repaint changes nothing the person sees
 * unless the step changed.
 */

/** The size of the painted picture; a pane is a little wider than high. */
export const SKY_WIDTH = 128;
export const SKY_HEIGHT = 96;

const DUSK_STEP = NIGHT_STEP / 2;
const CLOUD_ALPHA = 0.85;
const STAR_COUNT = 40;
/** The stars stay in the upper part of the picture, away from the horizon glow. */
const STAR_BAND = 0.7;
const STAR_SEED = 20261220;
const RANDOM_MULTIPLIER = 1664525;
const RANDOM_INCREMENT = 1013904223;
const RANDOM_MODULUS = 2 ** 32;
const BIG_STAR_EVERY = 6;

/** A cloud is a few overlapping ellipses, by their share of the picture. */
interface CloudPuff {
  x: number;
  y: number;
  width: number;
  height: number;
}

const CLOUD_PUFFS: readonly CloudPuff[] = [
  { x: 0.28, y: 0.3, width: 0.3, height: 0.1 },
  { x: 0.2, y: 0.34, width: 0.2, height: 0.08 },
  { x: 0.36, y: 0.35, width: 0.22, height: 0.08 },
  { x: 0.74, y: 0.58, width: 0.32, height: 0.11 },
  { x: 0.64, y: 0.62, width: 0.2, height: 0.08 },
  { x: 0.84, y: 0.63, width: 0.2, height: 0.08 },
  { x: 0.5, y: 0.14, width: 0.22, height: 0.07 },
];

interface Star {
  x: number;
  y: number;
  size: number;
}

/** The same stars on every paint: a fixed sequence, not the clock. */
function starsOf(): Star[] {
  let state = STAR_SEED;
  const next = (): number => {
    state = (state * RANDOM_MULTIPLIER + RANDOM_INCREMENT) % RANDOM_MODULUS;
    return state / RANDOM_MODULUS;
  };
  return Array.from({ length: STAR_COUNT }, (_, index) => ({
    x: next() * SKY_WIDTH,
    y: next() * SKY_HEIGHT * STAR_BAND,
    size: index % BIG_STAR_EVERY === 0 ? 2 : 1,
  }));
}

const STARS = starsOf();

export interface SkyGradient {
  zenith: string;
  horizon: string;
}

/** The gradient at a step: the day sky, warm at dusk, the night sky, mixed in sRGB between. */
export function skyGradientAt(step: number): SkyGradient {
  const { day, dusk, night } = SKY_COLORS;
  if (step <= 0) return day;
  if (step >= NIGHT_STEP) return night;
  const [from, to, share] =
    step <= DUSK_STEP
      ? [day, dusk, step / DUSK_STEP]
      : [dusk, night, (step - DUSK_STEP) / DUSK_STEP];
  return {
    zenith: mixedWith(from.zenith, to.zenith, share),
    horizon: mixedWith(from.horizon, to.horizon, share),
  };
}

/** How much of the clouds shows: all by day, none from the dusk step on. */
export function cloudShareOf(step: number): number {
  return Math.max(0, 1 - step / DUSK_STEP);
}

/** How much of the stars shows: none until the dusk step, all at night. */
export function starShareOf(step: number): number {
  return Math.max(0, (step - DUSK_STEP) / DUSK_STEP);
}

/**
 * The colors that can lie behind a sign over a pane at a step: the two ends
 * of the gradient, and the cloud and the star as they show over the sky.
 */
export function skyBehindColorsOf(step: number): string[] {
  const { zenith, horizon } = skyGradientAt(step);
  return [
    zenith,
    horizon,
    mixedWith(horizon, SKY_COLORS.cloud, cloudShareOf(step) * CLOUD_ALPHA),
    mixedWith(zenith, SKY_COLORS.star, starShareOf(step)),
  ];
}

/** The part of the 2D context that the picture needs, so a test can record it. */
export type SkyContext = Pick<
  CanvasRenderingContext2D,
  | "createLinearGradient"
  | "fillRect"
  | "beginPath"
  | "ellipse"
  | "fill"
  | "fillStyle"
  | "globalAlpha"
>;

function paintGradient(context: SkyContext, step: number): void {
  const { zenith, horizon } = skyGradientAt(step);
  const gradient = context.createLinearGradient(0, 0, 0, SKY_HEIGHT);
  gradient.addColorStop(0, zenith);
  gradient.addColorStop(1, horizon);
  context.globalAlpha = 1;
  context.fillStyle = gradient;
  context.fillRect(0, 0, SKY_WIDTH, SKY_HEIGHT);
}

function paintClouds(context: SkyContext, share: number): void {
  if (share <= 0) return;
  context.fillStyle = SKY_COLORS.cloud;
  context.globalAlpha = share * CLOUD_ALPHA;
  for (const { x, y, width, height } of CLOUD_PUFFS) {
    context.beginPath();
    context.ellipse(
      x * SKY_WIDTH,
      y * SKY_HEIGHT,
      (width * SKY_WIDTH) / 2,
      (height * SKY_HEIGHT) / 2,
      0,
      0,
      2 * Math.PI,
    );
    context.fill();
  }
}

function paintStars(context: SkyContext, share: number): void {
  if (share <= 0) return;
  context.fillStyle = SKY_COLORS.star;
  context.globalAlpha = share;
  for (const { x, y, size } of STARS) {
    context.fillRect(Math.floor(x), Math.floor(y), size, size);
  }
}

/** Paints the sky of a step over the whole picture. */
export function paintSky(context: SkyContext, step: number): void {
  paintGradient(context, step);
  paintClouds(context, cloudShareOf(step));
  paintStars(context, starShareOf(step));
}
