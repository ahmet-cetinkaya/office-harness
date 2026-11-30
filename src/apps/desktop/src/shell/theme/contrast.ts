// SPDX-License-Identifier: AGPL-3.0-or-later

const HEX_COLOUR = /^#([0-9a-f]{6})$/i;
const LINEAR_THRESHOLD = 0.04045;
const RED_WEIGHT = 0.2126;
const GREEN_WEIGHT = 0.7152;
const BLUE_WEIGHT = 0.0722;
const FLARE = 0.05;

function linearChannel(channel: number): number {
  const unit = channel / 255;
  return unit <= LINEAR_THRESHOLD
    ? unit / 12.92
    : ((unit + 0.055) / 1.055) ** 2.4;
}

/** The WCAG 2 relative luminance of a `#rrggbb` colour. */
export function relativeLuminance(hex: string): number {
  const match = HEX_COLOUR.exec(hex);
  if (!match) throw new Error(`Not a #rrggbb colour: ${hex}`);
  const value = parseInt(match[1], 16);
  const red = linearChannel((value >> 16) & 0xff);
  const green = linearChannel((value >> 8) & 0xff);
  const blue = linearChannel(value & 0xff);
  return RED_WEIGHT * red + GREEN_WEIGHT * green + BLUE_WEIGHT * blue;
}

/** The WCAG 2 contrast ratio of two `#rrggbb` colours, from 1 to 21. */
export function contrastRatio(first: string, second: string): number {
  const [lighter, darker] = [
    relativeLuminance(first),
    relativeLuminance(second),
  ].sort((left, right) => right - left);
  return (lighter + FLARE) / (darker + FLARE);
}
