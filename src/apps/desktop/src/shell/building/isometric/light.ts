// SPDX-License-Identifier: AGPL-3.0-or-later

import { Vector3 } from "three";

/*
 * One light from above, in front, and a little from the left, and a soft light
 * from all sides, with no cast shadows (0051/D18, A16). On screen a top shows
 * the full color of its part, a front about 80 percent of it, a left side
 * about 70, and a right side about 62, so the faces in view differ clearly.
 * The scene lights with it, and the still pictures of the mascots are
 * shaded with it (0076/FR-001).
 */
export const LIGHT_DIRECTION = new Vector3(-0.163, 1, 0.4);
export const DIRECT_LIGHT_SHARE = 0.708;
export const AMBIENT_LIGHT_SHARE = 0.35;
/**
 * How much of its color a surface facing `normal` shows under the lights: the
 * soft light, plus the direct light by the angle of the face to it.
 */
export function shadeOf(normal: Vector3): number {
  const facing = Math.max(0, normal.dot(LIGHT_DIRECTION.clone().normalize()));
  return AMBIENT_LIGHT_SHARE + DIRECT_LIGHT_SHARE * facing;
}
