// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MenuAnchor } from "../../modules/organization";

/** A menu anchor at the point of a mouse event, as the Organization row opens its menu. */
export function pointerAnchorOf(event: MouseEvent): MenuAnchor {
  const { clientX, clientY } = event;
  return { getBoundingClientRect: () => new DOMRect(clientX, clientY, 0, 0) };
}

/** The box of an element, or of a line of text, in client coordinates. */
export interface PointerRect {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** True when the point of a mouse event lies inside the box, edges included. */
export function isPointInRect(
  point: { x: number; y: number },
  rect: PointerRect,
): boolean {
  return (
    point.x >= rect.left &&
    point.x <= rect.right &&
    point.y >= rect.top &&
    point.y <= rect.bottom
  );
}
