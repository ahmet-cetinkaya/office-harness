// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The desks of one floor as laid out, row by row, each row from left to right.
 * The lead office is a row of its own, so Up and Down pass through it.
 */
export type FloorRows = readonly (readonly string[])[];

/** What a key does on a desk: move focus, open the agent, select it, or open its menu. */
export type DeskKeyResult =
  | { action: "focus"; agentId: string }
  | { action: "open"; agentId: string }
  | { action: "menu"; agentId: string }
  | { action: "select"; agentId: string };

/** Where a desk stands: its floor, its row on the floor, its column in the row. */
interface DeskPlace {
  floor: number;
  row: number;
  column: number;
}

function placeOf(
  floors: readonly FloorRows[],
  agentId: string,
): DeskPlace | null {
  for (const [floor, rows] of floors.entries()) {
    for (const [row, desks] of rows.entries()) {
      const column = desks.indexOf(agentId);
      if (column !== -1) return { floor, row, column };
    }
  }
  return null;
}

function firstDeskOf(rows: FloorRows): string {
  return rows[0][0];
}

function lastDeskOf(rows: FloorRows): string {
  return rows[rows.length - 1].at(-1) as string;
}

function readingOrderOf(rows: FloorRows): string[] {
  return rows.flat();
}

/** The desk in the row nearest to the column; a shorter row gives its last desk. */
function nearestDesk(row: readonly string[], column: number): string {
  return row[Math.min(column, row.length - 1)];
}

function neighbor(
  order: readonly string[],
  agentId: string,
  step: number,
): string {
  const index = order.indexOf(agentId) + step;
  return order[Math.min(Math.max(index, 0), order.length - 1)];
}

function moveVertically(
  floors: readonly FloorRows[],
  place: DeskPlace,
  step: number,
): string | null {
  const rows = floors[place.floor];
  const row = rows[place.row + step];
  if (row !== undefined) return nearestDesk(row, place.column);
  const next = floors[place.floor + step];
  if (next === undefined) return null;
  const edgeRow = step < 0 ? next[next.length - 1] : next[0];
  return nearestDesk(edgeRow, place.column);
}

function moveByFloor(
  floors: readonly FloorRows[],
  place: DeskPlace,
  step: number,
): string | null {
  const next = floors[place.floor + step];
  return next === undefined ? null : firstDeskOf(next);
}

function focusOn(agentId: string | null, current: string): DeskKeyResult {
  return { action: "focus", agentId: agentId ?? current };
}

/** The Menu key and Shift+F10 open the menu of what has focus (0075/D8). */
export function isMenuKey(key: string, shiftKey: boolean): boolean {
  return key === "ContextMenu" || (key === "F10" && shiftKey);
}

/**
 * The result of a key on the focused desk, for the roving tabindex of the
 * building (0005/FR-008). `floors` holds the floors that show, from top to
 * bottom, and no empty floor. A key that moves past the first or last desk
 * leaves focus where it is. Up and Down keep the column where the next row has
 * one, and take the last desk of a shorter row. The Menu key and Shift+F10
 * open the desk's menu (0075/D8). Returns null for a key that
 * the building does not handle, or for a desk that is not in `floors`.
 */
export function deskKey(
  floors: readonly FloorRows[],
  agentId: string,
  key: string,
  shiftKey = false,
): DeskKeyResult | null {
  const place = placeOf(floors, agentId);
  if (place === null) return null;
  const rows = floors[place.floor];
  const order = readingOrderOf(rows);
  switch (key) {
    case "ArrowLeft":
      return focusOn(neighbor(order, agentId, -1), agentId);
    case "ArrowRight":
      return focusOn(neighbor(order, agentId, 1), agentId);
    case "ArrowUp":
      return focusOn(moveVertically(floors, place, -1), agentId);
    case "ArrowDown":
      return focusOn(moveVertically(floors, place, 1), agentId);
    case "Home":
      return focusOn(firstDeskOf(rows), agentId);
    case "End":
      return focusOn(lastDeskOf(rows), agentId);
    case "PageUp":
      return focusOn(moveByFloor(floors, place, -1), agentId);
    case "PageDown":
      return focusOn(moveByFloor(floors, place, 1), agentId);
    case "Enter":
      return { action: "open", agentId };
    case " ":
      return { action: "select", agentId };
    default:
      return isMenuKey(key, shiftKey) ? { action: "menu", agentId } : null;
  }
}

/**
 * The desk that holds the one tab stop: the selected agent's desk when it
 * shows, else the first desk in reading order, or null when no desk shows.
 */
export function tabStopDesk(
  floors: readonly FloorRows[],
  selectedAgentId: string | null,
): string | null {
  if (selectedAgentId !== null && placeOf(floors, selectedAgentId) !== null) {
    return selectedAgentId;
  }
  return floors.length === 0 ? null : firstDeskOf(floors[0]);
}

/**
 * What the live region says when the focused desk went away (0032 edge
 * cases): who left, and where focus went. `nextName` is the desk that took
 * the focus, or null when it went to the heading of the Office view.
 */
export function deskGoneAnnouncement(
  goneName: string,
  nextName: string | null,
): string {
  const target = nextName ?? "the Office heading";
  return `${goneName} is gone. Focus moved to ${target}.`;
}
