// SPDX-License-Identifier: AGPL-3.0-or-later

import { isGroupKind, type OrganizationRow } from "./organization-tree";

type KeyRow = Pick<
  OrganizationRow,
  "key" | "kind" | "id" | "parentKey" | "hasRows" | "isExpanded"
>;

/** What one key press on a tree row does (FR-003, FR-008). */
export type TreeKeyAction =
  | { kind: "focus"; key: string }
  | { kind: "expand"; key: string }
  | { kind: "collapse"; key: string }
  /** Enter on an agent row opens it (0031/FR-004). */
  | { kind: "open"; agentId: string }
  /** Space on an agent, project, or team row makes it the selected item; on the Archived group it toggles it as Enter does. */
  | { kind: "select"; row: KeyRow }
  | { kind: "typeahead"; text: string }
  /** F2 on a project, team, or agent row starts its inline rename (FR-005). */
  | { kind: "rename"; row: KeyRow }
  /** Delete asks the remove question of the row (FR-008). */
  | { kind: "remove"; row: KeyRow }
  /** Shift+F10 or the Menu key opens the row action menu (FR-007). */
  | { kind: "menu"; row: KeyRow }
  | { kind: "none" };

export interface KeyPress {
  key: string;
  shiftKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
}

const NONE: TreeKeyAction = { kind: "none" };

/** The action of a key press on the row at `index` of the shown rows. */
export function treeKeyAction(
  press: KeyPress,
  rows: readonly KeyRow[],
  index: number,
): TreeKeyAction {
  const row = rows[index];
  if (row === undefined) return NONE;
  const focusAt = (at: number): TreeKeyAction => {
    const target = rows[at];
    return target === undefined ? NONE : { kind: "focus", key: target.key };
  };
  switch (press.key) {
    case "ArrowDown":
      return focusAt(index + 1);
    case "ArrowUp":
      return focusAt(index - 1);
    case "Home":
      return focusAt(0);
    case "End":
      return focusAt(rows.length - 1);
    case "ArrowRight":
      if (!row.hasRows) return NONE;
      return row.isExpanded ? focusAt(index + 1) : expand(row);
    case "ArrowLeft":
      if (row.hasRows && row.isExpanded) return collapse(row);
      return row.parentKey === null
        ? NONE
        : { kind: "focus", key: row.parentKey };
    case "Escape":
      return row.hasRows && row.isExpanded ? collapse(row) : NONE;
    case "Enter":
      return enterAction(row);
    case " ":
      if (row.kind === "archived") return enterAction(row);
      return isGroup(row) ? NONE : { kind: "select", row };
    case "F2":
      return isGroup(row) ? NONE : { kind: "rename", row };
    case "Delete":
      return isGroup(row) ? NONE : { kind: "remove", row };
    case "ContextMenu":
      return isGroup(row) ? NONE : { kind: "menu", row };
    case "F10":
      return press.shiftKey && !isGroup(row) ? { kind: "menu", row } : NONE;
    default:
      return isTypeahead(press) ? { kind: "typeahead", text: press.key } : NONE;
  }
}

/** A No project, No team, or Archived group: it has no menu and no selection. */
function isGroup(row: KeyRow): boolean {
  return isGroupKind(row.kind);
}

function enterAction(row: KeyRow): TreeKeyAction {
  if (row.kind === "agent" && row.id !== null) {
    return { kind: "open", agentId: row.id };
  }
  if (!row.hasRows) return NONE;
  return row.isExpanded ? collapse(row) : expand(row);
}

function expand(row: KeyRow): TreeKeyAction {
  return { kind: "expand", key: row.key };
}

function collapse(row: KeyRow): TreeKeyAction {
  return { kind: "collapse", key: row.key };
}

/** One printable character with no command modifier. */
function isTypeahead(press: KeyPress): boolean {
  return (
    [...press.key].length === 1 &&
    press.key !== " " &&
    !press.ctrlKey &&
    !press.metaKey &&
    !press.altKey
  );
}
