// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The first candidate that shows, in the order given; null when none does.
 * The focus shortcut passes the origin, the selected agent's desk or row,
 * and the heading of the middle view, in that order (0031 D12).
 */
export function firstShown<T>(
  candidates: readonly (T | null | undefined)[],
  isShown: (candidate: T) => boolean,
): T | null {
  for (const candidate of candidates) {
    if (candidate !== null && candidate !== undefined && isShown(candidate)) {
      return candidate;
    }
  }
  return null;
}
