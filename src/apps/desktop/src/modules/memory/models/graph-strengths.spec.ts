// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "bun:test";
import { DEFAULT_STRENGTHS, readStrengths } from "./graph-strengths";

test("kept values come back as the person left them (0119/FR-014)", () => {
  const kept = { push: 2.5, pull: 0.3, distance: 1.8 };
  expect(readStrengths(JSON.stringify(kept))).toEqual(kept);
});

test("a value that cannot be read is the one of the app", () => {
  const values = '{"push":"much","pull":2,"distance":99}';
  expect(readStrengths(values)).toEqual({ ...DEFAULT_STRENGTHS, pull: 2 });
  for (const kept of [null, "", "not json", "42", "null", "[]"])
    expect(readStrengths(kept)).toEqual(DEFAULT_STRENGTHS);
});
