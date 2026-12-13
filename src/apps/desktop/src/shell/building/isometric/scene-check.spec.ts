// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  CHECK_SCROLL_STEP_PX,
  checkScrollTop,
  ENOUGH_CHECK_FRAMES,
  medianOf,
  MIN_CHECK_FRAMES,
  runSpeedCheck,
  type CheckDisplay,
  type CheckedScene,
} from "./scene-check";

/** A timer that never fires, for a display whose frames always come. */
const neverDue = () => new Promise<void>(() => {});

/** A display that shows a frame every `frameMs`, on a clock that each drawing advances by `drawMs`. */
function fakeDisplay(frameMs: number, drawMs = 0) {
  let time = 1_000;
  const steps: number[] = [];
  const log: string[] = [];
  const scene: CheckedScene = {
    drawCheckFrame(step) {
      steps.push(step);
      log.push("draw");
      time += drawMs;
    },
    remove() {
      log.push("remove");
    },
  };
  const display: CheckDisplay = {
    now: () => time,
    nextFrame: async () => {
      time += frameMs;
    },
    wait: neverDue,
  };
  return { scene, steps, log, display };
}

describe("runSpeedCheck (0051/FR-006)", () => {
  test("a fast display passes once it has enough frames, one camera step a frame", async () => {
    const fake = fakeDisplay(16);
    const result = await runSpeedCheck(fake.display, fake.scene);
    expect(result).toEqual({
      frameCount: ENOUGH_CHECK_FRAMES,
      medianFrameMs: 16,
      isFastEnough: true,
    });
    expect(fake.steps).toEqual(
      Array.from({ length: ENOUGH_CHECK_FRAMES }, (_, step) => step),
    );
  });

  test("too few frames in 2 seconds fail", async () => {
    const fake = fakeDisplay(70);
    const result = await runSpeedCheck(fake.display, fake.scene);
    expect(result.frameCount).toBeLessThan(MIN_CHECK_FRAMES);
    expect(result.isFastEnough).toBe(false);
  });

  test("a slow median fails even with enough frames", async () => {
    const fake = fakeDisplay(0);
    let frame = 0;
    let time = 0;
    // Short and long frames in turn: more than 30 frames in 2 s, but most take 60 ms.
    const nextFrame = async () => {
      frame += 1;
      time += frame % 3 === 0 ? 10 : 60;
    };
    const result = await runSpeedCheck(
      { nextFrame, now: () => time, wait: neverDue },
      fake.scene,
    );
    expect(result.frameCount).toBeGreaterThanOrEqual(MIN_CHECK_FRAMES);
    expect(result.medianFrameMs).toBe(60);
    expect(result.isFastEnough).toBe(false);
  });

  test("the drawing time counts in the frame interval", async () => {
    const fake = fakeDisplay(16, 40);
    const result = await runSpeedCheck(fake.display, fake.scene);
    expect(result.medianFrameMs).toBe(56);
    expect(result.isFastEnough).toBe(false);
  });

  test("the copy is removed at the end, after a failed drawing, and when stopped", async () => {
    const passed = fakeDisplay(16);
    await runSpeedCheck(passed.display, passed.scene);
    expect(passed.log.at(-1)).toBe("remove");

    const failing = fakeDisplay(16);
    failing.scene.drawCheckFrame = () => {
      throw new Error("draw failed");
    };
    await expect(runSpeedCheck(failing.display, failing.scene)).rejects.toThrow(
      "draw failed",
    );
    expect(failing.log).toEqual(["remove"]);

    const stopped = fakeDisplay(16);
    const stop = async () => {
      throw new Error("stopped");
    };
    await expect(
      runSpeedCheck({ ...stopped.display, nextFrame: stop }, stopped.scene),
    ).rejects.toThrow("stopped");
    expect(stopped.log).toEqual(["remove"]);
  });
});

describe("runSpeedCheck when display frames stop (0051/FR-006)", () => {
  /** A display that shows `frameCount` frames, then none, and whose timer fires at once. */
  function stallingDisplay(frameCount: number) {
    const base = fakeDisplay(16);
    let shown = 0;
    const display: CheckDisplay = {
      ...base.display,
      nextFrame: () => {
        shown += 1;
        return shown <= frameCount
          ? base.display.nextFrame()
          : new Promise<void>(() => {});
      },
      wait: async () => {},
    };
    return { ...base, display };
  }

  test("the check ends at its time without a further frame and fails", async () => {
    const stalling = stallingDisplay(2);
    const result = await runSpeedCheck(stalling.display, stalling.scene);
    expect(result.frameCount).toBeLessThan(MIN_CHECK_FRAMES);
    expect(result.isFastEnough).toBe(false);
    expect(stalling.log.at(-1)).toBe("remove");
  });

  test("the check ends at its time when no first frame comes, and fails", async () => {
    const stalling = stallingDisplay(0);
    const result = await runSpeedCheck(stalling.display, stalling.scene);
    expect(result).toEqual({
      frameCount: 0,
      medianFrameMs: Number.POSITIVE_INFINITY,
      isFastEnough: false,
    });
    expect(stalling.steps).toEqual([]);
    expect(stalling.log).toEqual(["remove"]);
  });
});

describe("checkScrollTop (0051/D8)", () => {
  test("the camera goes down to the end of the building, then back up", () => {
    const maxTop = CHECK_SCROLL_STEP_PX * 3;
    expect(
      Array.from({ length: 8 }, (_, step) => checkScrollTop(step, maxTop)),
    ).toEqual([0, 24, 48, 72, 48, 24, 0, 24]);
  });

  test("a building that fits the view keeps the camera at the top", () => {
    expect(checkScrollTop(5, 0)).toBe(0);
  });
});

describe("medianOf", () => {
  test("takes the middle value, or the mean of the two middle values", () => {
    expect(medianOf([30, 10, 20])).toBe(20);
    expect(medianOf([40, 10, 20, 30])).toBe(25);
    expect(medianOf([])).toBe(Number.POSITIVE_INFINITY);
  });
});
