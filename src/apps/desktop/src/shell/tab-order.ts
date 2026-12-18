// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * A slot is a gap between tabs: 0 is before the first tab, `count` after the
 * last. Landing in the slot just before or just after a tab leaves it where
 * it is (0082/FR-002).
 */
export function isChangingSlot(from: number, slot: number): boolean {
  return slot !== from && slot !== from + 1;
}

/** The items with the one at `from` moved into `slot` (0082/FR-003). */
export function moveToSlot<T>(
  items: readonly T[],
  from: number,
  slot: number,
): T[] {
  if (!isChangingSlot(from, slot)) return [...items];
  const moved = items.filter((_, index) => index !== from);
  moved.splice(slot > from ? slot - 1 : slot, 0, items[from] as T);
  return moved;
}

/** The slot nearest to a pointer: the number of tab centers left of it. */
export function slotAtPointer(centers: readonly number[], x: number): number {
  return centers.filter((center) => center < x).length;
}

/**
 * The step of the keyboard move: Ctrl+Shift, or Cmd+Shift on macOS, with
 * Left or Right (0082/FR-006); null for any other key.
 */
export function tabMoveStep(event: {
  key: string;
  shiftKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
}): -1 | 1 | null {
  const hasMoveModifiers =
    event.shiftKey && (event.ctrlKey || event.metaKey) && !event.altKey;
  if (!hasMoveModifiers) return null;
  if (event.key === "ArrowLeft") return -1;
  if (event.key === "ArrowRight") return 1;
  return null;
}

/**
 * The order from a stored one: its known names in its order, the first of a
 * repeated name, then the names it does not hold in their default order. A
 * missing value means the default order (0082/FR-007).
 */
export function normalizeOrder<T extends string>(
  stored: readonly string[] | null,
  defaults: readonly T[],
): T[] {
  const isKnown = (name: string): name is T =>
    defaults.some((known) => known === name);
  const named = [...new Set((stored ?? []).filter(isKnown))];
  return [...named, ...defaults.filter((name) => !named.includes(name))];
}

/**
 * The full order after the person moved `name` among the open tabs: it goes
 * just before the open tab that now follows it, or just after the one that
 * now precedes it, so the open tabs read the same from the full order.
 */
export function placeInOrder<T>(
  order: readonly T[],
  openTabs: readonly T[],
  name: T,
): T[] {
  const position = openTabs.indexOf(name);
  const others = order.filter((other) => other !== name);
  const next = openTabs[position + 1];
  if (next !== undefined) {
    others.splice(others.indexOf(next), 0, name);
    return others;
  }
  const previous = openTabs[position - 1];
  others.splice(
    previous === undefined ? others.length : others.indexOf(previous) + 1,
    0,
    name,
  );
  return others;
}
