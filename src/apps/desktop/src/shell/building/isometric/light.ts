// SPDX-License-Identifier: AGPL-3.0-or-later

import { Vector3 } from "three";
import { NIGHT_STEP } from "./office-look";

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
 * The share of the day light that the scene keeps in the night look (0092/D2):
 * under 0.6, so the back wall and the floor show at most 60 percent of their
 * day luminance (0092/FR-002), and above 0.35, so the light theme keeps its
 * contrast. The mascots of the scene keep the same ratio as the walls.
 */
export const NIGHT_LIGHT_SHARE = 0.55;
/**
 * The share of the day light in a step of the look, from 1 by day to
 * `NIGHT_LIGHT_SHARE` at night. Lambert shading is linear in the light, so the
 * linear color of every lit part scales by this share.
 */
export function lightShareOf(step: number): number {
  return 1 - ((1 - NIGHT_LIGHT_SHARE) * step) / NIGHT_STEP;
}

/**
 * How much of their full strength the light pools of the lit fixtures show in
 * a step of the look (0092/D16): they grow with the dark, so that lamps that
 * switch on at dusk, while the room is still bright, do not wash out the
 * floor under them.
 */
export function poolShareOf(step: number): number {
  return Math.min(1, Math.max(0, step / NIGHT_STEP));
}

/**
 * How much of its color a surface facing `normal` shows under the lights: the
 * soft light, plus the direct light by the angle of the face to it.
 */
export function shadeOf(normal: Vector3): number {
  const facing = Math.max(0, normal.dot(LIGHT_DIRECTION.clone().normalize()));
  return AMBIENT_LIGHT_SHARE + DIRECT_LIGHT_SHARE * facing;
}
