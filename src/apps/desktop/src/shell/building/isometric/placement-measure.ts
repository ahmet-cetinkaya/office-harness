// SPDX-License-Identifier: AGPL-3.0-or-later

import { CEO_FLOOR_COLUMNS } from "../floor-layout";
import { CEO_PIN_MIN_HEIGHT } from "../../layout-mode";
import { slotsOf, usableSubPositionCount } from "./arrangement";
import { officeOf, type OfficeSeed } from "./furniture-fixtures";
import type { RoomKind } from "./furniture-kinds";
import {
  floorViewAt,
  isometricLayout,
  placementFrameOf,
  propObstaclesOf,
  type IsometricFloor,
  type IsometricLayout,
  type SceneBox,
} from "./isometric-layout";
import type { PlacementFrame, PropObstacles } from "./prop-placement";
import type { RoomFrame } from "./room-furniture";

/*
 * What the room props of a floor are judged against, measured on the real
 * layout (0064/T5, T12a). The sweeps and the script that makes the fit table
 * read it, so both see the placement the app does.
 */

export const AREA = CEO_PIN_MIN_HEIGHT - 1;
/** The building is at most this wide, and the view keeps this much padding. */
const REGION_CAP = 1152;
const VIEW_PADDING = 24;
/** The widest building width of 1, 2, 3, 4, and 5 desk columns (research R1). */
export const WIDEST_WIDTH_PER_COLUMNS = [407, 599, 791, 983, 1128] as const;
export const TEAM_SIZES = Array.from({ length: 14 }, (_, index) => index + 1);
export const FLOOR_TYPES = ["team", "ceo", "no-team"] as const;
export type FloorType = (typeof FLOOR_TYPES)[number];

export function buildingWidthOf(region: number): number {
  return Math.min(region, REGION_CAP) - VIEW_PADDING;
}

export function layoutOf(
  seed: OfficeSeed,
  width: number,
  hasProps = true,
): IsometricLayout {
  return isometricLayout({
    building: officeOf(seed),
    width,
    floorAreaHeight: AREA,
    hasProps,
  });
}

/** An office whose only floor of `type` holds `deskCount` desks. */
export function seedOfType(type: FloorType, deskCount: number): OfficeSeed {
  if (type === "team") return { teams: [{ id: "alpha", size: deskCount }] };
  if (type === "ceo") return { hasCeo: true, temps: deskCount - 1 };
  return { looseAgents: deskCount };
}

export function floorBoxesOf(
  layout: IsometricLayout,
  floor: IsometricFloor,
): SceneBox[] {
  const views = layout.floors.map(({ view }) => view);
  return layout.boxes.filter(
    ({ center }) => floorViewAt(views, center.y) === floor.view,
  );
}

export function floorOfKind(
  layout: IsometricLayout,
  kind: IsometricFloor["floor"]["kind"],
): IsometricFloor {
  return layout.floors.find(({ floor }) => floor.kind === kind)!;
}

/** The desk columns of a floor that a width of `columns` columns gives it. */
export function columnsOf(floor: IsometricFloor, columns: number): number {
  return floor.floor.kind === "ceo"
    ? Math.min(columns, CEO_FLOOR_COLUMNS)
    : columns;
}

/** The room of a floor in world units, from its slab and its back wall. */
export function roomOf(
  floor: IsometricFloor,
  boxes: readonly SceneBox[],
): RoomFrame {
  const slab = boxes.find(({ tone }) => tone === "floor")!;
  const backWall = boxes.find(({ tone }) => tone === "wall")!;
  return {
    left: floor.left,
    right: floor.left + floor.width,
    floorY: slab.center.y + slab.size.y / 2,
    wallTop: backWall.center.y + backWall.size.y / 2,
    depth: slab.center.z + slab.size.z / 2,
  };
}

export interface Placement {
  frame: PlacementFrame;
  obstacles: PropObstacles;
}

/** What the room props of a floor of a layout without props are judged against. */
export function placementOf(
  layout: IsometricLayout,
  floor: IsometricFloor,
  columns: number,
): Placement {
  const views = layout.floors.map(({ view }) => view);
  const boxes = floorBoxesOf(layout, floor);
  const instanced = layout.props.filter(
    ({ base }) => floorViewAt(views, base.y) === floor.view,
  );
  const frame = placementFrameOf(roomOf(floor, boxes), columns, floor.view);
  return { frame, obstacles: propObstaclesOf(floor, boxes, instanced, frame) };
}

export interface CapacitySpot {
  /** The slot without its sub-position. */
  slot: string;
  kind: RoomKind;
  /** The slot as an arrangement names it, with its sub-position. */
  spot: string;
}

/** Every kind of the capacity of every slot of the floor, at every sub-position of the slot. */
export function capacitySpotsOf(
  floor: IsometricFloor,
  columns: number,
): CapacitySpot[] {
  const input = {
    floorKey: floor.floor.id,
    columns,
    deskCount: floor.desks.length,
  };
  const { leadSlot, floorSlots, leadMiddleSlot } = slotsOf(input);
  const slots = [leadSlot, ...floorSlots, leadMiddleSlot].flatMap(
    (slot) => slot ?? [],
  );
  return slots.flatMap(({ name, kinds }) => {
    const count = usableSubPositionCount(input, name);
    const names = Array.from({ length: count }, (_, position) =>
      count > 1 ? `${name}/${position}` : name,
    );
    return names.flatMap((spot) =>
      kinds.map((kind) => ({ slot: name, kind, spot })),
    );
  });
}
