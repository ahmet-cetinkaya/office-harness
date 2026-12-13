// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { OrganizationRow } from "./organization-tree";
import { treeKeyAction } from "./tree-keys";

type Row = Pick<
  OrganizationRow,
  "key" | "kind" | "id" | "parentKey" | "hasRows" | "isExpanded"
>;

const ROWS: Row[] = [
  {
    key: "project:p",
    kind: "project",
    id: "p",
    parentKey: null,
    hasRows: true,
    isExpanded: true,
  },
  {
    key: "team:t",
    kind: "team",
    id: "t",
    parentKey: "project:p",
    hasRows: true,
    isExpanded: false,
  },
  {
    key: "no-team:p",
    kind: "no_team",
    id: null,
    parentKey: "project:p",
    hasRows: true,
    isExpanded: true,
  },
  {
    key: "agent:a",
    kind: "agent",
    id: "a",
    parentKey: "no-team:p",
    hasRows: false,
    isExpanded: false,
  },
];

function press(key: string, modifiers: Partial<KeyboardEvent> = {}) {
  return {
    key,
    shiftKey: false,
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    ...modifiers,
  };
}

const at = (key: string, index: number) =>
  treeKeyAction(press(key), ROWS, index);

describe("organization tree keys (FR-008)", () => {
  test("moves with Up, Down, Home, and End among the shown rows", () => {
    expect(at("ArrowDown", 0)).toEqual({ kind: "focus", key: "team:t" });
    expect(at("ArrowUp", 1)).toEqual({ kind: "focus", key: "project:p" });
    expect(at("ArrowUp", 0)).toEqual({ kind: "none" });
    expect(at("ArrowDown", 3)).toEqual({ kind: "none" });
    expect(at("Home", 3)).toEqual({ kind: "focus", key: "project:p" });
    expect(at("End", 0)).toEqual({ kind: "focus", key: "agent:a" });
  });

  test("expands a collapsed row with Right, else goes to its first row", () => {
    expect(at("ArrowRight", 1)).toEqual({ kind: "expand", key: "team:t" });
    expect(at("ArrowRight", 0)).toEqual({ kind: "focus", key: "team:t" });
    expect(at("ArrowRight", 3)).toEqual({ kind: "none" });
  });

  test("collapses an expanded row with Left, else goes to its parent row", () => {
    expect(at("ArrowLeft", 0)).toEqual({ kind: "collapse", key: "project:p" });
    expect(at("ArrowLeft", 1)).toEqual({ kind: "focus", key: "project:p" });
    expect(at("ArrowLeft", 3)).toEqual({ kind: "focus", key: "no-team:p" });
  });

  test("collapses an expanded row with Escape and does nothing else", () => {
    expect(at("Escape", 2)).toEqual({ kind: "collapse", key: "no-team:p" });
    expect(at("Escape", 1)).toEqual({ kind: "none" });
  });

  test("opens an agent with Enter and expands or collapses any other row", () => {
    expect(at("Enter", 3)).toEqual({ kind: "open", agentId: "a" });
    expect(at("Enter", 1)).toEqual({ kind: "expand", key: "team:t" });
    expect(at("Enter", 2)).toEqual({ kind: "collapse", key: "no-team:p" });
  });

  test("selects an agent, team, or project with Space and not a group (FR-003)", () => {
    expect(at(" ", 3)).toEqual({ kind: "select", row: ROWS[3] });
    expect(at(" ", 0)).toEqual({ kind: "select", row: ROWS[0] });
    expect(at(" ", 2)).toEqual({ kind: "none" });
  });

  test("sends a printable character to the typeahead, but not a shortcut", () => {
    expect(at("w", 0)).toEqual({ kind: "typeahead", text: "w" });
    expect(treeKeyAction(press("w", { ctrlKey: true }), ROWS, 0)).toEqual({
      kind: "none",
    });
    expect(at("F5", 0)).toEqual({ kind: "none" });
  });

  test("starts a rename with F2 on any row but a group (FR-005)", () => {
    expect(at("F2", 0)).toEqual({ kind: "rename", row: ROWS[0] });
    expect(at("F2", 1)).toEqual({ kind: "rename", row: ROWS[1] });
    expect(at("F2", 2)).toEqual({ kind: "none" });
    expect(at("F2", 3)).toEqual({ kind: "rename", row: ROWS[3] });
  });

  test("asks the remove question with Delete on any row but a group", () => {
    expect(at("Delete", 3)).toEqual({ kind: "remove", row: ROWS[3] });
    expect(at("Delete", 1)).toEqual({ kind: "remove", row: ROWS[1] });
    expect(at("Delete", 2)).toEqual({ kind: "none" });
  });

  test("opens the row menu with Shift+F10 and the Menu key (FR-007)", () => {
    expect(at("ContextMenu", 3)).toEqual({ kind: "menu", row: ROWS[3] });
    expect(treeKeyAction(press("F10", { shiftKey: true }), ROWS, 0)).toEqual({
      kind: "menu",
      row: ROWS[0],
    });
    expect(at("F10", 0)).toEqual({ kind: "none" });
    expect(at("ContextMenu", 2)).toEqual({ kind: "none" });
  });

  test("treats the Archived group as a group: Enter and Space toggle it, and it has no menu, rename, remove, or selection (0044/FR-005)", () => {
    const archivedRows: Row[] = [
      {
        key: "archived-group",
        kind: "archived",
        id: null,
        parentKey: null,
        hasRows: true,
        isExpanded: false,
      },
    ];
    const onGroup = (key: string) => treeKeyAction(press(key), archivedRows, 0);

    expect(onGroup("Enter")).toEqual({
      kind: "expand",
      key: "archived-group",
    });
    expect(onGroup(" ")).toEqual({ kind: "expand", key: "archived-group" });
    for (const key of ["ContextMenu", "Delete", "F2"]) {
      expect(onGroup(key)).toEqual({ kind: "none" });
    }
  });
});
