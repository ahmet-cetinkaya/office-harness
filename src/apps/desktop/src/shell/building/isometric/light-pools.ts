// SPDX-License-Identifier: AGPL-3.0-or-later

import { DESK_TOP_THICKNESS } from "./desk-furniture";
import type { SceneBox, SceneContent, WorldPoint } from "./isometric-layout";

/*
 * Where the lit fixtures of a floor cast warm light (0092/FR-010): a floor
 * lamp, a desk lamp, and one ceiling spot over each desk. A ceiling spot has
 * no model; the scene shows only its pools. A pool is a flat patch on a
 * surface: it lies on the floor or on a desk top ("up"), or on the back wall
 * ("front"), a little off the surface so that what stands on it hides it.
 */

export type PoolFacing = "up" | "front";

export interface LightPool {
  facing: PoolFacing;
  center: WorldPoint;
  width: number;
  /** The extent along the depth of the room for an "up" pool, along the height for a "front" one. */
  depth: number;
}

/** How far a pool lies off its surface, so that the surface does not hide it. */
const POOL_LIFT = 0.15;
/** A pool on a floor lies above the carpet and the shadows of the desks that lie on it. */
const FLOOR_POOL_LIFT = 3;
/** The back wall's front face, where the windows stand. */
const BACK_WALL_Z = 0;
/** A pool reaches the back wall only from a fixture this near it. */
const WALL_REACH = 130;
/** The wall at the sides of a room is as thick as the layout draws it. */
const SIDE_WALL_THICKNESS = 6;

/** A floor pool stops at the side walls and lies above the carpet. */
const FLOOR_POOL_OPTIONS = { edge: SIDE_WALL_THICKNESS, lift: FLOOR_POOL_LIFT };

const FLOOR_LAMP_FLOOR_POOL = { width: 110, depth: 76 };
const FLOOR_LAMP_WALL_POOL = { width: 76, depth: 56 };
const DESK_LAMP_DESK_POOL = { width: 58, depth: 34 };
const SPOT_FLOOR_POOL = { width: 170, depth: 110 };
/** The spot's floor pool is centred well in front of the desk, so that most of it lies below the plate. */
const SPOT_FLOOR_OFFSET = 110;
const SPOT_WALL_POOL = { width: 100, depth: 56 };
const SPOT_DESK_SHARE = 0.92;
/** The wall pools stay between the floor and the top of the wall. */
const WALL_POOL_CENTER_HEIGHT = 40;

/** The top face of a slab of the scene: a floor or a desk top. */
interface Slab {
  left: number;
  right: number;
  back: number;
  front: number;
  top: number;
}

function slabOf({ center, size }: SceneBox): Slab {
  return {
    left: center.x - size.x / 2,
    right: center.x + size.x / 2,
    back: center.z - size.z / 2,
    front: center.z + size.z / 2,
    top: center.y + size.y / 2,
  };
}

function isOver(slab: Slab, point: WorldPoint): boolean {
  return (
    point.x >= slab.left &&
    point.x <= slab.right &&
    point.z >= slab.back &&
    point.z <= slab.front
  );
}

/** The highest slab under a point, so a lamp finds its floor or its desk. */
function slabUnder(
  slabs: readonly Slab[],
  point: WorldPoint,
): Slab | undefined {
  return slabs
    .filter((slab) => slab.top <= point.y && isOver(slab, point))
    .sort((first, second) => second.top - first.top)[0];
}

/** The part of a span that lies inside `from` to `to`, as a centre and a size. */
function clampedSpan(
  centre: number,
  size: number,
  from: number,
  to: number,
): { centre: number; size: number } {
  const start = Math.max(centre - size / 2, from);
  const end = Math.min(centre + size / 2, to);
  return { centre: (start + end) / 2, size: Math.max(0, end - start) };
}

