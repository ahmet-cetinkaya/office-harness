// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { Vector3 } from "three";

import { contrastRatio } from "../../../shared/contrast";
import { DECOR_COLORS, NAME_BOARD_INKS } from "./art/decor-colors";
import { lightShareOf, shadeOf } from "./light";
import {
  directionOf,
  fittedName,
  nameBoardsKey,
  type NameBoard,
} from "./name-boards";
import { DAY_STEP, NIGHT_STEP } from "./office-look";
import { litColorOf } from "./office-look-colors";

const LEAST_INK_CONTRAST = 4.5;
const FONT = "Inter";

/** Every sign is 10 px wide. */
const measure = (text: string) => Array.from(text).length * 10;

function board(team: string, project: string | null, x = 0): NameBoard {
  return {
    team,
    project,
    center: { x, y: 0, z: 0 },
    size: { x: 150, y: 36, z: 0 },
  };
}

describe("fittedName (0114/FR-005)", () => {
  test("keeps a name that fits", () => {
    expect(fittedName("Payments", 80, measure)).toBe("Payments");
  });

  test("cuts a longer name with an ellipsis and no space before it", () => {
    expect(fittedName("Garden Planner", 80, measure)).toBe("Garden…");
  });

  test("keeps whole letters of any script", () => {
    expect(fittedName("🌱🌱🌱🌱", 30, measure)).toBe("🌱🌱…");
  });

  test("shows the ellipsis alone where no letter fits", () => {
    expect(fittedName("Payments", 5, measure)).toBe("…");
  });
});

describe("directionOf", () => {
  test("follows the first letter of the name", () => {
    expect(directionOf("Ödeme ve Şifre")).toBe("ltr");
    expect(directionOf("支付团队")).toBe("ltr");
    expect(directionOf("2 فريق الدفع")).toBe("rtl");
    expect(directionOf("42")).toBe("ltr");
  });
});

describe("nameBoardsKey (0114/SC-005)", () => {
  const boards = [board("Payments", "Garden Planner")];
  const key = nameBoardsKey(boards, 1, FONT);

  test("stays while a board only moves", () => {
    const moved = [board("Payments", "Garden Planner", 40)];
    expect(nameBoardsKey(moved, 1, FONT)).toBe(key);
  });

  test("changes with a name, the pixel density, and the font", () => {
    const keys = [
      key,
      nameBoardsKey([board("Design", "Garden Planner")], 1, FONT),
      nameBoardsKey([board("Payments", null)], 1, FONT),
      nameBoardsKey(boards, 2, FONT),
      nameBoardsKey(boards, 1, "serif"),
    ];
    expect(new Set(keys).size).toBe(keys.length);
  });
});

describe("the inks (0114/FR-005)", () => {
  const FRONT_SHADE = shadeOf(new Vector3(0, 0, 1));

  test.each(Object.entries(NAME_BOARD_INKS))(
    "the ink of the %s keeps 4.5:1 on the paper by day and at night",
    (_, ink) => {
      for (const step of [DAY_STEP, NIGHT_STEP]) {
        const shownAs = (color: string) =>
          litColorOf(color, FRONT_SHADE, lightShareOf(step));
        const contrast = contrastRatio(
          shownAs(ink),
          shownAs(DECOR_COLORS.paper),
        );
        expect(contrast).toBeGreaterThanOrEqual(LEAST_INK_CONTRAST);
      }
    },
  );
});
