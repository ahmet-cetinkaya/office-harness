// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { parseDiff } from "./file-view";
import { keyedLines } from "./live-load";
import {
  addHunk,
  allowsLineSelection,
  applyLineKey,
  dragTo,
  fileRows,
  isAddReferenceKey,
  keepSelectionInRows,
  pressRow,
  referencesOf,
  selectionText,
  type LineCursorState,
} from "./line-selection";

const NO_SELECTION: LineCursorState = { cursor: null, selection: null };

const MIXED_DIFF = [
  "@@ -1,4 +1,4 @@",
  " keep",
  "-old one",
  "-old two",
  "+new one",
  "+new two",
  " tail",
  "\\ No newline at end of file",
  "@@ -20,2 +20,3 @@",
  " other",
  "+added",
  " end",
].join("\n");

function diffRows(text: string) {
  return keyedLines(parseDiff(text));
}

describe("referencesOf", () => {
  test("a range in a file gives one new-side reference", () => {
    const rows = fileRows(["a", "b", "c", "d"]);
    expect(referencesOf(rows, { anchor: 1, focus: 3 })).toEqual([
      { side: "new", firstLine: 2, lastLine: 4 },
    ]);
  });

  test("a selection read upward gives the same range", () => {
    const rows = fileRows(["a", "b", "c"]);
    expect(referencesOf(rows, { anchor: 2, focus: 0 })).toEqual([
      { side: "new", firstLine: 1, lastLine: 3 },
    ]);
  });

  test("a mixed hunk selection gives a new side and an old side (US3/S2)", () => {
    const rows = diffRows(MIXED_DIFF);
    expect(referencesOf(rows, { anchor: 2, focus: 5 })).toEqual([
      { side: "new", firstLine: 2, lastLine: 3 },
      { side: "old", firstLine: 2, lastLine: 3 },
    ]);
  });

  test("context lines count on the new side", () => {
    const rows = diffRows(MIXED_DIFF);
    expect(referencesOf(rows, { anchor: 1, focus: 2 })).toEqual([
      { side: "new", firstLine: 1, lastLine: 1 },
      { side: "old", firstLine: 2, lastLine: 2 },
    ]);
  });

  test("a removed-only selection gives the old side alone", () => {
    const rows = diffRows(MIXED_DIFF);
    expect(referencesOf(rows, { anchor: 2, focus: 3 })).toEqual([
      { side: "old", firstLine: 2, lastLine: 3 },
    ]);
  });

  test("the no-newline row carries no number and is skipped", () => {
    const rows = diffRows(MIXED_DIFF);
    expect(referencesOf(rows, { anchor: 6, focus: 7 })).toEqual([
      { side: "new", firstLine: 4, lastLine: 4 },
    ]);
    expect(rows[7].line.kind).toBe("note");
    expect(rows[7].line.newNumber).toBeNull();
    expect(rows[7].line.oldNumber).toBeNull();
  });

  test("the hunk header carries no number", () => {
    const rows = diffRows(MIXED_DIFF);
    expect(rows[0].line.kind).toBe("hunk");
    expect(referencesOf(rows, { anchor: 0, focus: 0 })).toEqual([]);
  });
});

describe("addHunk", () => {
  test("an add-only hunk gives its new side", () => {
    const rows = diffRows("@@ -0,0 +1,2 @@\n+one\n+two");
    expect(addHunk(rows, 0)).toEqual([
      { side: "new", firstLine: 1, lastLine: 2 },
    ]);
  });

  test("a remove-only hunk gives its old side", () => {
    const rows = diffRows("@@ -3,2 +2,0 @@\n-one\n-two");
    expect(addHunk(rows, 0)).toEqual([
      { side: "old", firstLine: 3, lastLine: 4 },
    ]);
  });

  test("a mixed hunk gives its new side", () => {
    const rows = diffRows(MIXED_DIFF);
    expect(addHunk(rows, 0)).toEqual([
      { side: "new", firstLine: 1, lastLine: 4 },
    ]);
  });

  test("a second hunk stops at its own edge", () => {
    const rows = diffRows(MIXED_DIFF);
    expect(addHunk(rows, 8)).toEqual([
      { side: "new", firstLine: 20, lastLine: 22 },
    ]);
  });
});

describe("pointer", () => {
  test("a press selects one line and a drag extends it", () => {
    const rows = fileRows(["a", "b", "c", "d"]);
    const pressed = pressRow(rows, NO_SELECTION, 1, false);
    expect(pressed.selection).toEqual({ anchor: 1, focus: 1 });
    expect(dragTo(rows, pressed, 3).selection).toEqual({ anchor: 1, focus: 3 });
  });

  test("Shift and click extend from the cursor when no selection exists", () => {
    const rows = fileRows(["a", "b", "c", "d"]);
    const placed = { cursor: 0, selection: null };
    expect(pressRow(rows, placed, 2, true).selection).toEqual({
      anchor: 0,
      focus: 2,
    });
  });

  test("Shift and click keep the anchor of a selection", () => {
    const rows = fileRows(["a", "b", "c", "d"]);
    const held = { cursor: 2, selection: { anchor: 1, focus: 2 } };
    expect(pressRow(rows, held, 3, true).selection).toEqual({
      anchor: 1,
      focus: 3,
    });
  });

  test("a drag stops at the hunk edge", () => {
    const rows = diffRows(MIXED_DIFF);
    const pressed = pressRow(rows, NO_SELECTION, 5, false);
    expect(dragTo(rows, pressed, 10).selection).toEqual({
      anchor: 5,
      focus: 6,
    });
    expect(dragTo(rows, pressed, 0).selection).toEqual({ anchor: 5, focus: 1 });
  });

  test("a press on a hunk header or a note selects nothing", () => {
    const rows = diffRows(MIXED_DIFF);
    expect(pressRow(rows, NO_SELECTION, 0, false)).toBe(NO_SELECTION);
    expect(pressRow(rows, NO_SELECTION, 7, false)).toBe(NO_SELECTION);
  });
});

