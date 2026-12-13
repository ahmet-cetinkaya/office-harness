// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { fakeClock } from "./fake-clock";
import {
  createFirstFrameWatch,
  FIRST_FRAME_LIMIT_MS,
} from "./first-frame-watch";

/** A watch on the fake clock that counts its calls of `onnoframe`. */
function watched(canShowFrame: () => boolean = () => true) {
  const time = fakeClock();
  let noFrameCount = 0;
  const watch = createFirstFrameWatch(
    time.clock,
    canShowFrame,
    () => (noFrameCount += 1),
  );
  return { ...time, watch, noFrameCount: () => noFrameCount };
}

describe("createFirstFrameWatch (0051/SC-007)", () => {
  test("no frame within the limit reports the scene once", () => {
    const { watch, advance, noFrameCount } = watched();
    watch.restart();
    advance(FIRST_FRAME_LIMIT_MS - 1);
    expect(noFrameCount()).toBe(0);
    advance(1);
    expect(noFrameCount()).toBe(1);
    advance(10 * FIRST_FRAME_LIMIT_MS);
    expect(noFrameCount()).toBe(1);
  });

  test("a frame within the limit ends the wait, and a restart then waits for nothing", () => {
    const { watch, timers, advance, noFrameCount } = watched();
    watch.restart();
    advance(FIRST_FRAME_LIMIT_MS / 2);
    watch.frameDrawn();
    watch.restart();
    expect(timers.size).toBe(0);
    advance(10 * FIRST_FRAME_LIMIT_MS);
    expect(noFrameCount()).toBe(0);
  });

  test("time in which no frame can show does not count", () => {
    let canShow = false;
    const { watch, advance, noFrameCount } = watched(() => canShow);
    watch.restart();
    advance(5 * FIRST_FRAME_LIMIT_MS);
    expect(noFrameCount()).toBe(0);
    canShow = true;
    advance(FIRST_FRAME_LIMIT_MS);
    expect(noFrameCount()).toBe(1);
  });

  test("a restart waits the full limit again", () => {
    const { watch, advance, noFrameCount } = watched();
    watch.restart();
    advance(FIRST_FRAME_LIMIT_MS - 100);
    watch.restart();
    advance(FIRST_FRAME_LIMIT_MS - 1);
    expect(noFrameCount()).toBe(0);
    advance(1);
    expect(noFrameCount()).toBe(1);
  });

  test("stop clears the wait", () => {
    const { watch, timers, advance, noFrameCount } = watched();
    watch.restart();
    watch.stop();
    expect(timers.size).toBe(0);
    advance(10 * FIRST_FRAME_LIMIT_MS);
    expect(noFrameCount()).toBe(0);
  });
});
