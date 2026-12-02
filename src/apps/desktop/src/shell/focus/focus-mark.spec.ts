// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Glob } from "bun";

const SOURCE_ROOT = join(import.meta.dir, "../..");
const MINIMUM_WIDTH_PX = 2;
const FOCUS_RULE = /:focus-visible\s*\{([^}]*)\}/g;

const appCss = readFileSync(join(SOURCE_ROOT, "styles/app.css"), "utf8");

test("one :focus-visible rule draws a mark of at least 2 px in the focus token", () => {
  const rules = [...appCss.matchAll(FOCUS_RULE)];
  expect(rules).toHaveLength(1);
  const outline = /outline:\s*(\d+)px solid var\(--foc\)/.exec(rules[0][1]);
  expect(Number(outline?.[1])).toBeGreaterThanOrEqual(MINIMUM_WIDTH_PX);
});

test("no component draws a focus mark of its own", () => {
  const sources = new Glob("**/*.{svelte,ts}").scanSync(SOURCE_ROOT);
  const own = [...sources].filter((path) =>
    /focus(-visible)?:(-?outline|ring)/.test(
      readFileSync(join(SOURCE_ROOT, path), "utf8"),
    ),
  );
  expect(own).toEqual([]);
});
