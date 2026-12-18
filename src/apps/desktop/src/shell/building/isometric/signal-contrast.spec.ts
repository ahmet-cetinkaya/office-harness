// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { contrastRatio } from "../../../shared/contrast";
import { SIGNAL_CONTRAST_MINIMUM, signalColorOf } from "./signal-color";

/*
 * The brightest point of a signal takes the theme accent (`--pri`), which
 * each icon palette sets per theme (0071), against the scene floor, which no
 * palette changes (0081/FR-008, SC-008).
 */

const PALETTE_COUNT = 14;
const HUE_LIMIT_DEGREES = 10;

const SOURCE_ROOT = join(import.meta.dir, "../../..");
const tokensCss = readFileSync(join(SOURCE_ROOT, "styles/tokens.css"), "utf8");
// Read as text: the module's public face does not export its palettes.
const palettesSource = readFileSync(
  join(SOURCE_ROOT, "modules/icon-color/models/icon-palettes.ts"),
  "utf8",
);

const DARK_BLOCK = /:root\s*\{([^}]*)\}/;
const LIGHT_BLOCK = /:root\[data-theme="light"\]\s*\{([^}]*)\}/;
const FLOOR_TOKEN = /--iso-floor:\s*(#[0-9a-f]{6});/i;
const ACCENT_ENTRY =
  /accent:\s*\{\s*dark:\s*"(#[0-9a-f]{6})",\s*light:\s*"(#[0-9a-f]{6})"\s*\}/gi;

function floorIn(block: RegExp): string {
  const body = block.exec(tokensCss)?.[1] ?? "";
  return FLOOR_TOKEN.exec(body)?.[1] ?? "";
}

/** The hue of a `#rrggbb` color in degrees, as HSL names it. */
function hueOf(hex: string): number {
  const value = parseInt(hex.slice(1), 16);
  const [red, green, blue] = [value >> 16, value >> 8, value].map(
    (channel) => (channel & 0xff) / 255,
  );
  const high = Math.max(red, green, blue);
  const spread = high - Math.min(red, green, blue);
  if (spread === 0) return 0;
  const sector =
    high === red
      ? ((green - blue) / spread + 6) % 6
      : high === green
        ? (blue - red) / spread + 2
        : (red - green) / spread + 4;
  return sector * 60;
}

function hueDistance(first: string, second: string): number {
  const distance = Math.abs(hueOf(first) - hueOf(second)) % 360;
  return Math.min(distance, 360 - distance);
}

const darkFloor = floorIn(DARK_BLOCK);
const lightFloor = floorIn(LIGHT_BLOCK);
const accentPairs = [...palettesSource.matchAll(ACCENT_ENTRY)].flatMap(
  ([, dark, light]) => [
    { accent: dark, floor: darkFloor },
    { accent: light, floor: lightFloor },
  ],
);

describe("signal color", () => {
  test("every palette gives 3:1 on the floor in both themes, in its hue (28 of 28)", () => {
    expect(accentPairs).toHaveLength(PALETTE_COUNT * 2);
    const passing = accentPairs.filter(({ accent, floor }) => {
      const color = signalColorOf(accent, floor);
      return (
        contrastRatio(color, floor) >= SIGNAL_CONTRAST_MINIMUM &&
        hueDistance(color, accent) <= HUE_LIMIT_DEGREES
      );
    });
    expect(passing).toHaveLength(PALETTE_COUNT * 2);
  });

  test("an accent with 3:1 already stays as it is", () => {
    for (const { accent, floor } of accentPairs) {
      if (contrastRatio(accent, floor) < SIGNAL_CONTRAST_MINIMUM) continue;
      expect(signalColorOf(accent, floor)).toBe(accent);
    }
  });

  test("a weak accent is lightened on a dark floor and darkened on a light one", () => {
    const weakOnDark = "#5a4a2a";
    const lifted = signalColorOf(weakOnDark, darkFloor);
    expect(contrastRatio(lifted, darkFloor)).toBeGreaterThanOrEqual(
      SIGNAL_CONTRAST_MINIMUM,
    );
    expect(hueDistance(lifted, weakOnDark)).toBeLessThanOrEqual(
      HUE_LIMIT_DEGREES,
    );

    const weakOnLight = "#d0b080";
    const deepened = signalColorOf(weakOnLight, lightFloor);
    expect(contrastRatio(deepened, lightFloor)).toBeGreaterThanOrEqual(
      SIGNAL_CONTRAST_MINIMUM,
    );
    expect(hueDistance(deepened, weakOnLight)).toBeLessThanOrEqual(
      HUE_LIMIT_DEGREES,
    );
  });

  test("a color that is not #rrggbb is kept", () => {
    expect(signalColorOf("var(--pri)", darkFloor)).toBe("var(--pri)");
  });
});
