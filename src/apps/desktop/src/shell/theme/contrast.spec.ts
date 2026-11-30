// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { contrastRatio } from "./contrast";

const TEXT_MINIMUM = 4.5;
const PART_MINIMUM = 3;
const MEASURE_TOLERANCE = 0.01;

const tokensCss = readFileSync(
  join(import.meta.dir, "../../styles/tokens.css"),
  "utf8",
);

function darkTokens(): Map<string, string> {
  const rootBlock = /:root\s*\{([^}]*)\}/.exec(tokensCss)?.[1] ?? "";
  const entries = [
    ...rootBlock.matchAll(/--([a-z0-9-]+):\s*(#[0-9a-f]{6});/gi),
  ];
  return new Map(entries.map((entry) => [entry[1], entry[2]]));
}

interface Pair {
  name: string;
  front: string;
  back: string;
  minimum: number;
  /** The ratio that the design shows for this pair. */
  designRatio?: number;
}

const text = (
  name: string,
  front: string,
  back: string,
  designRatio?: number,
): Pair => ({ name, front, back, minimum: TEXT_MINIMUM, designRatio });

const part = (
  name: string,
  front: string,
  back: string,
  designRatio?: number,
): Pair => ({ name, front, back, minimum: PART_MINIMUM, designRatio });

// The 34 pairs of the design's contrast table, then the colours that the
// design does not have.
const DARK_PAIRS: Pair[] = [
  text("main text on ground", "fg", "bg", 14.76),
  text("muted text on ground", "mut", "bg", 6.55),
  text("muted text on sidebar", "mut", "s1", 6.19),
  text("main text on selected row", "fg", "s2", 12.13),
  text("muted text on selected row", "mut", "s2", 5.38),
  text("main text on card", "fg", "card", 14.23),
  text("muted text on card", "mut", "card", 6.31),
  text("accent count on sidebar", "acc", "s1", 9.43),
  text("accent count on status bar", "acc", "tb", 9.98),
  text("accent status on plate", "acc", "plate", 7.78),
  text("plate name on plate", "fg", "plate", 11.5),
  text("muted status on plate", "mut", "plate", 5.1),
  text("selected plate on primary", "pri-ink", "pri", 9.02),
  text("primary button on primary", "pri-ink", "pri", 9.02),
  text("floor label on slab", "mut", "slab", 6.86),
  text("lead office on carpet", "mut", "carpet", 5.52),
  text("sleep z on floor", "mut", "floor", 5.86),
  text("sign on sign ground", "fg", "plate", 11.5),
  text("terminal text on terminal", "term-fg", "term", 17.16),
  text("terminal dim on terminal", "term-dim", "term", 7.44),
  text("accent status on selected row", "acc", "s2", 8.2),
  text("field text on input", "fg", "input", 14.76),
  part("control border on ground", "line", "bg", 3.46),
  part("control border on card", "line", "card", 3.33),
  part("control border on sidebar", "line", "s1", 3.27),
  part("switch on primary", "pri-ink", "pri", 9.02),
  part("switch knob off on card", "mut", "card", 6.31),
  part("needs you line on card", "acc", "card", 9.62),
  part("accent ring on floor", "acc", "floor", 8.93),
  part("primary selection on floor", "pri", "floor", 7.91),
  part("focus ring on floor", "foc", "floor", 13.21),
  part("focus ring on card", "foc", "card", 14.23),
  part("focus ring on sidebar", "foc", "s1", 13.94),
  part("focus ring on selected row", "foc", "s2", 12.13),
  text("error text on error surface", "bad", "bad-bg"),
  text("error button text on error button", "bad-ink", "bad"),
  text("added line text on added surface", "ok", "ok-bg"),
];

describe("dark theme contrast", () => {
  const tokens = darkTokens();
  const colour = (token: string): string => {
    const value = tokens.get(token);
    if (!value) throw new Error(`tokens.css has no --${token}`);
    return value;
  };

  test("holds the 34 pairs of the design", () => {
    expect(DARK_PAIRS.filter((pair) => pair.designRatio)).toHaveLength(34);
  });

  for (const pair of DARK_PAIRS) {
    test(`${pair.name} reaches ${pair.minimum}:1`, () => {
      const ratio = contrastRatio(colour(pair.front), colour(pair.back));
      expect(ratio).toBeGreaterThanOrEqual(pair.minimum);
      if (pair.designRatio) {
        expect(Math.abs(ratio - pair.designRatio)).toBeLessThan(
          MEASURE_TOLERANCE + 0.005,
        );
      }
    });
  }
});
