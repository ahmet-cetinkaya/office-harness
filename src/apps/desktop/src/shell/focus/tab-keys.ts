// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The tab that Left, Right, Home, or End moves to, wrapping at the ends, or
 * null for any other key (0033/FR-003).
 */
export function tabIndexAfterKey(
  key: string,
  index: number,
  count: number,
): number | null {
  const last = count - 1;
  switch (key) {
    case "ArrowRight":
      return index === last ? 0 : index + 1;
    case "ArrowLeft":
      return index === 0 ? last : index - 1;
    case "Home":
      return 0;
    case "End":
      return last;
    default:
      return null;
  }
}
