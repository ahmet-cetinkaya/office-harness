// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  cardsIn,
  dropStatus,
  isBoardEmpty,
  moveTargets,
  neighbourStatus,
  placeOf,
  placeText,
  readCard,
  readCardDetails,
  readCards,
  type Card,
} from "./board";

function card(overrides: Partial<Card> = {}): Card {
  return {
    id: "c1",
    title: "Fix it",
    status: "todo",
    seq: 1,
    version: 1,
    ...overrides,
  };
}

describe("board reading", () => {
  test("a card is read field by field and a malformed one is null", () => {
    expect(readCard({ ...card(), extra: 1 })).toEqual(card());
    expect(readCard({ ...card(), status: "later" })).toBeNull();
    expect(readCard({ id: "c1" })).toBeNull();
    expect(readCard(null)).toBeNull();
  });

  test("details need the note, and the list drops malformed entries", () => {
    expect(readCardDetails({ ...card(), note: "n" })?.note).toBe("n");
    expect(readCardDetails(card())).toBeNull();
    expect(readCards({ cards: [card(), { id: 3 }] })).toEqual([card()]);
    expect(readCards({})).toEqual([]);
  });
});

describe("board order and place", () => {
  const cards = [
    card({ id: "a", seq: 5 }),
    card({ id: "b", seq: 2, status: "doing" }),
    card({ id: "c", seq: 3 }),
    card({ id: "d", seq: 9 }),
  ];

  test("a column lists its cards by seq", () => {
    expect(cardsIn(cards, "todo").map((item) => item.id)).toEqual([
      "c",
      "a",
      "d",
    ]);
  });

  test("the place is the rank by seq inside the column", () => {
    expect(placeOf(cards, cards[0])).toEqual({ place: 2, total: 3 });
    expect(placeText(cards, cards[1])).toBe("Doing, 1 of 1");
  });
});

describe("board moves", () => {
  test("a neighbour is null past the first and the last column", () => {
    expect(neighbourStatus("todo", -1)).toBeNull();
    expect(neighbourStatus("todo", 1)).toBe("doing");
    expect(neighbourStatus("done", 1)).toBeNull();
  });

  test("a drop on the own column sends nothing", () => {
    expect(dropStatus(card(), "todo")).toBeNull();
    expect(dropStatus(card(), "done")).toBe("done");
  });

  test("the Actions list offers every other column", () => {
    expect(moveTargets(card({ status: "doing" })).map((c) => c.status)).toEqual(
      ["todo", "blocked", "done"],
    );
  });
});

describe("empty board", () => {
  test("the board is empty only when it is loaded and has no cards", () => {
    expect(isBoardEmpty([], true)).toBe(true);
    expect(isBoardEmpty([], false)).toBe(false);
    expect(isBoardEmpty([card()], true)).toBe(false);
  });
});
