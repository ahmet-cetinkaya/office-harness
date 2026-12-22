// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Vector3 } from "three";
import { contrastRatio, relativeLuminance } from "../../../shared/contrast";
import { DECOR_COLORS } from "./art/decor-colors";
import { MASCOT_COLORS } from "./art/mascot-colors";
import { lightShareOf, NIGHT_LIGHT_SHARE, poolShareOf, shadeOf } from "./light";
import {
  floorAtStep,
  LAMP_GLOW_INTENSITY,
  litColorOf,
  pooledColorOf,
} from "./office-look-colors";
import { SLEEP_HALO_INK } from "../../assets/characters/eye-shapes";
import { NIGHT_STEP, officeLookOf, type OfficeLook } from "./office-look";
import {
  cloudColorAt,
  skyColorAt,
  starColorAt,
  type SkyColors,
} from "./sky-picture";

const TEXT_MINIMUM = 4.5;
const PART_MINIMUM = 3;
const LOOK_COUNT = 124;
const MAX_NIGHT_LUMINANCE_SHARE = 0.6;
/** A cloud under this ratio against its sky cannot be made out (0092/SC-007). */
const MIN_DAY_CLOUD_CONTRAST = 1.3;
/** A cloud or a star over its sky stays under this ratio, so it draws no eye (0092/A6). */
const QUIET_CLOUD_RATIO = 1.5;
const QUIET_STAR_RATIO = 3.5;
/** A color keeps 8 bits, so a dark mascot color rounds by a few hundredths of its ratio. */
const RATIO_ROUNDING = 0.03;

const tokensCss = readFileSync(
  join(import.meta.dir, "../../../styles/tokens.css"),
  "utf8",
);
const TOKEN_ENTRY = /--([a-z0-9-]+):\s*(#[0-9a-f]{6});/gi;
const DARK_BLOCK = /:root\s*\{([^}]*)\}/;
const LIGHT_BLOCK = /:root\[data-theme="light"\]\s*\{([^}]*)\}/;

function tokensIn(block: RegExp): Map<string, string> {
  const body = block.exec(tokensCss)?.[1] ?? "";
  return new Map([...body.matchAll(TOKEN_ENTRY)].map((e) => [e[1], e[2]]));
}

const darkTokens = tokensIn(DARK_BLOCK);
const THEMES = {
  dark: darkTokens,
  light: new Map([...darkTokens, ...tokensIn(LIGHT_BLOCK)]),
};
type ThemeName = keyof typeof THEMES;
const THEME_NAMES = Object.keys(THEMES) as ThemeName[];

const TOP = shadeOf(new Vector3(0, 1, 0));
const FRONT = shadeOf(new Vector3(0, 0, 1));
const LEFT = shadeOf(new Vector3(-1, 0, 0));
const RIGHT = shadeOf(new Vector3(1, 0, 0));
const FACES = { top: TOP, front: FRONT, left: LEFT, right: RIGHT };

/** A token of the theme, or a `#rrggbb` color that no theme changes. */
function colorOf(theme: ThemeName, nameOrColor: string): string {
  return nameOrColor.startsWith("#")
    ? nameOrColor
    : tokenOf(theme, nameOrColor);
}

function tokenOf(theme: ThemeName, name: string): string {
  const color = THEMES[theme].get(name);
  if (color === undefined) throw new Error(`No token --${name}`);
  return color;
}

function at(hour: number, minute: number): OfficeLook {
  return officeLookOf({
    time: new Date(2026, 5, 15, hour, minute),
    officeLight: "follow",
    isForcedColors: false,
  });
}

/** 12:00, 23:00, the first minutes of day and night, and each minute of 18:00 to 18:59 and 06:00 to 06:59. */
const LOOKS: OfficeLook[] = [
  at(12, 0),
  at(23, 0),
  at(7, 0),
  at(19, 0),
  ...Array.from({ length: 60 }, (_, minute) => at(18, minute)),
  ...Array.from({ length: 60 }, (_, minute) => at(6, minute)),
];

/*
 * What can lie directly behind an item in a look (Behind, 0092/Terms), by
 * the surfaces that the item reaches:
 * - ground: the top face of the floor, the planks, the rug, the carpet, and
 *   the shadow, which are the horizontal surfaces under the desks;
 * - wall: the front face of the back wall, which is the face that the
 *   camera sees. Its end faces, the window panes, the frames, and the desk
 *   faces are thin or small parts that a mark of 2 px crosses for a few px
 *   or lies near, and are not in the set.
 */