describe("keyboard", () => {
  const rows = diffRows(MIXED_DIFF);

  test("Down from nothing lands on the first numbered line", () => {
    expect(applyLineKey(rows, NO_SELECTION, "ArrowDown", false)).toEqual({
      cursor: 1,
      selection: null,
    });
  });

  test("Up and Down skip the hunk header and the note", () => {
    const atEnd = { cursor: 6, selection: null };
    expect(applyLineKey(rows, atEnd, "ArrowDown", false)?.cursor).toBe(9);
    const atStart = { cursor: 9, selection: null };
    expect(applyLineKey(rows, atStart, "ArrowUp", false)?.cursor).toBe(6);
  });

  test("the cursor stays at the first and last line", () => {
    const first = { cursor: 1, selection: null };
    expect(applyLineKey(rows, first, "ArrowUp", false)?.cursor).toBe(1);
    const last = { cursor: 11, selection: null };
    expect(applyLineKey(rows, last, "ArrowDown", false)?.cursor).toBe(11);
  });

  test("Shift with Down extends from the cursor", () => {
    const start = { cursor: 2, selection: null };
    const once = applyLineKey(rows, start, "ArrowDown", true);
    expect(once).toEqual({ cursor: 3, selection: { anchor: 2, focus: 3 } });
    const twice = applyLineKey(rows, once!, "ArrowDown", true);
    expect(twice?.selection).toEqual({ anchor: 2, focus: 4 });
  });

  test("Shift with Down stops at the hunk edge", () => {
    const atEdge = { cursor: 6, selection: { anchor: 5, focus: 6 } };
    expect(applyLineKey(rows, atEdge, "ArrowDown", true)).toEqual(atEdge);
  });

  test("Down without Shift ends the selection and moves the cursor", () => {
    const held = { cursor: 3, selection: { anchor: 2, focus: 3 } };
    expect(applyLineKey(rows, held, "ArrowDown", false)).toEqual({
      cursor: 4,
      selection: null,
    });
  });

  test("Space selects the cursor line and Escape clears the selection", () => {
    const placed = { cursor: 3, selection: null };
    const selected = applyLineKey(rows, placed, " ", false);
    expect(selected?.selection).toEqual({ anchor: 3, focus: 3 });
    expect(applyLineKey(rows, selected!, "Escape", false)).toEqual({
      cursor: 3,
      selection: null,
    });
  });

  test("another key is not handled", () => {
    expect(applyLineKey(rows, NO_SELECTION, "a", false)).toBeNull();
  });

  test("a table without a numbered line takes no key", () => {
    expect(applyLineKey([], NO_SELECTION, "ArrowDown", false)).toBeNull();
  });
});

describe("keepSelectionInRows", () => {
  test("drops a selection that a shorter file no longer holds", () => {
    const held = { cursor: 3, selection: { anchor: 2, focus: 3 } };
    expect(keepSelectionInRows(fileRows(["a", "b"]), held)).toEqual(
      NO_SELECTION,
    );
    expect(keepSelectionInRows(fileRows(["a", "b", "c", "d"]), held)).toBe(
      held,
    );
  });
});

describe("selectionText", () => {
  test("names one range of a file", () => {
    const rows = fileRows(["a", "b", "c"]);
    expect(selectionText(rows, { anchor: 0, focus: 2 })).toBe(
      "Lines 1 to 3 selected",
    );
  });

  test("names one line", () => {
    const rows = fileRows(["a", "b", "c"]);
    expect(selectionText(rows, { anchor: 1, focus: 1 })).toBe(
      "Line 2 selected",
    );
  });

  test("names both sides of a mixed selection", () => {
    const rows = diffRows(MIXED_DIFF);
    expect(selectionText(rows, { anchor: 2, focus: 5 })).toBe(
      "New lines 2 to 3 and old lines 2 to 3 selected",
    );
  });
});

describe("allowsLineSelection", () => {
  test("allows a ready text file with lines", () => {
    expect(
      allowsLineSelection({ phase: "ready", state: "text", hasLines: true }),
    ).toBe(true);
    expect(
      allowsLineSelection({ phase: "ready", state: "diff", hasLines: true }),
    ).toBe(true);
  });

  test.each([
    ["too_large", "ready", true],
    ["binary", "ready", true],
    ["secret", "ready", true],
    ["none", "ready", false],
    ["text", "ready", false],
    ["text", "failed", true],
    ["text", "loading", true],
  ] as const)(
    "refuses the state %s in phase %s (lines: %s)",
    (state, phase, hasLines) => {
      expect(allowsLineSelection({ phase, state, hasLines })).toBe(false);
    },
  );
});

describe("isAddReferenceKey", () => {
  const press = { key: "R", ctrlKey: true, metaKey: false, shiftKey: true };

  test("Ctrl+Shift+R adds off macOS", () => {
    expect(isAddReferenceKey(press, false, false)).toBe(true);
  });

  test("Cmd+Shift+R adds on macOS and Ctrl+Shift+R does not", () => {
    const command = { ...press, ctrlKey: false, metaKey: true };
    expect(isAddReferenceKey(command, true, false)).toBe(true);
    expect(isAddReferenceKey(press, true, false)).toBe(false);
  });

  test("does nothing while an app shortcut owns the keys", () => {
    expect(isAddReferenceKey(press, false, true)).toBe(false);
  });

  test("needs Shift", () => {
    expect(isAddReferenceKey({ ...press, shiftKey: false }, false, false)).toBe(
      false,
    );
  });
});
