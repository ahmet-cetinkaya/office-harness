// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The classes of the columns that give way as the view gets narrower; the
 * header cells and the row cells share them so that the two never drift apart.
 * The last line and the project never leave: the row stacks them instead.
 */
export const WIDE_COLUMN = "hidden lg:table-cell";

/** Wide enough that a mono agent name stays on one line (28px rows). */
export const NAME_COLUMN = "md:min-w-[120px]";
