// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { channelsOf } from "../../../shared/color-mix";
import { contrastRatio, relativeLuminance } from "../../../shared/contrast";
import { NIGHT_STEP } from "./office-look";
import {
  cloudShareOf,
  paintSky,
  skyColorAt,
  SKY_HEIGHT,
  SKY_PICTURE_COUNT,
  SKY_WIDTH,
  starShareOf,
  type SkyContext,
} from "./sky-picture";

const DUSK_STEP = NIGHT_STEP / 2;
const COLORS = {
  "sky-day": "#b3bfc8",
  "sky-night": "#1e2533",
  "sky-cloud": "#d6dde2",
};
/** A cloud or a star over the sky stays under this ratio, so it stays quiet. */
const QUIET_CLOUD_RATIO = 1.5;
const QUIET_STAR_RATIO = 3.5;
const MIN_STARS = 3;
const MAX_STARS = 5;

interface Mark {
  window: number;
  color: string;
}

interface Drawing {
  sky: string[];
  clouds: Mark[];
  stars: Mark[];
}

/** A context that records what the picture draws, so no canvas is needed. */
function paintedAt(step: number): Drawing {
  const drawing: Drawing = { sky: [], clouds: [], stars: [] };
  const markAt = (y: number): Mark => ({
    window: Math.floor(y / (SKY_HEIGHT / SKY_PICTURE_COUNT)),
    color: context.fillStyle,
  });
  const context = {
    fillStyle: "",
    fillRect: (_x: number, y: number, width: number) => {
      if (width === SKY_WIDTH) drawing.sky.push(context.fillStyle);
      else drawing.stars.push(markAt(y));
    },
    beginPath: () => undefined,
    ellipse: (_x: number, y: number) => {
      drawing.clouds.push(markAt(y));
    },
    fill: () => undefined,
  };
  paintSky(context as unknown as SkyContext, step, COLORS);
  return drawing;
}

const marksPerWindow = (marks: Mark[]): number[] =>
  Array.from(
    { length: SKY_PICTURE_COUNT },
    (_, window) => marks.filter((mark) => mark.window === window).length,
  );

describe("the sky picture (0092/FR-009)", () => {
  test("is one flat color of the theme, by day, at night, and in between", () => {
    expect(paintedAt(0).sky).toEqual([COLORS["sky-day"]]);
    expect(paintedAt(NIGHT_STEP).sky).toEqual([COLORS["sky-night"]]);
    expect(paintedAt(DUSK_STEP).sky).toEqual([skyColorAt(DUSK_STEP, COLORS)]);
  });

  test("mixes the day color into the night color, darker at each step", () => {
    const luminances = Array.from({ length: NIGHT_STEP + 1 }, (_, step) =>
      relativeLuminance(skyColorAt(step, COLORS)),
    );
    expect(luminances).toEqual([...luminances].sort((a, b) => b - a));
    expect(new Set(channelsOf(skyColorAt(DUSK_STEP, COLORS))).size).toBe(3);
  });

  test("shows no star by day and at most one soft cloud in a window", () => {
    const day = paintedAt(0);
    expect(day.stars).toEqual([]);
    // One cloud is up to three overlapping ellipses; one window has none.
    expect(marksPerWindow(day.clouds)).toEqual([3, 3, 0]);
    for (const { color } of day.clouds) {
      expect(color).toBe(COLORS["sky-cloud"]);
      expect(contrastRatio(color, COLORS["sky-day"])).toBeLessThan(
        QUIET_CLOUD_RATIO,
      );
    }
  });

  test("shows no cloud at night and 3 to 5 dim stars of one color in each window", () => {
    const night = paintedAt(NIGHT_STEP);
    expect(night.clouds).toEqual([]);
    for (const count of marksPerWindow(night.stars)) {
      expect(count).toBeGreaterThanOrEqual(MIN_STARS);
      expect(count).toBeLessThanOrEqual(MAX_STARS);
    }
    const colors = new Set(night.stars.map(({ color }) => color));
    expect(colors.size).toBe(1);
    const [color] = colors;
    expect(contrastRatio(color, COLORS["sky-night"])).toBeLessThan(
      QUIET_STAR_RATIO,
    );
  });

  test("fades the clouds out by the dusk step and the stars in from it", () => {
    expect(cloudShareOf(0)).toBe(1);
    expect(cloudShareOf(DUSK_STEP)).toBe(0);
    expect(starShareOf(DUSK_STEP)).toBe(0);
    expect(starShareOf(NIGHT_STEP)).toBe(1);
    expect(paintedAt(DUSK_STEP - 1).clouds.length).toBeGreaterThan(0);
    expect(paintedAt(DUSK_STEP).clouds).toEqual([]);
    expect(paintedAt(DUSK_STEP).stars).toEqual([]);
    expect(paintedAt(DUSK_STEP + 1).stars.length).toBeGreaterThan(0);
  });

  test("paints the same picture for the same step", () => {
    expect(paintedAt(45)).toEqual(paintedAt(45));
  });
});
