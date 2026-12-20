// SPDX-License-Identifier: AGPL-3.0-or-later

import { channelsOf, hexOf, mixedWith } from "../../../shared/color-mix";
import { Vector3 } from "three";
import { lightShareOf, shadeOf } from "./light";
import { NIGHT_STEP } from "./office-look";

/*
 * The colors of the day and night looks (0092): the sky of the windows, the
 * glow of a lit lamp, and a lit part as the scene draws it. The scene shades
 * linear color, so a lit part is the decoded color of its tone times the
 * shade of its face, times the share of light that the look keeps (0092/D2).
 */

const CHANNEL_MAX = 255;
const DUSK_STEP = NIGHT_STEP / 2;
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

/** The tokens that give the sky of the windows, in the theme that applies. */
export interface SkyColors {
  day: string;
  dusk: string;
  night: string;
}

/**
 * The color of the window panes at a step: the day pane at step 0, the dusk
 * sky at step 30, the night sky at step 60, mixed in sRGB between (0092/D4).
 */
export function skyColorOf(sky: SkyColors, step: number): string {
  if (step <= 0) return sky.day;
  if (step >= NIGHT_STEP) return sky.night;
  if (step <= DUSK_STEP) return mixedWith(sky.day, sky.dusk, step / DUSK_STEP);
  return mixedWith(sky.dusk, sky.night, (step - DUSK_STEP) / DUSK_STEP);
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
