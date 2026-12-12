// SPDX-License-Identifier: AGPL-3.0-or-later

import { nextPoseChangeAt, type MotionLook } from "./character-pose";
import type { ScreenBox, ViewWindow } from "./isometric-layout";

/** The scene draws at most 12 frames per second for motion (0051/FR-007). */
const MAX_TICKS_PER_SECOND = 12;
export const MIN_TICK_MS = Math.ceil(1000 / MAX_TICKS_PER_SECOND);

/** The clock and the one timer of the motion tick; tests pass their own. */
export interface TickClock {
  now(): number;
  setTimer(callback: () => void, delayMs: number): number;
  clearTimer(timer: number): void;
}

export interface MotionTick {
  /** Waits until `nextChangeAt`, at least `MIN_TICK_MS` after the last tick; null stops the wait. */
  update(nextChangeAt: number | null): void;
  stop(): void;
}

/**
 * One timer for every character of the scene: it fires at the next pose
 * change and no sooner than `MIN_TICK_MS` after the previous tick, so no
 * timer runs while nothing will move.
 */
export function createMotionTick(
  clock: TickClock,
  ontick: (nowMs: number) => void,
): MotionTick {
  let timer: number | null = null;
  let lastTickAt = Number.NEGATIVE_INFINITY;

  function stop(): void {
    if (timer !== null) clock.clearTimer(timer);
    timer = null;
  }

  function fire(): void {
    timer = null;
    lastTickAt = clock.now();
    ontick(lastTickAt);
  }

  return {
    update(nextChangeAt) {
      stop();
      if (nextChangeAt === null) return;
      const fireAt = Math.max(nextChangeAt, lastTickAt + MIN_TICK_MS);
      timer = clock.setTimer(fire, Math.max(0, fireAt - clock.now()));
    },
    stop,
  };
}

/** A character the motion may reach: its agent, its look, and where it shows. */
export interface MovingCharacter {
  agentId: string;
  look: MotionLook;
  artBox: ScreenBox;
  /** True on the pinned CEO floor, which stays in view while the floors scroll. */
  isPinned: boolean;
}

export interface MotionView {
  window: ViewWindow;
  /** The height of the pinned CEO floor at the top of the view, or 0. */
  pinnedHeight: number;
}

function isInView(character: MovingCharacter, view: MotionView): boolean {
  if (character.isPinned) return true;
  const { top, height } = view.window;
  const shownTop = top + view.pinnedHeight;
  const shownBottom = top + height;
  const { artBox } = character;
  return artBox.top < shownBottom && artBox.top + artBox.height > shownTop;
}

/**
 * When the motion tick must next fire: the soonest pose change of a moving
 * character in view, or null while motion is off (reduce motion, or the
 * window is hidden) or no moving character is in view (0051/D7).
 */
export function nextMotionAt(
  nowMs: number,
  isMotionOff: boolean,
  characters: readonly MovingCharacter[],
  view: MotionView,
): number | null {
  if (isMotionOff) return null;
  const changes = characters
    .filter((character) => isInView(character, view))
    .map(({ agentId, look }) => nextPoseChangeAt(nowMs, agentId, look))
    .filter((changeAt): changeAt is number => changeAt !== null);
  return changes.length === 0 ? null : Math.min(...changes);
}
