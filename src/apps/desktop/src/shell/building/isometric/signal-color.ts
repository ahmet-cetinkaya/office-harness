// SPDX-License-Identifier: AGPL-3.0-or-later

import { contrastRatio, relativeLuminance } from "../../../shared/contrast";
import { hexOf, isHexColor, mixed } from "../../../shared/color-mix";

/*
 * The color of a signal's brightest point (0081/FR-008): the accent of the
 * palette, or, where it gives less than 3:1 against a scene floor, the accent
 * mixed step by step toward white on dark floors or toward black on light
 * ones. A mix with white or black keeps the hue. The floors are the floor of
 * the day look and of the night look (0092/D6), so the color does not change
 * with the time of day.
 */

export const SIGNAL_CONTRAST_MINIMUM = 3;
const MIX_STEPS = 20;
const CHANNEL_MAX = 255;
/** Below this luminance a floor counts as dark, so the light goes lighter. */
const DARK_FLOOR_LUMINANCE = 0.18;

function target(floors: readonly string[]): number {
  const areAllDark = floors.every(
    (floor) => relativeLuminance(floor) < DARK_FLOOR_LUMINANCE,
  );
  return areAllDark ? CHANNEL_MAX : 0;
}

/** The accent, or the nearest lighter or darker one of its hue with 3:1 on every floor. */
export function signalColorOf(
  accent: string,
  floors: readonly string[],
): string {
  if (!isHexColor(accent) || !floors.every(isHexColor)) return accent;
  const mixTarget = target(floors);
  for (let step = 0; step <= MIX_STEPS; step += 1) {
    const color = mixed(accent, mixTarget, step / MIX_STEPS);
    const isClear = floors.every(
      (floor) => contrastRatio(color, floor) >= SIGNAL_CONTRAST_MINIMUM,
    );
    if (isClear) return color;
  }
  return hexOf([mixTarget, mixTarget, mixTarget]);
}
