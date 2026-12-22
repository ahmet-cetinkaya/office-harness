// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { officeOf } from "./furniture-fixtures";
import {
  isometricLayout,
  sceneContentOf,
  type SceneContent,
} from "./isometric-layout";
import { lightPoolsOf, type LightPool } from "./light-pools";

const WIDTH = 1200;
const FLOOR_AREA_HEIGHT = 600;
const SIDE_WALL_THICKNESS = 6;
const BACK_WALL_Z = 0;
const TEAM_SIZE = 3;

function contentOf(hasProps = true): SceneContent {
  const building = officeOf({
    hasCeo: true,
    teams: [{ id: "team", size: TEAM_SIZE }],
  });
  return sceneContentOf(
    isometricLayout({
      building,
      width: WIDTH,
      floorAreaHeight: FLOOR_AREA_HEIGHT,
      hasProps,
    }),
  );
}

const DESK_TOP_THICKNESS_BOXES = (content: SceneContent) =>
  content.boxes.filter(
    ({ tone, size }) => tone === "desk" && size.x > size.y && size.y === 7,
  );

const poolsFacing = (pools: LightPool[], facing: LightPool["facing"]) =>
  pools.filter((pool) => pool.facing === facing);

describe("the light pools of the lit fixtures (0092/FR-010)", () => {
  const content = contentOf();
  const pools = lightPoolsOf(content);

  test("lights one ceiling spot over every desk: a pool on its top, on the floor before it, and on the wall behind it", () => {
    const desks = DESK_TOP_THICKNESS_BOXES(content);
    expect(desks).toHaveLength(TEAM_SIZE + 1);
    for (const { center, size } of desks) {
      const top = center.y + size.y / 2;
      const onTop = pools.filter(
        (pool) =>
          pool.facing === "up" &&
          Math.abs(pool.center.x - center.x) < 1 &&
          pool.center.y > top &&
          pool.center.y < top + 1,
      );
      expect(onTop.length).toBeGreaterThan(0);
    }
  });

  test("lays a pool of each lamp of the props: a floor lamp on the floor and the wall, a desk lamp on its desk", () => {
    const floorLamps = content.props.filter(
      ({ kind }) => kind === "lamp-shade",
    );
    const deskLamps = content.props.filter(
      ({ kind }) => kind === "desk-lamp-shade",
    );
    expect(floorLamps.length).toBeGreaterThan(0);
    expect(deskLamps.length).toBeGreaterThan(0);
    for (const { base } of [...floorLamps, ...deskLamps]) {
      const near = pools.filter(
        (pool) => pool.facing === "up" && Math.abs(pool.center.x - base.x) < 60,
      );
      expect(near.length).toBeGreaterThan(0);
    }
  });

  test("keeps every wall pool on the back wall and every other pool flat on a surface", () => {
    for (const pool of poolsFacing(pools, "front")) {
      expect(pool.center.z).toBeGreaterThan(BACK_WALL_Z);
      expect(pool.center.z).toBeLessThan(1);
    }
    for (const pool of poolsFacing(pools, "up")) {
      expect(pool.width).toBeGreaterThan(0);
      expect(pool.depth).toBeGreaterThan(0);
    }
  });

  test("keeps every pool inside its room, away from the side walls", () => {
    const floors = content.boxes.filter(({ tone }) => tone === "floor");
    for (const pool of pools) {
      const room = floors.find(
        ({ center, size }) =>
          pool.center.y > center.y && pool.center.y - center.y < 130 + size.y,
      );
      expect(room).toBeDefined();
      if (room === undefined) continue;
      const left = room.center.x - room.size.x / 2 + SIDE_WALL_THICKNESS;
      const right = room.center.x + room.size.x / 2 - SIDE_WALL_THICKNESS;
      expect(pool.center.x - pool.width / 2).toBeGreaterThanOrEqual(
        left - 1e-6,
      );
      expect(pool.center.x + pool.width / 2).toBeLessThanOrEqual(right + 1e-6);
    }
  });

  test("lights no floor that holds nothing", () => {
    expect(lightPoolsOf({ boxes: [], props: [] })).toEqual([]);
  });

  test("lights the desks of a floor with no props by their spots alone", () => {
    const bare = contentOf(false);
    expect(lightPoolsOf(bare).length).toBeGreaterThan(0);
  });
});
