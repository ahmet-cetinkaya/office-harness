// SPDX-License-Identifier: AGPL-3.0-or-later

import type { TickClock } from "./motion-tick";

/** A clock whose time moves only when the test says, with one timer list. */
export function fakeClock() {
  let now = 0;
  let nextId = 1;
  const timers = new Map<number, { at: number; callback: () => void }>();
  const clock: TickClock = {
    now: () => now,
    setTimer(callback, delayMs) {
      const id = nextId;
      nextId += 1;
      timers.set(id, { at: now + delayMs, callback });
      return id;
    },
    clearTimer(id) {
      timers.delete(id);
    },
  };
  return {
    clock,
    timers,
    /** Moves the time on, firing each timer that comes due, in order. */
    advance(ms: number) {
      const end = now + ms;
      for (;;) {
        const due = [...timers.entries()]
          .filter(([, timer]) => timer.at <= end)
          .sort(([, first], [, second]) => first.at - second.at)[0];
        if (due === undefined) break;
        const [id, timer] = due;
        timers.delete(id);
        now = timer.at;
        timer.callback();
      }
      now = end;
    },
  };
}
