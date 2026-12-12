// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  CHECK_SCROLL_STEP_PX,
  checkScrollTop,
  ENOUGH_CHECK_FRAMES,
  medianOf,
  MIN_CHECK_FRAMES,
  runSpeedCheck,
  type CheckedScene,
} from "./scene-check";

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
  return {
    scene,
    steps,
    log,
    now: () => time,
    nextFrame: async () => {
      time += frameMs;
    },
  };
}

describe("runSpeedCheck (0051/FR-006)", () => {
  test("a fast display passes once it has enough frames, one camera step a frame", async () => {
    const display = fakeDisplay(16);
    const result = await runSpeedCheck(
      display.nextFrame,
      display.now,
      display.scene,
    );
    expect(result).toEqual({
      frameCount: ENOUGH_CHECK_FRAMES,
      medianFrameMs: 16,
      isFastEnough: true,
    });
    expect(display.steps).toEqual(
      Array.from({ length: ENOUGH_CHECK_FRAMES }, (_, step) => step),
    );
  });

  test("too few frames in 2 seconds fail", async () => {
    const display = fakeDisplay(70);
    const result = await runSpeedCheck(
      display.nextFrame,
      display.now,
      display.scene,
    );
    expect(result.frameCount).toBeLessThan(MIN_CHECK_FRAMES);
    expect(result.isFastEnough).toBe(false);
  });

  test("a slow median fails even with enough frames", async () => {
    const display = fakeDisplay(0);
    let frame = 0;
    let time = 0;
    // Short and long frames in turn: more than 30 frames in 2 s, but most take 60 ms.
    const nextFrame = async () => {
      frame += 1;
      time += frame % 3 === 0 ? 10 : 60;
    };
    const result = await runSpeedCheck(nextFrame, () => time, display.scene);
    expect(result.frameCount).toBeGreaterThanOrEqual(MIN_CHECK_FRAMES);
    expect(result.medianFrameMs).toBe(60);
    expect(result.isFastEnough).toBe(false);
  });

  test("the drawing time counts in the frame interval", async () => {
    const display = fakeDisplay(16, 40);
    const result = await runSpeedCheck(
      display.nextFrame,
      display.now,
      display.scene,
    );
    expect(result.medianFrameMs).toBe(56);
    expect(result.isFastEnough).toBe(false);
  });

  test("the copy is removed at the end, after a failed drawing, and when stopped", async () => {
    const passed = fakeDisplay(16);
    await runSpeedCheck(passed.nextFrame, passed.now, passed.scene);
    expect(passed.log.at(-1)).toBe("remove");

    const failing = fakeDisplay(16);
    failing.scene.drawCheckFrame = () => {
      throw new Error("draw failed");
    };
    await expect(
      runSpeedCheck(failing.nextFrame, failing.now, failing.scene),
    ).rejects.toThrow("draw failed");
    expect(failing.log).toEqual(["remove"]);

    const stopped = fakeDisplay(16);
    const stop = async () => {
      throw new Error("stopped");
    };
    await expect(
      runSpeedCheck(stop, stopped.now, stopped.scene),
    ).rejects.toThrow("stopped");
    expect(stopped.log).toEqual(["remove"]);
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
