// SPDX-License-Identifier: AGPL-3.0-or-later

import { contrastRatio, relativeLuminance } from "../../../shared/contrast";

/*
 * The color of a signal's brightest point (0081/FR-008): the accent of the
 * palette, or, where it gives less than 3:1 against the scene floor, the
 * accent mixed step by step toward white on a dark floor or toward black on
 * a light one. A mix with white or black keeps the hue.
 */

export const SIGNAL_CONTRAST_MINIMUM = 3;
const HEX_COLOR = /^#[0-9a-f]{6}$/i;
const MIX_STEPS = 20;
const CHANNEL_MAX = 255;
/** Below this luminance a floor counts as dark, so the light goes lighter. */
const DARK_FLOOR_LUMINANCE = 0.18;

function channelsOf(hex: string): number[] {
  const value = parseInt(hex.slice(1), 16);
  return [(value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff];
}

function hexOf(channels: number[]): string {
  return `#${channels
    .map((channel) => Math.round(channel).toString(16).padStart(2, "0"))
    .join("")}`;
}

function mixed(hex: string, target: number, share: number): string {
  return hexOf(
    channelsOf(hex).map((channel) => channel + (target - channel) * share),
  );
}

/** The accent, or the nearest lighter or darker one of its hue with 3:1 on the floor. */
export function signalColorOf(accent: string, floor: string): string {
  if (!HEX_COLOR.test(accent) || !HEX_COLOR.test(floor)) return accent;
  const target =
    relativeLuminance(floor) < DARK_FLOOR_LUMINANCE ? CHANNEL_MAX : 0;
  for (let step = 0; step <= MIX_STEPS; step += 1) {
    const color = mixed(accent, target, step / MIX_STEPS);
    if (contrastRatio(color, floor) >= SIGNAL_CONTRAST_MINIMUM) return color;
  }
  return hexOf(channelsOf(accent).map(() => target));
}
