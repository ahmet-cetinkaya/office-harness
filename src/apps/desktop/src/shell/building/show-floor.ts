// SPDX-License-Identifier: AGPL-3.0-or-later

const DESK_SELECTOR = "button[data-agent-id]";

function firstDeskFrom(
  root: ParentNode,
  floor: HTMLElement,
): HTMLElement | null {
  const own = floor.querySelector<HTMLElement>(DESK_SELECTOR);
  if (own !== null) return own;
  const desks = root.querySelectorAll<HTMLElement>(DESK_SELECTOR);
  return (
    [...desks].find(
      (desk) =>
        floor.compareDocumentPosition(desk) & Node.DOCUMENT_POSITION_FOLLOWING,
    ) ?? null
  );
}

/**
 * Puts keyboard focus on a desk and brings it into view with the least
 * scroll, its plate clear of the sticky header and the pinned CEO floor
 * (0051/FR-004): the desk's scroll margin holds both heights.
 */
export function revealDesk(desk: HTMLElement): void {
  desk.focus({ preventScroll: true });
  desk.scrollIntoView({ block: "nearest" });
}

/**
 * Scrolls to a floor and puts focus on its first desk in reading order, or on
 * the first desk below it when the floor has none. With no desk below, focus
 * stays where it is, on the control that asked.
 */
export function showFloor(root: ParentNode, floorId: string): void {
  const floor = root.querySelector<HTMLElement>(
    `[data-floor="${CSS.escape(floorId)}"]`,
  );
  if (floor === null) return;
  floor.scrollIntoView({ block: "start" });
  // The floor's own scroll already placed it clear of the pinned floor.
  firstDeskFrom(root, floor)?.focus({ preventScroll: true });
}
