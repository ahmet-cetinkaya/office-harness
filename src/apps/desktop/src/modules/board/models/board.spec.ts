// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  ADD_NOT_CONFIRMED_HINT,
  EDIT_NOT_CONFIRMED_HINT,
  cardsIn,
  changerText,
  conflictText,
  isBoardEmpty,
  moveTargets,
  neighbourStatus,
  placeOf,
  placeText,
  readCard,
  readCardDetails,
  readCards,
  visibleCards,
  type Card,
} from "./board";

import { card, toWire } from "./card-fixture";

describe("board reading", () => {
  test("a card is read field by field and a malformed one is null", () => {
    expect(readCard({ ...(toWire(card()) as object), extra: 1 })).toEqual(
      card(),
    );
    expect(
      readCard({ ...(toWire(card()) as object), status: "later" }),
    ).toBeNull();
    expect(readCard({ id: "c1" })).toBeNull();
    expect(readCard(null)).toBeNull();
  });

  test("a card needs its links, its changer, and its revision", () => {
    const wire = toWire(card()) as Record<string, unknown>;
    expect(readCard({ ...wire, project_id: undefined })).toBeNull();
    expect(readCard({ ...wire, revision: "1" })).toBeNull();
    expect(readCard({ ...wire, changer: { kind: "robot" } })).toBeNull();
    expect(readCard({ ...wire, changer: { kind: "agent" } })).toBeNull();
    expect(
      readCard({
        ...wire,
        project_id: "p1",
        assignee_id: "a1",
        changer: { kind: "agent", name: "Lead" },
      }),
    ).toEqual(
      card({
        projectId: "p1",
        assigneeId: "a1",
        changer: { kind: "agent", name: "Lead" },
      }),
    );
  });

  test("details need the note, and the list drops malformed entries", () => {
    expect(
      readCardDetails({ ...(toWire(card()) as object), note: "n" })?.note,
    ).toBe("n");
    expect(readCardDetails(toWire(card()))).toBeNull();
    expect(readCards({ cards: [toWire(card()), { id: 3 }] })).toEqual([card()]);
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

describe("project choice", () => {
  // 3 projects and 30 cards: 10 each, 5 of them with no project (0029/SC-007).
  const projects = ["p1", "p2", "p3"];
  const cards = Array.from({ length: 30 }, (_, index) =>
    card({
      id: `c${index}`,
      seq: index,
      status: index % 2 === 0 ? "todo" : "doing",
      projectId: index < 15 ? null : projects[index % 3],
    }),
  );

  test("a picked project shows exactly its cards and the columns add up", () => {
    for (const project of projects) {
      const shown = visibleCards(cards, project);
      expect(shown.every((item) => item.projectId === project)).toBe(true);
      expect(
        cardsIn(shown, "todo").length + cardsIn(shown, "doing").length,
      ).toBe(shown.length);
    }
  });

  test("All projects shows every card, and a card with no project shows only there", () => {
    expect(visibleCards(cards, null)).toHaveLength(30);
    const noProject = cards.filter((item) => item.projectId === null);
    for (const project of projects) {
      const ids = visibleCards(cards, project).map((item) => item.id);
      expect(noProject.some((item) => ids.includes(item.id))).toBe(false);
    }
  });

  test("the place counts only the visible cards", () => {
    const shown = visibleCards(cards, "p1");
    const last = shown[shown.length - 1];
    expect(placeText(shown, last)).toBe(
      `${last.status === "todo" ? "To do" : "Doing"}, ${cardsIn(shown, last.status).length} of ${cardsIn(shown, last.status).length}`,
    );
  });
});

describe("who changed a card", () => {
  test("the changer reads as text", () => {
    expect(changerText({ kind: "person" })).toBe("Changed by you");
    expect(changerText({ kind: "agent", name: "Lead" })).toBe(
      "Changed by Lead",
    );
    expect(changerText({ kind: "office" })).toBe("Changed by the office");
  });

  test("a conflict names the agent or the office that changed the card", () => {
    const by = (changer: Card["changer"]) => card({ changer });
    expect(
      conflictText(by({ kind: "agent", name: "Lead" }), "fallback"),
    ).toContain("Lead");
    expect(conflictText(by({ kind: "office" }), "fallback")).toContain(
      "the office",
    );
    expect(conflictText(by({ kind: "person" }), "fallback")).toBe("fallback");
    expect(conflictText(null, "fallback")).toBe("fallback");
  });
});

describe("not confirmed hints", () => {
  test("the hint of an edit does not promise that a repeated save keeps one card", () => {
    expect(ADD_NOT_CONFIRMED_HINT).toContain("a repeated save keeps one card");
    expect(EDIT_NOT_CONFIRMED_HINT).not.toContain("keeps one card");
    expect(EDIT_NOT_CONFIRMED_HINT).toContain("changed in another window");
  });
});
