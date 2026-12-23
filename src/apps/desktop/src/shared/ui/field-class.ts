// SPDX-License-Identifier: AGPL-3.0-or-later

// The line token is 3.3:1 or more against every surface, above the 3:1 that a
// control border needs; the 30px height is above the 24px minimum of WCAG 2.5.8.
export const FIELD_CLASS =
  "min-h-[30px] rounded-md border border-line bg-input px-2.5 py-1 text-ui text-fg";

/**
 * The one-row field of the Office header: 1.5rem tall, the smallest target
 * that WCAG 2.5.8 allows, with its label read by assistive technology only.
 */
export const COMPACT_FIELD_CLASS =
  "min-h-6 rounded-md border border-line bg-input px-2.5 text-xs text-fg";

/** A value that reads as text until the pointer or the focus is on it, for the
 * property rows of the card page (0104). */
export const QUIET_FIELD_CLASS =
  "min-h-7 w-full rounded-md border border-transparent bg-transparent px-2 text-ui text-fg hover:bg-s2 [&>svg]:opacity-0 hover:[&>svg]:opacity-100 focus-visible:[&>svg]:opacity-100";
