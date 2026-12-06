// SPDX-License-Identifier: AGPL-3.0-or-later

// The line token is 3.3:1 or more against every surface, above the 3:1 that a
// control border needs; the 2.75rem height keeps the target above the 44px minimum.
export const FIELD_CLASS =
  "min-h-11 rounded-md border border-line bg-card px-3 py-2 text-sm text-fg";

/**
 * The one-row field of the Office header: 2.25rem tall, with its label read
 * by assistive technology only.
 */
export const COMPACT_FIELD_CLASS =
  "min-h-9 rounded-md border border-line bg-card px-3 text-sm text-fg";