const GROUND_TONES = [
  "iso-floor",
  "iso-plank",
  "iso-rug",
  "iso-carpet",
  "iso-shadow",
];

/**
 * While the lamps are lit, every surface can also lie under the brightest
 * light pool (0092/FR-010), which only brightens it. The panes are not in the
 * set: the signs of the plates and the desks lie below the window strip.
 */
function behindOf(theme: ThemeName, look: OfficeLook): string[] {
  const share = lightShareOf(look.step);
  const surfaces = [
    ...GROUND_TONES.map((tone) => litColorOf(tokenOf(theme, tone), TOP, share)),
    litColorOf(tokenOf(theme, "iso-wall"), FRONT, share),
  ];
  if (!look.areLampsLit) return surfaces;
  const glow = tokenOf(theme, "iso-lamp-glow");
  return [
    ...surfaces,
    ...surfaces.map((hex) => pooledColorOf(hex, glow, poolShareOf(look.step))),
  ];
}

interface Item {
  name: string;
  ink: string;
  minimum: number;
}

/** The items that lie on the scene itself (D6): the ink of each is one token per theme. */
const ITEMS_ON_SCENE: Item[] = [
  { name: "Needs you ring and badge", ink: "acc-ring", minimum: PART_MINIMUM },
  { name: "focus mark", ink: "foc", minimum: PART_MINIMUM },
];

/** The text on a surface of its own, which no look changes. */
const ITEMS_ON_OWN_SURFACE = [
  // The sleep sign may lie over a window, so it carries its own dark rim.
  {
    name: "sleep sign",
    ink: "#ffffff",
    surface: SLEEP_HALO_INK,
    minimum: PART_MINIMUM,
  },
  { name: "plate text", ink: "fg", surface: "plate", minimum: TEXT_MINIMUM },
  {
    name: "selected plate text",
    ink: "pri-ink",
    surface: "pri",
    minimum: TEXT_MINIMUM,
  },
  {
    name: "floor sign text",
    ink: "fg",
    surface: "sign",
    minimum: TEXT_MINIMUM,
  },
  {
    name: "floor note text",
    ink: "mut",
    surface: "sign",
    minimum: TEXT_MINIMUM,
  },
  {
    name: "Needs you badge icon",
    ink: "acc-ink",
    surface: "acc-ring",
    minimum: PART_MINIMUM,
  },
  // The caption of a floor stands below its slab, on the view background.
  { name: "floor caption", ink: "mut", surface: "bg", minimum: TEXT_MINIMUM },
  {
    name: "floor caption count",
    ink: "fg",
    surface: "bg",
    minimum: TEXT_MINIMUM,
  },
];

function luminanceOf(hex: string): number {
  return relativeLuminance(hex);
}

describe("the look keeps its contrast (0092/FR-005, US2)", () => {
  test("covers 124 looks", () => {
    expect(LOOKS).toHaveLength(LOOK_COUNT);
  });

  for (const theme of THEME_NAMES) {
    test(`items on the scene hold their contrast in every look, ${theme} theme`, () => {
      for (const { name, ink, minimum } of ITEMS_ON_SCENE) {
        const color = tokenOf(theme, ink);
        const lowest = Math.min(
          ...LOOKS.flatMap((look) =>
            behindOf(theme, look).map((back) => contrastRatio(color, back)),
          ),
        );
        expect(
          lowest,
          `${name}, ${theme}: ${lowest.toFixed(2)}`,
        ).toBeGreaterThanOrEqual(minimum);
      }
    });

    test(`items on a surface of their own hold their contrast, ${theme} theme`, () => {
      for (const { name, ink, surface, minimum } of ITEMS_ON_OWN_SURFACE) {
        const ratio = contrastRatio(
          colorOf(theme, ink),
          colorOf(theme, surface),
        );
        expect(
          ratio,
          `${name}, ${theme}: ${ratio.toFixed(2)}`,
        ).toBeGreaterThanOrEqual(minimum);
      }
    });
  }
});

