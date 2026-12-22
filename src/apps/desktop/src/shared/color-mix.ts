// SPDX-License-Identifier: AGPL-3.0-or-later

const HEX_COLOR = /^#[0-9a-f]{6}$/i;
const CHANNEL_MAX = 255;
const BYTE_BITS = 8;
const BYTE_MASK = 0xff;

export function isHexColor(value: string): boolean {
  return HEX_COLOR.test(value);
}

/** The red, green, and blue channels (0 to 255) of a `#rrggbb` color. */
export function channelsOf(hex: string): number[] {
  const value = parseInt(hex.slice(1), 16);
  return [
    (value >> (BYTE_BITS * 2)) & BYTE_MASK,
    (value >> BYTE_BITS) & BYTE_MASK,
    value & BYTE_MASK,
  ];
}

/** The `#rrggbb` color of channels, rounded and kept between 0 and 255. */
export function hexOf(channels: readonly number[]): string {
  return `#${channels
    .map((channel) =>
      Math.round(Math.min(CHANNEL_MAX, Math.max(0, channel)))
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
}

/** The color a `share` of the way from `hex` to a gray of `target` (0 to 255). */
export function mixed(hex: string, target: number, share: number): string {
  return hexOf(
    channelsOf(hex).map((channel) => channel + (target - channel) * share),
  );
}

/** The color a `share` of the way from one `#rrggbb` color to another, mixed in sRGB. */
export function mixedWith(from: string, to: string, share: number): string {
  const end = channelsOf(to);
  return hexOf(
    channelsOf(from).map(
      (channel, index) => channel + (end[index] - channel) * share,
    ),
  );
}
