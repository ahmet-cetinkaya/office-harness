// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  deskGoneAnnouncement,
  deskKey,
  tabStopDesk,
  type FloorRows,
} from "./desk-focus";

const ids = (from: number, to: number): string[] =>
  Array.from({ length: to - from + 1 }, (_, i) => `a${from + i}`);

// 30 agents on 4 floors: the CEO, two teams with a lead and member rows of
// uneven length, and a No team floor with rows of 5, 5, and 1.
const FLOORS: FloorRows[] = [
  [["a1"]],
  [["a2"], ids(3, 6), ids(7, 9)],
  [["a10"], ids(11, 14), ids(15, 18), ["a19"]],
  [ids(20, 24), ids(25, 29), ["a30"]],
];

function focusAfter(agentId: string, key: string): string | undefined {
  const result = deskKey(FLOORS, agentId, key);
  return result?.action === "focus" ? result.agentId : undefined;
}

test("the fixture holds 30 agents", () => {
  expect(FLOORS.flat(2)).toHaveLength(30);
});

describe("Left and Right follow the reading order on the floor", () => {
  test("Right goes from the lead to the first member and on through the rows", () => {
    expect(focusAfter("a2", "ArrowRight")).toBe("a3");
    expect(focusAfter("a6", "ArrowRight")).toBe("a7");
  });
  test("Left goes back, from the first member to the lead", () => {
    expect(focusAfter("a3", "ArrowLeft")).toBe("a2");
    expect(focusAfter("a7", "ArrowLeft")).toBe("a6");
  });
  test("the first and last desk of a floor keep focus", () => {
    expect(focusAfter("a2", "ArrowLeft")).toBe("a2");
    expect(focusAfter("a9", "ArrowRight")).toBe("a9");
    expect(focusAfter("a1", "ArrowRight")).toBe("a1");
  });
});

describe("Up and Down", () => {
  test("keep the column inside a floor", () => {
    expect(focusAfter("a5", "ArrowDown")).toBe("a9");
    expect(focusAfter("a4", "ArrowDown")).toBe("a8");
    expect(focusAfter("a8", "ArrowUp")).toBe("a4");
  });
  test("take the last desk of a shorter row", () => {
    expect(focusAfter("a6", "ArrowDown")).toBe("a9");
    expect(focusAfter("a18", "ArrowDown")).toBe("a19");
  });
  test("pass through the lead office", () => {
    expect(focusAfter("a2", "ArrowDown")).toBe("a3");
    expect(focusAfter("a5", "ArrowUp")).toBe("a2");
  });
  test("go from the edge of a floor to the nearest desk of the next floor", () => {
    expect(focusAfter("a9", "ArrowDown")).toBe("a10");
    expect(focusAfter("a19", "ArrowUp")).toBe("a15");
    expect(focusAfter("a2", "ArrowUp")).toBe("a1");
    expect(focusAfter("a1", "ArrowDown")).toBe("a2");
    expect(focusAfter("a19", "ArrowDown")).toBe("a20");
    expect(focusAfter("a20", "ArrowUp")).toBe("a19");
  });
  test("the top and bottom edge of the building keep focus", () => {
    expect(focusAfter("a1", "ArrowUp")).toBe("a1");
    expect(focusAfter("a30", "ArrowDown")).toBe("a30");
  });
});

describe("Home, End, Page Up, and Page Down", () => {
  test("Home and End go to the first and last desk of the floor", () => {
    expect(focusAfter("a5", "Home")).toBe("a2");
    expect(focusAfter("a5", "End")).toBe("a9");
    expect(focusAfter("a27", "End")).toBe("a30");
  });
  test("Page Up and Page Down go to the first desk of the floor above and below", () => {
    expect(focusAfter("a12", "PageUp")).toBe("a2");
    expect(focusAfter("a12", "PageDown")).toBe("a20");
    expect(focusAfter("a2", "PageUp")).toBe("a1");
  });
  test("the first and last floor keep focus", () => {
    expect(focusAfter("a1", "PageUp")).toBe("a1");
    expect(focusAfter("a28", "PageDown")).toBe("a28");
  });
});

describe("Enter, Space, and other keys", () => {
  test("Enter opens and Space selects the agent, focus stays on the desk", () => {
    expect(deskKey(FLOORS, "a12", "Enter")).toEqual({
      action: "open",
      agentId: "a12",
    });
    expect(deskKey(FLOORS, "a12", " ")).toEqual({
      action: "select",
      agentId: "a12",
    });
  });
  test("the Menu key and Shift+F10 open the desk's menu (0075/D8)", () => {
    const menu = { action: "menu" as const, agentId: "a12" };
    expect(deskKey(FLOORS, "a12", "ContextMenu")).toEqual(menu);
    expect(deskKey(FLOORS, "a12", "F10", true)).toEqual(menu);
  });
  test("F10 without Shift gives null", () => {
    expect(deskKey(FLOORS, "a12", "F10")).toBeNull();
  });
  test("a key that the building does not handle gives null", () => {
    expect(deskKey(FLOORS, "a12", "x")).toBeNull();
    expect(deskKey(FLOORS, "a12", "Tab")).toBeNull();
  });
  test("a desk that is not shown gives null", () => {
    expect(deskKey(FLOORS, "gone", "ArrowRight")).toBeNull();
  });
});

describe("the tab stop", () => {
  test("is the selected agent's desk when it shows", () => {
    expect(tabStopDesk(FLOORS, "a12")).toBe("a12");
  });
  test("is the first desk in reading order otherwise", () => {
    expect(tabStopDesk(FLOORS, null)).toBe("a1");
    expect(tabStopDesk(FLOORS, "gone")).toBe("a1");
  });
  test("is null when no desk shows", () => {
    expect(tabStopDesk([], null)).toBeNull();
  });
});

describe("the announcement of a gone desk", () => {
  test("names the agent and the desk that took the focus", () => {
    expect(deskGoneAnnouncement("Ada", "Bo")).toBe(
      "Ada is gone. Focus moved to Bo.",
    );
  });
  test("names the heading when no desk is left", () => {
    expect(deskGoneAnnouncement("Ada", null)).toBe(
      "Ada is gone. Focus moved to the Office heading.",
    );
  });
});
