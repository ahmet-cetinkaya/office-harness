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

/** What the check reads from the page: its display frames, its clock, and a timer. */
export interface CheckDisplay {
  /** Resolves at the next display frame; rejects once the check is stopped. */
  nextFrame(): Promise<void>;
  now(): number;
  /** Resolves after `delayMs`, also while no display frame comes. */
  wait(delayMs: number): Promise<void>;
}

/** The copy of the scene that the check draws, unseen under the Preparing text. */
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

const TIME_UP = Symbol("time up");

/** Resolves true at the next display frame, or false when `timeUp` comes first. */
async function isFrameBefore(
  display: CheckDisplay,
  timeUp: Promise<typeof TIME_UP>,
): Promise<boolean> {
  return (await Promise.race([display.nextFrame(), timeUp])) !== TIME_UP;
}

function timeUpAfter(
  display: CheckDisplay,
  delayMs: number,
): Promise<typeof TIME_UP> {
  return display.wait(delayMs).then(() => TIME_UP);
}

function resultOf(drawnAt: readonly number[]): SpeedCheckResult {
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
}

/**
 * Draws until the time is up or there are enough frames, then removes the
 * copy, also when a drawing fails or the check is stopped. The clock starts
 * at the first display frame, so a page that waits for its first frame is
 * not judged by the wait. The time is up after 2 seconds also when no display
 * frame comes, before the first frame or after it, so the check always ends
 * (FR-006) and too few frames fail it.
 */
export async function runSpeedCheck(
  display: CheckDisplay,
  scene: CheckedScene,
): Promise<SpeedCheckResult> {
  try {
    const firstFrameDue = timeUpAfter(display, CHECK_DURATION_MS);
    if (!(await isFrameBefore(display, firstFrameDue))) return resultOf([]);
    const start = display.now();
    const timeUp = timeUpAfter(display, CHECK_DURATION_MS);
    const drawnAt: number[] = [];
    while (drawnAt.length < ENOUGH_CHECK_FRAMES) {
      scene.drawCheckFrame(drawnAt.length);
      const time = display.now();
      if (time - start > CHECK_DURATION_MS) break;
      drawnAt.push(time);
      if (!(await isFrameBefore(display, timeUp))) break;
    }
    return resultOf(drawnAt);
  } finally {
    scene.remove();
  }
}
