// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { firstShown } from "./return-target";

interface Place {
  name: string;
  isShown: boolean;
}

const place = (name: string, isShown = true): Place => ({ name, isShown });
const shows = (candidate: Place) => candidate.isShown;

describe("the focus shortcut picks the first place that shows", () => {
  const origin = place("origin");
  const desk = place("desk");
  const heading = place("heading");

  test("the origin wins while it shows", () => {
    expect(firstShown([origin, desk, heading], shows)).toBe(origin);
  });

  test("an origin that is gone gives the desk or row", () => {
    const gone = place("origin", false);
    expect(firstShown([gone, desk, heading], shows)).toBe(desk);
  });

  test("an origin whose element was collected gives the desk or row", () => {
    expect(firstShown([undefined, desk, heading], shows)).toBe(desk);
  });

  test("no origin and no desk or row give the heading", () => {
    expect(firstShown([null, null, heading], shows)).toBe(heading);
  });

  test("a hidden desk or row is passed over", () => {
    const hidden = place("desk", false);
    expect(firstShown([null, hidden, heading], shows)).toBe(heading);
  });

  test("nothing showing gives no target", () => {
    expect(firstShown([null, undefined], shows)).toBeNull();
  });
});
