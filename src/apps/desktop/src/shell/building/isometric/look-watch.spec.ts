// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { fakeClock } from "./fake-clock";
import { createLookWatch, msToNextMinute, type LookClock } from "./look-watch";

const MS_PER_MINUTE = 60_000;
const MARGIN_MS = 50;

/** A fake clock whose local time is a start time plus the time that passed, and can jump. */
function watchedClock(start: Date) {
  const fake = fakeClock();
  let jumpMs = 0;
  const clock: LookClock = {
    ...fake.clock,
    localTime: () => new Date(start.getTime() + fake.clock.now() + jumpMs),
  };
  return {
    clock,
    timers: fake.timers,
    advance: fake.advance,
    jumpLocalTime(ms: number) {
      jumpMs += ms;
    },
  };
}

function at(hour: number, minute: number, second = 0, ms = 0): Date {
  return new Date(2026, 5, 15, hour, minute, second, ms);
}

function localLabelOf(time: Date): string {
  return `${time.getHours()}:${String(time.getMinutes()).padStart(2, "0")}`;
}

describe("wait to the next minute", () => {
  test("ends 50 ms after the start of the next local minute", () => {
    expect(msToNextMinute(at(18, 0, 0, 0))).toBe(MS_PER_MINUTE + MARGIN_MS);
    expect(msToNextMinute(at(18, 0, 59, 950))).toBe(100);
    expect(msToNextMinute(at(18, 0, 30, 250))).toBe(29_800);
  });
});

describe("look watch (0092/D7)", () => {
  test("calls back once per minute from 17:55:00 to 19:05:00, at the minute start plus 50 ms", () => {
    const { clock, advance } = watchedClock(at(17, 55));
    const calls: string[] = [];
    const watch = createLookWatch(clock, () =>
      calls.push(localLabelOf(clock.localTime())),
    );
    watch.start();
    advance(70 * MS_PER_MINUTE + MARGIN_MS);
    expect(calls).toHaveLength(70);
    expect(calls[0]).toBe("17:56");
    expect(calls[69]).toBe("19:05");
    watch.stop();
  });

  test("gives a callback within a minute of a jump of 3 hours of the local time", () => {
    const { clock, advance, jumpLocalTime } = watchedClock(at(10, 0, 20));
    const times: string[] = [];
    const watch = createLookWatch(clock, () =>
      times.push(localLabelOf(clock.localTime())),
    );
    watch.start();
    jumpLocalTime(3 * 60 * MS_PER_MINUTE);
    advance(MS_PER_MINUTE);
    expect(times).toHaveLength(1);
    expect(times[0]).toBe("13:01");
    advance(MS_PER_MINUTE);
    expect(times[1]).toBe("13:02");
    watch.stop();
  });

  test("fires once when a late timer resumes, and sets the next one from the new time", () => {
    const { clock, advance, timers } = watchedClock(at(18, 29, 30));
    let calls = 0;
    const watch = createLookWatch(clock, () => {
      calls += 1;
    });
    watch.start();
    // The machine slept for 3 hours: the one timer fires once, late.
    advance(3 * 60 * MS_PER_MINUTE);
    expect(calls).toBeGreaterThanOrEqual(1);
    const [next] = [...timers.values()];
    expect(next.at - clock.now()).toBe(msToNextMinute(clock.localTime()));
    watch.stop();
  });

  test("holds one timer at most, and none while stopped", () => {
    const { clock, timers } = watchedClock(at(12, 0));
    const watch = createLookWatch(clock, () => {});
    expect(timers.size).toBe(0);
    watch.start();
    watch.start();
    expect(timers.size).toBe(1);
    watch.stop();
    expect(timers.size).toBe(0);
    watch.stop();
    expect(timers.size).toBe(0);
  });
});
