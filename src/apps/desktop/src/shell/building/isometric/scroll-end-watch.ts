// SPDX-License-Identifier: AGPL-3.0-or-later

import type { TickClock } from "./motion-tick";

/** No scroll event for this time counts as the end of the scroll. */
export const SCROLL_END_MS = 100;

export interface ScrollEndWatch {
  scrolled(): void;
  stop(): void;
}

/** Calls `onscrollend` once, `SCROLL_END_MS` after the last scroll event. */
export function createScrollEndWatch(
  clock: Pick<TickClock, "setTimer" | "clearTimer">,
  onscrollend: () => void,
): ScrollEndWatch {
  let timer: number | null = null;

  function stop(): void {
    if (timer !== null) clock.clearTimer(timer);
    timer = null;
  }

  return {
    scrolled() {
      stop();
      timer = clock.setTimer(() => {
        timer = null;
        onscrollend();
      }, SCROLL_END_MS);
    },
    stop,
  };
}