/** A pool on a floor or a desk top, cut to the slab so it never lies in the air. */
function poolOnTop(
  slab: Slab,
  centre: { x: number; z: number },
  size: { width: number; depth: number },
  { edge = 0, lift = POOL_LIFT } = {},
): LightPool | null {
  const across = clampedSpan(
    centre.x,
    size.width,
    slab.left + edge,
    slab.right - edge,
  );
  const along = clampedSpan(centre.z, size.depth, slab.back, slab.front);
  if (across.size === 0 || along.size === 0) return null;
  return {
    facing: "up",
    center: { x: across.centre, y: slab.top + lift, z: along.centre },
    width: across.size,
    depth: along.size,
  };
}

/** A pool on the back wall above a floor, cut to the walls at its sides. */
function poolOnWall(
  floor: Slab,
  centreX: number,
  size: { width: number; depth: number },
): LightPool | null {
  const across = clampedSpan(
    centreX,
    size.width,
    floor.left + SIDE_WALL_THICKNESS,
    floor.right - SIDE_WALL_THICKNESS,
  );
  if (across.size === 0) return null;
  return {
    facing: "front",
    center: {
      x: across.centre,
      y: floor.top + WALL_POOL_CENTER_HEIGHT,
      z: BACK_WALL_Z + POOL_LIFT,
    },
    width: across.size,
    depth: size.depth,
  };
}

function isDeskTop({ tone, size }: SceneBox): boolean {
  return tone === "desk" && size.y === DESK_TOP_THICKNESS;
}

function floorLampPools(
  shade: WorldPoint,
  floors: readonly Slab[],
): LightPool[] {
  const floor = slabUnder(floors, shade);
  if (floor === undefined) return [];
  const pools = [
    poolOnTop(floor, shade, FLOOR_LAMP_FLOOR_POOL, FLOOR_POOL_OPTIONS),
  ];
  if (shade.z - BACK_WALL_Z < WALL_REACH) {
    pools.push(poolOnWall(floor, shade.x, FLOOR_LAMP_WALL_POOL));
  }
  return pools.filter((pool): pool is LightPool => pool !== null);
}

function deskLampPools(shade: WorldPoint, desks: readonly Slab[]): LightPool[] {
  const desk = slabUnder(desks, shade);
  if (desk === undefined) return [];
  const pool = poolOnTop(desk, shade, DESK_LAMP_DESK_POOL);
  return pool === null ? [] : [pool];
}

/** The pools of the ceiling spot over a desk: its top, the floor before it, and the wall behind it. */
function spotPools(desk: Slab, floors: readonly Slab[]): LightPool[] {
  const middle = {
    x: (desk.left + desk.right) / 2,
    z: (desk.back + desk.front) / 2,
  };
  const pools = [
    poolOnTop(desk, middle, {
      width: (desk.right - desk.left) * SPOT_DESK_SHARE,
      depth: (desk.front - desk.back) * SPOT_DESK_SHARE,
    }),
  ];
  const floor = slabUnder(floors, {
    x: middle.x,
    y: desk.top,
    z: desk.front,
  });
  if (floor !== undefined) {
    pools.push(
      poolOnTop(
        floor,
        { x: middle.x, z: desk.front + SPOT_FLOOR_OFFSET },
        SPOT_FLOOR_POOL,
        FLOOR_POOL_OPTIONS,
      ),
    );
    if (desk.back - BACK_WALL_Z < WALL_REACH) {
      pools.push(poolOnWall(floor, middle.x, SPOT_WALL_POOL));
    }
  }
  return pools.filter((pool): pool is LightPool => pool !== null);
}

/**
 * Every pool of the lit fixtures of the content: the lamps of the props, and
 * a ceiling spot over each desk. The list does not depend on the time; the
 * scene shows it only while the lamps are lit.
 */
export function lightPoolsOf(
  content: Pick<SceneContent, "boxes" | "props">,
): LightPool[] {
  const floors = content.boxes
    .filter(({ tone }) => tone === "floor")
    .map(slabOf);
  const desks = content.boxes.filter(isDeskTop).map(slabOf);
  const lampPools = content.props.flatMap(({ kind, base }) => {
    if (kind === "lamp-shade") return floorLampPools(base, floors);
    if (kind === "desk-lamp-shade") return deskLampPools(base, desks);
    return [];
  });
  return [...lampPools, ...desks.flatMap((desk) => spotPools(desk, floors))];
}
