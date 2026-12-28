// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { fakeClock } from "./fake-clock";
import { createScrollEndWatch, SCROLL_END_MS } from "./scroll-end-watch";

function watched() {
  const time = fakeClock();
  let endCount = 0;
  const watch = createScrollEndWatch(time.clock, () => (endCount += 1));
  return { ...time, watch, endCount: () => endCount };
}

describe("createScrollEndWatch", () => {
  test("many scroll events end once, after the last one", () => {
    const { watch, advance, endCount } = watched();
    for (let event = 0; event < 20; event += 1) {
      watch.scrolled();
      advance(SCROLL_END_MS - 1);
    }
    expect(endCount()).toBe(0);
    advance(1);
    expect(endCount()).toBe(1);
  });

  test("no timer runs before a scroll or after its end", () => {
    const { watch, timers, advance, endCount } = watched();
    expect(timers.size).toBe(0);
    watch.scrolled();
    advance(100 * SCROLL_END_MS);
    expect(timers.size).toBe(0);
    expect(endCount()).toBe(1);
  });

  test("stop clears the wait", () => {
    const { watch, timers, advance, endCount } = watched();
    watch.scrolled();
    watch.stop();
    expect(timers.size).toBe(0);
    advance(SCROLL_END_MS);
    expect(endCount()).toBe(0);
  });
});
