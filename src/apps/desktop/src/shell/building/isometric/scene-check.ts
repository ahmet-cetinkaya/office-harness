// SPDX-License-Identifier: AGPL-3.0-or-later

/*
 * The speed check of the scene (0051/FR-006, D8): the real scene draws the
 * current building in display frames for at most 2 seconds, with the camera
 * one scroll step further each frame, and passes with at least 30 frames at
 * a median frame interval of 50 ms or less.
 */

export const CHECK_DURATION_MS = 2_000;
export const MIN_CHECK_FRAMES = 30;
export const MAX_MEDIAN_FRAME_MS = 50;
/** Enough frames to judge a fast computer, so the check ends sooner there. */
export const ENOUGH_CHECK_FRAMES = 60;
/** The camera moves as a scroll of the floor area does, one step a frame. */
export const CHECK_SCROLL_STEP_PX = 24;

/** Resolves at the next display frame; rejects once the check is stopped. */
export type FrameSource = () => Promise<void>;

/** The copy of the scene that the check draws, unseen over the Flat building. */
export interface CheckedScene {
  /** Draws with the camera at `step` and reads one pixel back, so the frame's work ends in the frame. */
  drawCheckFrame(step: number): void;
  remove(): void;
}

export interface SpeedCheckResult {
  frameCount: number;
  medianFrameMs: number;
  isFastEnough: boolean;
}

/** The top of the view at a step: down to the end of the building, then back up. */
export function checkScrollTop(step: number, maxTop: number): number {
  if (maxTop <= 0) return 0;
  const travel = (step * CHECK_SCROLL_STEP_PX) % (2 * maxTop);
  return travel <= maxTop ? travel : 2 * maxTop - travel;
}

export function medianOf(values: readonly number[]): number {
  if (values.length === 0) return Number.POSITIVE_INFINITY;
  const sorted = [...values].sort((first, second) => first - second);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 1
    ? sorted[middle]
    : (sorted[middle - 1] + sorted[middle]) / 2;
}

/**
 * Draws until the time is up or there are enough frames, then removes the
 * copy, also when a drawing fails or the check is stopped. The clock starts
 * at the first display frame, so a page that waits for its first frame is
 * not judged by the wait.
 */
export async function runSpeedCheck(
  nextFrame: FrameSource,
  now: () => number,
  scene: CheckedScene,
): Promise<SpeedCheckResult> {
  try {
    await nextFrame();
    const start = now();
    const drawnAt: number[] = [];
    while (drawnAt.length < ENOUGH_CHECK_FRAMES) {
      scene.drawCheckFrame(drawnAt.length);
      const time = now();
      if (time - start > CHECK_DURATION_MS) break;
      drawnAt.push(time);
      await nextFrame();
    }
    const intervals = drawnAt
      .slice(1)
      .map((time, index) => time - drawnAt[index]);
    const medianFrameMs = medianOf(intervals);
    return {
      frameCount: drawnAt.length,
      medianFrameMs,
      isFastEnough:
        drawnAt.length >= MIN_CHECK_FRAMES &&
        medianFrameMs <= MAX_MEDIAN_FRAME_MS,
    };
  } finally {
    scene.remove();
  }
}
