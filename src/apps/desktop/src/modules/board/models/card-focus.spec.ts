// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  cardAfterStep,
  cardToRefocus,
  focusAfterDelete,
  focusStepOf,
  type FocusStep,
  movedCardAfterFocus,
} from "./card-focus";

describe("card focus rule", () => {
  test("the moved card is refocused when focus is not on it", () => {
    expect(cardToRefocus("c1", null)).toBe("c1");
    expect(cardToRefocus("c1", "c2")).toBe("c1");
  });

  test("nothing is refocused when the card has focus or none was moved", () => {
    expect(cardToRefocus("c1", "c1")).toBeNull();
    expect(cardToRefocus(null, null)).toBeNull();
  });

  test("focus on another place ends the rule; focus on the card keeps it", () => {
    expect(movedCardAfterFocus("c1", "c1")).toBe("c1");
    expect(movedCardAfterFocus("c1", "c2")).toBeNull();
    expect(movedCardAfterFocus("c1", null)).toBeNull();
  });
});

describe("focus after a delete", () => {
  test("the next card, else the previous one, else the add button", () => {
    expect(focusAfterDelete(["a", "b", "c"], "b")).toEqual({
      kind: "card",
      id: "c",
    });
    expect(focusAfterDelete(["a", "b", "c"], "c")).toEqual({
      kind: "card",
      id: "b",
    });
    expect(focusAfterDelete(["a", "b", "c"], "a")).toEqual({
      kind: "card",
      id: "b",
    });
    expect(focusAfterDelete(["a"], "a")).toEqual({ kind: "add" });
    expect(focusAfterDelete([], "a")).toEqual({ kind: "add" });
    expect(focusAfterDelete(["a", "b"], "x")).toEqual({ kind: "add" });
  });
});

describe("focus step of a key", () => {
  const press = (key: string, modifiers = {}) => ({
    key,
    altKey: false,
    ctrlKey: false,
    metaKey: false,
    shiftKey: false,
    ...modifiers,
  });

  test("the six keys step, and any other key does not", () => {
    const keys = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"];
    expect(
      [...keys, "Home", "End", "a"].map((key) => focusStepOf(press(key))),
    ).toEqual(["up", "down", "left", "right", "first", "last", null]);
  });

  test("a key with a modifier is another shortcut", () => {
    for (const modifier of ["altKey", "ctrlKey", "metaKey", "shiftKey"]) {
      expect(focusStepOf(press("ArrowLeft", { [modifier]: true }))).toBeNull();
    }
  });
});

describe("card after a step", () => {
  const COLUMNS = [["a1", "a2", "a3"], [], ["c1", "c2"], ["d1"]];
  const after = (cardId: string, step: FocusStep) =>
    cardAfterStep(COLUMNS, cardId, step);

  test("up and down stay in the column and stop at its ends", () => {
    expect(after("a2", "up")).toBe("a1");
    expect(after("a2", "down")).toBe("a3");
    expect(after("a1", "up")).toBeNull();
    expect(after("a3", "down")).toBeNull();
  });

  test("home and end go to the first and the last card", () => {
    expect(after("a2", "first")).toBe("a1");
    expect(after("a2", "last")).toBe("a3");
  });

  test("left and right go to the nearest place, over an empty column", () => {
    expect(after("a1", "right")).toBe("c1");
    expect(after("a3", "right")).toBe("c2");
    expect(after("c2", "right")).toBe("d1");
    expect(after("c2", "left")).toBe("a2");
    expect(after("a1", "left")).toBeNull();
    expect(after("d1", "right")).toBeNull();
  });

  test("a card that is not on the board has no step", () => {
    expect(after("x", "down")).toBeNull();
  });
});
