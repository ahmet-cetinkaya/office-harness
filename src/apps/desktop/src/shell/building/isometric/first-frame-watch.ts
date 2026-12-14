// SPDX-License-Identifier: AGPL-3.0-or-later

import type { TickClock } from "./motion-tick";

/**
 * A scene that draws no frame in this time after it shows cannot start on
 * this computer (0051/SC-007): the user would see the desks over an empty
 * canvas, with no notice.
 */
export const FIRST_FRAME_LIMIT_MS = 2_000;

export interface FirstFrameWatch {
  /** Waits the full limit again, unless a frame was drawn. */
  restart(): void;
  /** A frame of the scene was drawn: the wait ends for good. */
  frameDrawn(): void;
  stop(): void;
}

/**
 * Calls `onnoframe` when no frame was drawn within `FIRST_FRAME_LIMIT_MS`.
 * Time in which no frame can show, as on a hidden page, does not count: at
 * the limit the wait starts again while `canShowFrame` is false.
 */
export function createFirstFrameWatch(
  clock: Pick<TickClock, "setTimer" | "clearTimer">,
  canShowFrame: () => boolean,
  onnoframe: () => void,
): FirstFrameWatch {
  let timer: number | null = null;
  let isDrawn = false;

  function stop(): void {
    if (timer !== null) clock.clearTimer(timer);
    timer = null;
  }

  function restart(): void {
    stop();
    if (!isDrawn) timer = clock.setTimer(atLimit, FIRST_FRAME_LIMIT_MS);
  }

  function atLimit(): void {
    timer = null;
    if (canShowFrame()) onnoframe();
    else restart();
  }

  return {
    restart,
    frameDrawn() {
      isDrawn = true;
      stop();
    },
    stop,
  };
}