describe("the cloud of the day sky (0092/FR-009, SC-007)", () => {
  test.each(THEME_NAMES)("can be made out in the %s theme", (theme) => {
    const cloud = tokenOf(theme, "iso-sky-cloud");
    const sky = tokenOf(theme, "iso-sky-day");
    expect(contrastRatio(cloud, sky)).toBeGreaterThanOrEqual(
      MIN_DAY_CLOUD_CONTRAST,
    );
  });
});

describe("the sky stays quiet at every step (0092/FR-009, A6)", () => {
  test.each(THEME_NAMES)("its cloud and its stars, %s theme", (theme) => {
    const colors: SkyColors = {
      "sky-day": tokenOf(theme, "iso-sky-day"),
      "sky-night": tokenOf(theme, "iso-sky-night"),
      "sky-cloud": tokenOf(theme, "iso-sky-cloud"),
    };
    for (let step = 0; step <= NIGHT_STEP; step += 1) {
      const sky = skyColorAt(step, colors);
      expect(
        contrastRatio(cloudColorAt(step, colors), sky),
        `cloud, step ${step}`,
      ).toBeLessThan(QUIET_CLOUD_RATIO);
      expect(
        contrastRatio(starColorAt(step, colors), sky),
        `star, step ${step}`,
      ).toBeLessThan(QUIET_STAR_RATIO);
    }
  });
});

describe("the night look (0092/FR-002, SC-002)", () => {
  for (const theme of THEME_NAMES) {
    test(`shows the back wall and the floor at most 60 percent of the day luminance, ${theme} theme`, () => {
      const wall = tokenOf(theme, "iso-wall");
      for (const [base, shade] of [
        [wall, FRONT],
        [tokenOf(theme, "iso-floor"), TOP],
      ] as const) {
        const night = luminanceOf(
          litColorOf(base, shade, lightShareOf(NIGHT_STEP)),
        );
        const day = luminanceOf(litColorOf(base, shade, 1));
        expect(night / day).toBeLessThanOrEqual(MAX_NIGHT_LUMINANCE_SHARE);
      }
    });

    test(`keeps each mascot at least the ratio of the back wall, ${theme} theme`, () => {
      const wallColor = tokenOf(theme, "iso-wall");
      const wallRatio =
        luminanceOf(litColorOf(wallColor, FRONT, NIGHT_LIGHT_SHARE)) /
        luminanceOf(litColorOf(wallColor, FRONT, 1));
      for (const { body, feature } of Object.values(MASCOT_COLORS)) {
        for (const color of [body, feature]) {
          const ratio =
            luminanceOf(litColorOf(color, FRONT, NIGHT_LIGHT_SHARE)) /
            luminanceOf(litColorOf(color, FRONT, 1));
          expect(ratio).toBeGreaterThanOrEqual(wallRatio - RATIO_ROUNDING);
        }
      }
    });

    test(`shows the top, the front, and the side of a desk in 3 shades, ${theme} theme`, () => {
      const desk = tokenOf(theme, "desk-t");
      const shown = [TOP, FRONT, LEFT].map((shade) =>
        litColorOf(desk, shade, lightShareOf(NIGHT_STEP)),
      );
      expect(new Set(shown).size).toBe(3);
    });

    test(`shows the lamp shades brighter than by day, each face in its own shade, ${theme} theme`, () => {
      const glow = {
        color: tokenOf(theme, "iso-lamp-glow"),
        intensity: LAMP_GLOW_INTENSITY,
      };
      for (const shade of [DECOR_COLORS.paper, tokenOf(theme, "lap-k")]) {
        const night = Object.values(FACES).map((face) =>
          litColorOf(shade, face, lightShareOf(NIGHT_STEP), glow),
        );
        const day = Object.values(FACES).map((face) =>
          litColorOf(shade, face, 1),
        );
        night.forEach((color, index) =>
          expect(luminanceOf(color)).toBeGreaterThan(luminanceOf(day[index])),
        );
        expect(new Set(night).size).toBe(night.length);
      }
    });
  }
});

describe("the dimming of the floor (0092/D2)", () => {
  for (const theme of THEME_NAMES) {
    test(`gets darker from the first step to the last, ${theme} theme`, () => {
      const floors = Array.from({ length: NIGHT_STEP + 1 }, (_, step) =>
        luminanceOf(floorAtStep(tokenOf(theme, "iso-floor"), step)),
      );
      floors.slice(1).forEach((value, index) => {
        expect(value).toBeLessThanOrEqual(floors[index]);
      });
    });
  }
});
