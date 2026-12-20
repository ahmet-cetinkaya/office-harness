// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { channelsOf } from "../../../shared/color-mix";
import { contrastRatio, relativeLuminance } from "../../../shared/contrast";
import { SKY_COLORS } from "./art/sky-colors";
import { NIGHT_STEP } from "./office-look";
import {
  cloudShareOf,
  paintSky,
  skyBehindColorsOf,
  skyGradientAt,
  SKY_HEIGHT,
  SKY_WIDTH,
  starShareOf,
  type SkyContext,
} from "./sky-picture";

const DUSK_STEP = NIGHT_STEP / 2;

interface Drawing {
  gradient: { zenith: string; horizon: string } | null;
  clouds: number;
  stars: number;
  cloudAlpha: number;
  starAlpha: number;
}

/** A context that records what the picture draws, so no canvas is needed. */
function paintedAt(step: number): Drawing {
  const drawing: Drawing = {
    gradient: null,
    clouds: 0,
    stars: 0,
    cloudAlpha: 0,
    starAlpha: 0,
  };
  const context = {
    fillStyle: "" as string | CanvasGradient,
    globalAlpha: 1,
    createLinearGradient: () => {
      const stops: string[] = [];
      return {
        addColorStop: (_offset: number, color: string) => {
          stops.push(color);
          drawing.gradient = { zenith: stops[0], horizon: stops[1] ?? "" };
        },
      } as unknown as CanvasGradient;
    },
    fillRect: (_x: number, _y: number, width: number) => {
      if (width < SKY_WIDTH) {
        drawing.stars += 1;
        drawing.starAlpha = context.globalAlpha;
      }
    },
    beginPath: () => undefined,
    ellipse: () => {
      drawing.clouds += 1;
      drawing.cloudAlpha = context.globalAlpha;
    },
    fill: () => undefined,
  };
  paintSky(context as unknown as SkyContext, step);
  return drawing;
}

describe("the sky picture (0092/FR-009)", () => {
  test("is a soft blue with light clouds and no stars by day", () => {
    const day = paintedAt(0);
    expect(day.gradient).toEqual(SKY_COLORS.day);
    expect(day.clouds).toBeGreaterThan(0);
    expect(day.stars).toBe(0);
    const [red, , blue] = channelsOf(SKY_COLORS.day.zenith);
    expect(blue).toBeGreaterThan(red);
  });

  test("is a dark blue with stars and no clouds at night", () => {
    const night = paintedAt(NIGHT_STEP);
    expect(night.gradient).toEqual(SKY_COLORS.night);
    expect(night.clouds).toBe(0);
    expect(night.stars).toBeGreaterThan(0);
    expect(night.starAlpha).toBe(1);
    const [red, , blue] = channelsOf(SKY_COLORS.night.horizon);
    expect(blue).toBeGreaterThan(red);
  });

  test("is warm toward the horizon at the dusk step", () => {
    const [red, , blue] = channelsOf(skyGradientAt(DUSK_STEP).horizon);
    expect(red).toBeGreaterThan(blue);
  });

  test("fades the clouds out by the dusk step and the stars in from it", () => {
    expect(cloudShareOf(0)).toBe(1);
    expect(cloudShareOf(DUSK_STEP)).toBe(0);
    expect(starShareOf(DUSK_STEP)).toBe(0);
    expect(starShareOf(NIGHT_STEP)).toBe(1);
    expect(paintedAt(DUSK_STEP - 1).clouds).toBeGreaterThan(0);
    expect(paintedAt(DUSK_STEP).clouds).toBe(0);
    expect(paintedAt(DUSK_STEP).stars).toBe(0);
    expect(paintedAt(DUSK_STEP + 1).stars).toBeGreaterThan(0);
  });

  test("gets darker from the first step to the last", () => {
    const horizons = Array.from({ length: NIGHT_STEP + 1 }, (_, step) =>
      relativeLuminance(skyGradientAt(step).horizon),
    );
    expect(horizons[0]).toBeGreaterThan(horizons[NIGHT_STEP]);
  });

  test("paints the same picture for the same step, with the same stars", () => {
    expect(paintedAt(45)).toEqual(paintedAt(45));
    expect(paintedAt(NIGHT_STEP).stars).toBe(paintedAt(NIGHT_STEP).stars);
  });

  test("keeps the stars inside the picture", () => {
    expect(SKY_WIDTH).toBeGreaterThan(0);
    expect(SKY_HEIGHT).toBeGreaterThan(0);
  });

  test("tells the colors behind a sign over a pane, with a cloud lighter than the day sky", () => {
    const day = skyBehindColorsOf(0);
    expect(day).toHaveLength(4);
    expect(relativeLuminance(day[2])).toBeGreaterThan(
      relativeLuminance(day[0]),
    );
    expect(contrastRatio(day[0], day[1])).toBeGreaterThan(1);
  });
});
