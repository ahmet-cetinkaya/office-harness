// SPDX-License-Identifier: AGPL-3.0-or-later

import type { TickClock } from "./motion-tick";

const MS_PER_SECOND = 1000;
const MS_PER_MINUTE = 60_000;
/** Past the start of the minute, so that the minute has turned when the timer fires. */
const MINUTE_START_MARGIN_MS = 50;

/** The clock of the motion tick, and the local time that dusk and dawn follow. */
export type LookClock = TickClock & { localTime(): Date };

export interface LookWatch {
  /** Starts the timer to the next minute; does nothing while one runs. */
  start(): void;
  /** Stops the timer; the next `start` reads the local time again. */
  stop(): void;
}

/** The wait from `time` to the start of the next local minute, plus the margin. */
export function msToNextMinute(time: Date): number {
  const sinceMinuteStart =
    time.getSeconds() * MS_PER_SECOND + time.getMilliseconds();
  return MS_PER_MINUTE - sinceMinuteStart + MINUTE_START_MARGIN_MS;
}

/**
 * One timer to the start of each local minute while it runs. It only calls
 * `onminute`: the caller asks for a frame when the look has changed, so an
 * idle scene draws nothing (0092/D7). A timer that fires late, after a sleep,
 * calls once and sets the next one from the local time then; a jump of the
 * clock or of the time zone shows within a minute.
 */
export function createLookWatch(
  clock: LookClock,
  onminute: () => void,
): LookWatch {
  let timer: number | null = null;

  function stop(): void {
    if (timer !== null) clock.clearTimer(timer);
    timer = null;
  }

  function waitForNextMinute(): void {
    timer = clock.setTimer(fire, msToNextMinute(clock.localTime()));
  }

  function fire(): void {
    waitForNextMinute();
    onminute();
  }

  return {
    start() {
      if (timer === null) waitForNextMinute();
    },
    stop,
  };
}
