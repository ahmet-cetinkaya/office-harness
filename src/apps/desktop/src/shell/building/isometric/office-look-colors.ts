// SPDX-License-Identifier: AGPL-3.0-or-later

import { channelsOf, hexOf } from "../../../shared/color-mix";
import { Vector3 } from "three";
import { lightShareOf, shadeOf } from "./light";
import { NIGHT_STEP } from "./office-look";

/*
 * The colors of the day and night looks (0092): the glow of a lit lamp and a
 * lit part as the scene draws it. The scene shades linear color, so a lit part
 * is the decoded color of its tone times the shade of its face, times the
 * share of light that the look keeps (0092/D2).
 */

const CHANNEL_MAX = 255;
const SRGB_THRESHOLD = 0.04045;
const SRGB_GAMMA_THRESHOLD = 0.0031308;
/**
 * How much of the glow color a lit lamp shade adds to each of its faces
 * (0092/D5): the full glow, so that even the pale shade of a floor lamp shows
 * brighter than by day.
 */
export const LAMP_GLOW_INTENSITY = 1;

function toLinear(channel: number): number {
  const unit = channel / CHANNEL_MAX;
  return unit <= SRGB_THRESHOLD
    ? unit / 12.92
    : ((unit + 0.055) / 1.055) ** 2.4;
}

function toSrgb(linear: number): number {
  const unit = Math.min(1, Math.max(0, linear));
  const encoded =
    unit <= SRGB_GAMMA_THRESHOLD
      ? unit * 12.92
      : 1.055 * unit ** (1 / 2.4) - 0.055;
  return encoded * CHANNEL_MAX;
}

/** The glow that a lit lamp adds to each face, in linear light. */
export interface LampGlow {
  color: string;
  intensity: number;
}

/**
 * The color that the scene shows for a part of `hex` on a face of `faceShade`
 * while the look keeps `lightShare` of the day light, with the glow of a lit
 * lamp shade when there is one. A channel above full light shows as full.
 */
export function litColorOf(
  hex: string,
  faceShade: number,
  lightShare: number,
  glow?: LampGlow,
): string {
  const glowChannels = glow ? channelsOf(glow.color).map(toLinear) : null;
  return hexOf(
    channelsOf(hex).map((channel, index) => {
      const lit = toLinear(channel) * faceShade * lightShare;
      const glowing = glowChannels
        ? glowChannels[index] * (glow?.intensity ?? 0)
        : 0;
      return toSrgb(lit + glowing);
    }),
  );
}

const TOP_FACE_SHADE = shadeOf(new Vector3(0, 1, 0));

/** The floor as the top face shows it at a step of the look. */
export function floorAtStep(floor: string, step: number): string {
  return litColorOf(floor, TOP_FACE_SHADE, lightShareOf(step));
}

/** The floor in the day look and in the night look. */
export function floorsOfLooks(floor: string): string[] {
  return [floorAtStep(floor, 0), floorAtStep(floor, NIGHT_STEP)];
}

/**
 * How much of the glow color one light pool adds at its middle. The graphics
 * chip blends the pool over the drawn color in sRGB, so the pool adds the
 * encoded glow times this strength (0092/D16).
 */
export const POOL_STRENGTH = 0.2;
/** The most pools that lie over each other at one point of a floor. */
export const MAX_STACKED_POOLS = 2;

/**
 * The color of a drawn surface under `stacked` pools of the glow color at
 * their middle, each at `poolShare` of its strength, as the additive blend
 * shows it. A channel above full shows
 * as full.
 */
export function pooledColorOf(
  hex: string,
  glowHex: string,
  poolShare = 1,
  stacked = MAX_STACKED_POOLS,
): string {
  const glow = channelsOf(glowHex);
  return hexOf(
    channelsOf(hex).map(
      (channel, index) =>
        channel + glow[index] * POOL_STRENGTH * poolShare * stacked,
    ),
  );
}
