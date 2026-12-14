// SPDX-License-Identifier: AGPL-3.0-or-later

import type { SceneBox, ScreenBox } from "./isometric-layout";

/*
 * The one geometry that decides where a prop may stand (0064/D3): boxes in
 * world space, rectangles on screen after `projectInFloor`, and the visible
 * flag of a placed prop.
 */

export type WorldBox = Omit<SceneBox, "tone">;

/** Boxes that only touch do not overlap; this absorbs the error of a sum. */
const TOUCH_TOLERANCE = 1e-6;
/** A prop counts as visible while at most this share of it lies under something. */
export const MAX_HIDDEN_SHARE = 0.5;

function overlapsOnAxis(
  firstCenter: number,
  firstSize: number,
  secondCenter: number,
  secondSize: number,
): boolean {
  const reach = (firstSize + secondSize) / 2;
  return Math.abs(firstCenter - secondCenter) < reach - TOUCH_TOLERANCE;
}

/** True when two boxes of the world share space; boxes that touch do not. */
export function worldBoxesOverlap(first: WorldBox, second: WorldBox): boolean {
  return (["x", "y", "z"] as const).every((axis) =>
    overlapsOnAxis(
      first.center[axis],
      first.size[axis],
      second.center[axis],
      second.size[axis],
    ),
  );
}

/** True when two rectangles on screen share area; rectangles that touch do not. */
export function screenBoxesOverlap(
  first: ScreenBox,
  second: ScreenBox,
): boolean {
  return (
    overlapsOnAxis(
      first.left + first.width / 2,
      first.width,
      second.left + second.width / 2,
      second.width,
    ) &&
    overlapsOnAxis(
      first.top + first.height / 2,
      first.height,
      second.top + second.height / 2,
      second.height,
    )
  );
}

interface Interval {
  from: number;
  to: number;
}

function unionLength(intervals: Interval[]): number {
  const sorted = [...intervals].sort(
    (first, second) => first.from - second.from,
  );
  let length = 0;
  let reached = -Infinity;
  for (const { from, to } of sorted) {
    length += Math.max(0, to - Math.max(from, reached));
    reached = Math.max(reached, to);
  }
  return length;
}

function clipped(cover: ScreenBox, box: ScreenBox): ScreenBox | null {
  const left = Math.max(cover.left, box.left);
  const top = Math.max(cover.top, box.top);
  const right = Math.min(cover.left + cover.width, box.left + box.width);
  const bottom = Math.min(cover.top + cover.height, box.top + box.height);
  if (right <= left || bottom <= top) return null;
  return { left, top, width: right - left, height: bottom - top };
}

/** How much of `box` lies under `covers` taken together, from 0 to 1. */
export function hiddenShare(
  box: ScreenBox,
  covers: readonly ScreenBox[],
): number {
  const area = box.width * box.height;
  if (area <= 0) return 0;
  const parts = covers.flatMap((cover) => clipped(cover, box) ?? []);
  const xs = [
    ...new Set(parts.flatMap(({ left, width }) => [left, left + width])),
  ].sort((first, second) => first - second);
  let hidden = 0;
  for (let index = 1; index < xs.length; index += 1) {
    const [from, to] = [xs[index - 1], xs[index]];
    const spanning = parts.filter(
      ({ left, width }) => left <= from && left + width >= to,
    );
    const rows = spanning.map(({ top, height }) => ({
      from: top,
      to: top + height,
    }));
    hidden += (to - from) * unionLength(rows);
  }
  return hidden / area;
}

/**
 * Whether a prop with this screen box shows: `covers` are the screen boxes of
 * the scene parts nearer to the viewer and the reserved places of the floor.
 */
export function isPropVisible(
  box: ScreenBox,
  covers: readonly ScreenBox[],
): boolean {
  return hiddenShare(box, covers) <= MAX_HIDDEN_SHARE;
}
