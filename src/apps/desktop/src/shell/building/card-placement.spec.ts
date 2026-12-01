// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { placeCard } from "./card-placement";

const VIEW = { left: 0, top: 0, right: 360, bottom: 800 };
const CARD_HEIGHT = 150;
const VIEWPORT_HEIGHT = 800;

function deskAt(left: number, top = 100) {
  return { left, top, right: left + 129, bottom: top + 120 };
}

function place(desk: ReturnType<typeof deskAt>, view = VIEW) {
  return placeCard({
    desk,
    view,
    cardHeight: CARD_HEIGHT,
    viewportHeight: VIEWPORT_HEIGHT,
  });
}

describe("placeCard", () => {
  test("a desk with room keeps the card on its left edge below it", () => {
    expect(place(deskAt(10))).toEqual({
      width: 256,
      offsetX: 0,
      isAbove: false,
    });
  });

  test("a desk at the right edge moves the card left to stay inside the view", () => {
    const placement = place(deskAt(230));
    expect(placement.offsetX).toBe(360 - 256 - 230);
    expect(230 + placement.offsetX + placement.width).toBe(360);
  });

  test("a view narrower than the card narrows the card to the view", () => {
    const narrow = { left: 20, top: 0, right: 220, bottom: 800 };
    const placement = place(deskAt(100), narrow);
    expect(placement.width).toBe(200);
    expect(100 + placement.offsetX).toBe(20);
  });

  test("a desk at the bottom of the viewport puts the card above it", () => {
    expect(place(deskAt(10, 700)).isAbove).toBe(true);
  });

  test("a card that fits neither way stays below", () => {
    const tall = placeCard({
      desk: deskAt(10, 60),
      view: VIEW,
      cardHeight: 900,
      viewportHeight: VIEWPORT_HEIGHT,
    });
    expect(tall.isAbove).toBe(false);
  });
});
