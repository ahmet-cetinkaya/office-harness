// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MenuAnchor } from "../../modules/organization";

/** A menu anchor at the point of a mouse event, as the Organization row opens its menu. */
export function pointerAnchorOf(event: MouseEvent): MenuAnchor {
  const { clientX, clientY } = event;
  return { getBoundingClientRect: () => new DOMRect(clientX, clientY, 0, 0) };
}
