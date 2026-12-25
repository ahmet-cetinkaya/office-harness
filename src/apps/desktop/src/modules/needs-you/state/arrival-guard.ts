// SPDX-License-Identifier: AGPL-3.0-or-later

/** How long a detail must be in view before a decision counts (0107/FR-010). */
export const ARRIVAL_MS = 500;

/**
 * Says whether an activation of Accept, Decline, or Dismiss began after the
 * detail was long enough in view, so that a second click or a held key meant
 * for the item before does nothing. Make one when a detail comes into view.
 */
export function createArrivalGuard(now: () => number) {
  const arrivedAt = now();
  let pressedAt: number | null = null;

  return {
    /** A pointer or a key went down; a repeating key began long ago. */
    press(isRepeat = false): void {
      pressedAt = isRepeat ? Number.NEGATIVE_INFINITY : now();
    },
    accepts(): boolean {
      const beganAt = pressedAt ?? now();
      pressedAt = null;
      return beganAt - arrivedAt >= ARRIVAL_MS;
    },
  };
}
