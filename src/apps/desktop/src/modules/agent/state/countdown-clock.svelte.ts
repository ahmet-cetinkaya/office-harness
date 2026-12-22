// SPDX-License-Identifier: AGPL-3.0-or-later

const COUNTDOWN_TICK_MS = 1000;

/**
 * A clock that ticks once a second while `isTicking` is true, for the
 * keep-awake countdown (0088, FR-005). Call it while a component starts.
 */
export function createCountdownClock(isTicking: () => boolean) {
  let now = $state(Date.now());
  $effect(() => {
    if (!isTicking()) return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), COUNTDOWN_TICK_MS);
    return () => clearInterval(timer);
  });
  return {
    get now(): number {
      return now;
    },
  };
}
