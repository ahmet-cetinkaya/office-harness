// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { lookOf } from "../../assets/characters/character-eyes";
import {
  createMotionTick,
  MIN_TICK_MS,
  nextMotionAt,
  type MotionView,
  type MovingCharacter,
  type TickClock,
} from "./motion-tick";

/** A clock whose time moves only when the test says, with one timer list. */
function fakeClock() {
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

const VIEW: MotionView = {
  window: { top: 0, width: 800, height: 600 },
  pinnedHeight: 0,
};

function character(
  agentId: string,
  status: string,
  top: number,
  isPinned = false,
): MovingCharacter {
  return {
    agentId,
    look: lookOf(status),
    artBox: { left: 0, top, width: 60, height: 80 },
    isPinned,
  };
}

describe("createMotionTick (0051/D7)", () => {
  test("fires at the next change and never more than 12 times a second", () => {
    const { clock, advance } = fakeClock();
    const ticks: number[] = [];
    const tick = createMotionTick(clock, (now) => {
      ticks.push(now);
      tick.update(now + 1);
    });
    tick.update(10);
    advance(1000);
    expect(ticks[0]).toBe(10);
    expect(ticks.length).toBeLessThanOrEqual(12);
    for (let index = 1; index < ticks.length; index += 1) {
      expect(ticks[index] - ticks[index - 1]).toBeGreaterThanOrEqual(
        MIN_TICK_MS,
      );
    }
  });

  test("null stops the timer, and stop clears it", () => {
    const { clock, timers, advance } = fakeClock();
    let tickCount = 0;
    const tick = createMotionTick(clock, () => (tickCount += 1));
    tick.update(100);
    tick.update(null);
    expect(timers.size).toBe(0);
    tick.update(100);
    tick.stop();
    advance(10_000);
    expect(tickCount).toBe(0);
  });

  test("a new time replaces the waiting one", () => {
    const { clock, timers } = fakeClock();
    const tick = createMotionTick(clock, () => {});
    tick.update(500);
    tick.update(200);
    expect(timers.size).toBe(1);
    expect([...timers.values()][0].at).toBe(200);
  });
});

describe("nextMotionAt (0051/D7, FR-007)", () => {
  const moving = [character("worker", "working", 100)];

  test("a moving character in view sets the next tick", () => {
    expect(nextMotionAt(1_000, false, moving, VIEW)).toBeGreaterThan(1_000);
  });

  test("no tick while motion is off: reduce motion or a hidden window", () => {
    expect(nextMotionAt(1_000, true, moving, VIEW)).toBeNull();
  });

  test("no tick while no moving character is in view", () => {
    const still = [character("stopped", "stopped", 100)];
    expect(nextMotionAt(1_000, false, still, VIEW)).toBeNull();
    const below = [character("worker", "working", 900)];
    expect(nextMotionAt(1_000, false, below, VIEW)).toBeNull();
    const scrolledPast = { ...VIEW, window: { ...VIEW.window, top: 500 } };
    expect(nextMotionAt(1_000, false, moving, scrolledPast)).toBeNull();
  });

  test("a floor under the pinned band is out of view; the pinned floor is in view", () => {
    const banded = { ...VIEW, pinnedHeight: 300 };
    expect(nextMotionAt(1_000, false, moving, banded)).toBeNull();
    const pinned = [character("ceo", "working", 100, true)];
    const scrolled = { ...banded, window: { ...VIEW.window, top: 2_000 } };
    expect(nextMotionAt(1_000, false, pinned, scrolled)).not.toBeNull();
  });
});
