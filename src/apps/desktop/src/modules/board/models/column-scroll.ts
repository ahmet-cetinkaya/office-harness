// SPDX-License-Identifier: AGPL-3.0-or-later

interface ScrollWidths {
  scrollWidth: number;
  clientWidth: number;
}

/** True when some of the content lies past a side edge of its scroll area.
 * Browsers round the two widths apart by up to 1 px at some zoom levels. */
export function scrollsSideways({
  scrollWidth,
  clientWidth,
}: ScrollWidths): boolean {
  return scrollWidth - clientWidth > 1;
}
