// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  lookOf,
  type LaptopState,
} from "../../assets/characters/character-eyes";
import {
  characterKindOf,
  type CharacterKind,
} from "../../assets/characters/character-kind";
import type { Building, Desk, Floor } from "../building";
import type { FloorRows } from "../desk-focus";
import {
  CEO_FLOOR_COLUMNS,
  columnsIn,
  floorLayout,
  isFloorPinned,
  memberRows,
} from "../floor-layout";
import {
  CELL_ANCHOR_CSS,
  CELL_SIZE_CSS,
  CROP_BOX,
  CSS_PX_PER_ART_UNIT,
  SLEEP_SIGN_BOX,
  SLEEP_SIGN_SIZE_CSS,
} from "./character-atlas";
import {
  box,
  floorFurnishing,
  PROP_SIZES,
  wallFurnishing,
  type MemberArea,
  type RoomFrame,
  type ScenePropPlacement,
} from "./room-furniture";
import type { SceneTone } from "./scene-colors";

/*
 * The building of the Isometric style in world units. x runs to the right, y
 * up, and z toward the viewer; a floor's back wall stands at z = 0. The camera
 * looks from the front and above at one fixed angle without perspective
 * (0051/A2), so the map from the world to the screen is affine: `project`
 * gives it, and `viewMatrix` hands the same numbers to the canvas, so a desk
 * button lies on its drawn desk without reading pixels back. One world unit
 * across is one CSS px; heights and depths shrink by the angle.
 */

/** The angle of the view down from the horizontal; the design copy fixes it. */
const PITCH_RADIANS = (30 * Math.PI) / 180;
const HEIGHT_TO_SCREEN = Math.cos(PITCH_RADIANS);
const DEPTH_TO_SCREEN = Math.sin(PITCH_RADIANS);

/** One desk column: the widest plate, 140 CSS px, and a gap. */
export const ISOMETRIC_COLUMN_WIDTH = 144;
/** The office of the floor's lead, beside the desks when the room is wide. */
const OFFICE_WIDTH = 176;
const ROOM_PADDING = 12;
const FLOOR_GAP = 20;

const WALL_HEIGHT = 70;
const WALL_THICKNESS = 6;
const SLAB_HEIGHT = 20;
/** The caption of a floor stands below its slab, on the view background. */
const CAPTION_SPACE_PX = 21;
const GLASS_HEIGHT = 46;
const GLASS_THICKNESS = 2;
const RAIL_SIZE = 3;
const CARPET_THICKNESS = 1;

export const DESK_SIZE = { width: 84, height: 24, depth: 40 } as const;
/**
 * A character is an upright picture of one atlas cell: as wide as the cell,
 * as tall as the cell on screen, and thin. It stands with the bottom of its
 * body on `home`; the rest of the cell hangs below it, behind the desk.
 */
export const CHARACTER_SIZE = {
  width: CELL_SIZE_CSS.width,
  height: CELL_SIZE_CSS.height / HEIGHT_TO_SCREEN,
  depth: 2,
} as const;
export const CHARACTER_SINK =
  (CELL_SIZE_CSS.height - CELL_ANCHOR_CSS.y) / HEIGHT_TO_SCREEN;
const CHARACTER_GAP = 2;
const SHADOW_THICKNESS = 1;
const SHADOW_OVERHANG = 8;
const LAPTOP_WIDTH = 30;
const LAPTOP_OPEN_HEIGHT = 4;
const LAPTOP_CLOSED_HEIGHT = 2;
const LAPTOP_DEPTH = 14;
/** From the desk front to the front of the laptop on it. */
const LAPTOP_INSET = 6;
const SCREEN_GLOW_HEIGHT = 0.5;
const SCREEN_GLOW_DEPTH = 4;
const SCREEN_GLOW_INSET = 2;
/** Room for the breathing of a character beyond its box, in world units. */
const DEPTH_MARGIN = 4;
/** The depth range of a building without floors, which draws nothing. */
export const EMPTY_DEPTH: DepthRange = { near: 1, far: -1 };
/** The highest a character rises in its bob, in CSS px on screen (0032/A11). */
export const BOB_LIFT_PX = 2;

/** From the back wall to the back of the first character. */
const BACK_GAP = 40;
/** From one row of desks to the next, in world depth. */
const ROW_DEPTH = 264;
/** Below the front row: the plate, 34 CSS px, and a gap, on screen. */
const FRONT_SPACE_PX = 48;
const FRONT_GAP = FRONT_SPACE_PX / DEPTH_TO_SCREEN;
const FIRST_DESK_FRONT =
  BACK_GAP + CHARACTER_SIZE.depth + CHARACTER_GAP + DESK_SIZE.depth;

export interface WorldPoint {
  x: number;
  y: number;
  z: number;
}

export interface ScreenPoint {
  x: number;
  y: number;
}

/** A box on screen, in CSS px from the top left of the building. */
export interface ScreenBox {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** An axis-aligned box of the scene, by its centre and size. */
export interface SceneBox {
  tone: SceneTone;
  center: WorldPoint;
  size: WorldPoint;
}

/**
 * One desk with an agent. `home` is where its character stands, the centre of
 * the character's base; the scene keeps the character's own position apart
 * from the seat, so that it can move away from it later (0051/D6). `artBox`
 * holds the projected desk and character together, with the character's
 * highest pose, so a pointer on any part of either reaches the desk.
 */
export interface IsometricDesk {
  desk: Desk;
  floorId: string;
  /** The row on its floor, from the back; rows in front cover rows behind. */
  row: number;
  home: WorldPoint;
  artBox: ScreenBox;
}

export interface IsometricFloor {
  floor: Floor;
  /** The floor's box on screen: from the top of its wall to its slab. */
  top: number;
  height: number;
  /** The room's left edge and width on screen. */
  left: number;
  width: number;
  isPinned: boolean;
  /** The top of the floor in front of the wall, where a note can stand. */
  groundTop: number;
  desks: IsometricDesk[];
}

/** The nearest and farthest view depth of the building, for the depth test. */
export interface DepthRange {
  near: number;
  far: number;
}

export interface IsometricLayout {
  floors: IsometricFloor[];
  desks: IsometricDesk[];
  boxes: SceneBox[];
  props: ScenePropPlacement[];
  /** The rows that the desk keys follow, per floor with desks (0005/FR-008). */
  rows: FloorRows[];
  /** The building's height on screen. */
  height: number;
  /** The height of the pinned CEO floor on screen, or 0 when none is pinned. */
  pinnedHeight: number;
  depth: DepthRange;
}

/** The character of one desk: where it stands is its own, apart from the seat (0051/D6). */
export interface SceneCharacter {
  agentId: string;
  kind: CharacterKind;
  status: string;
  home: WorldPoint;
}

/** What the scene draws: everything else of the building is HTML over it. */
export interface SceneContent {
  boxes: readonly SceneBox[];
  props: readonly ScenePropPlacement[];
  characters: readonly SceneCharacter[];
  depth: DepthRange;
}

export interface IsometricLayoutInput {
  building: Building;
  /** The width the building may take, in CSS px. */
  width: number;
  /** The height of the area in which the floors scroll, in CSS px. */
  floorAreaHeight: number;
}

/** A rise of `px` CSS px on screen, in world height. */
export function liftToWorld(px: number): number {
  return px / HEIGHT_TO_SCREEN;
}

/** Where a point of the world shows, in CSS px from the top left of the building. */
export function project(point: WorldPoint): ScreenPoint {
  return {
    x: point.x,
    y: -point.y * HEIGHT_TO_SCREEN + point.z * DEPTH_TO_SCREEN,
  };
}

/** How far a point lies toward the viewer; larger is nearer. */
function viewDepth(point: Pick<WorldPoint, "y" | "z">): number {
  return point.y * DEPTH_TO_SCREEN + point.z * HEIGHT_TO_SCREEN;
}

/** The part of the building that the canvas shows, in CSS px. */
export interface ViewWindow {
  top: number;
  width: number;
  height: number;
}

type MatrixRow = [number, number, number, number];
export type MatrixRows = [MatrixRow, MatrixRow, MatrixRow, MatrixRow];

/**
 * The camera matrix that maps a world point to the clip space of a canvas
 * showing `view`: the same map as `project`, with the depth range mapped so
 * that nearer points win the depth test.
 */
export function viewMatrix(view: ViewWindow, depth: DepthRange): MatrixRows {
  const { top, width, height } = view;
  const range = depth.near - depth.far;
  return [
    [2 / width, 0, 0, -1],
    [
      0,
      (2 * HEIGHT_TO_SCREEN) / height,
      (-2 * DEPTH_TO_SCREEN) / height,
      1 + (2 * top) / height,
    ],
    [
      0,
      (-2 * DEPTH_TO_SCREEN) / range,
      (-2 * HEIGHT_TO_SCREEN) / range,
      1 + (2 * depth.far) / range,
    ],
    [0, 0, 0, 1],
  ];
}

/** The eight corners of a box. */
export function boxCorners(center: WorldPoint, size: WorldPoint): WorldPoint[] {
  const corners: WorldPoint[] = [];
  for (const dx of [-0.5, 0.5]) {
    for (const dy of [-0.5, 0.5]) {
      for (const dz of [-0.5, 0.5]) {
        corners.push({
          x: center.x + dx * size.x,
          y: center.y + dy * size.y,
          z: center.z + dz * size.z,
        });
      }
    }
  }
  return corners;
}

/** The smallest screen box that holds the projection of every point. */
export function screenBoundsOf(points: readonly WorldPoint[]): ScreenBox {
  const projected = points.map(project);
  const xs = projected.map((point) => point.x);
  const ys = projected.map((point) => point.y);
  const left = Math.min(...xs);
  const top = Math.min(...ys);
  return {
    left,
    top,
    width: Math.max(...xs) - left,
    height: Math.max(...ys) - top,
  };
}

/** The desk box whose front edge is centred on `x` at depth `deskFront`. */
export function deskBoxAt(
  x: number,
  floorY: number,
  deskFront: number,
): Omit<SceneBox, "tone"> {
  return {
    center: {
      x,
      y: floorY + DESK_SIZE.height / 2,
      z: deskFront - DESK_SIZE.depth / 2,
    },
    size: { x: DESK_SIZE.width, y: DESK_SIZE.height, z: DESK_SIZE.depth },
  };
}

/** Where the character of the desk at `deskFront` stands: behind the desk. */
function homeAt(x: number, floorY: number, deskFront: number): WorldPoint {
  return {
    x,
    y: floorY,
    z: deskFront - DESK_SIZE.depth - CHARACTER_GAP - CHARACTER_SIZE.depth / 2,
  };
}

/** The character's picture standing on `home`, raised by `liftPx` on screen. */
export function characterQuadAt(
  home: WorldPoint,
  liftPx: number,
): Omit<SceneBox, "tone"> {
  const bottom = home.y - CHARACTER_SINK + liftToWorld(liftPx);
  return {
    center: {
      x: home.x,
      y: bottom + CHARACTER_SIZE.height / 2,
      z: home.z,
    },
    size: {
      x: CHARACTER_SIZE.width,
      y: CHARACTER_SIZE.height,
      z: CHARACTER_SIZE.depth,
    },
  };
}

/** The sleep sign stands just in front of its character. */
const SIGN_IN_FRONT = 1;

/**
 * The sleep sign of the character on `home`: where the art draws it beside the
 * head, raised with the character by `liftPx` and on its own by `signLiftPx`.
 */
export function sleepSignQuadAt(
  home: WorldPoint,
  liftPx: number,
  signLiftPx: number,
): Omit<SceneBox, "tone"> {
  const character = characterQuadAt(home, liftPx);
  const characterLeft = character.center.x - character.size.x / 2;
  const characterTop = character.center.y + character.size.y / 2;
  const offsetLeft = (SLEEP_SIGN_BOX.x - CROP_BOX.x) * CSS_PX_PER_ART_UNIT;
  const offsetTop = (SLEEP_SIGN_BOX.y - CROP_BOX.y) * CSS_PX_PER_ART_UNIT;
  const height = liftToWorld(SLEEP_SIGN_SIZE_CSS.height);
  return {
    center: {
      x: characterLeft + offsetLeft + SLEEP_SIGN_SIZE_CSS.width / 2,
      y:
        characterTop -
        liftToWorld(offsetTop) -
        height / 2 +
        liftToWorld(signLiftPx),
      z: home.z + SIGN_IN_FRONT,
    },
    size: { x: SLEEP_SIGN_SIZE_CSS.width, y: height, z: CHARACTER_SIZE.depth },
  };
}

/** The space the character takes in every pose: resting and at the top of its bob. */
export function characterBoxAt(home: WorldPoint): Omit<SceneBox, "tone"> {
  const resting = characterQuadAt(home, 0);
  const lift = liftToWorld(BOB_LIFT_PX);
  return {
    center: { ...resting.center, y: resting.center.y + lift / 2 },
    size: { ...resting.size, y: resting.size.y + lift },
  };
}

function artBoxOf(x: number, floorY: number, deskFront: number): ScreenBox {
  const desk = deskBoxAt(x, floorY, deskFront);
  const character = characterBoxAt(homeAt(x, floorY, deskFront));
  return screenBoundsOf([
    ...boxCorners(desk.center, desk.size),
    ...boxCorners(character.center, character.size),
  ]);
}

/**
 * How a floor's desks sit: the lead office beside the member rows when both
 * fit, else as the row at the back; the CEO floor is compact and keeps its
 * office as the back row; the No team floor has no office.
 */
interface FloorPlan {
  roomWidth: number;
  officeWidth: number;
  isOfficeBeside: boolean;
  hasOffice: boolean;
  columns: number;
  memberRows: string[][];
  firstMemberRow: number;
}

function floorPlanOf(floor: Floor, width: number): FloorPlan {
  const memberIds = floor.others.map((desk) => desk.agentId);
  const hasOffice = floor.kind !== "no-team";
  const isCeo = floor.kind === "ceo";
  const roomWidth = isCeo
    ? Math.min(
        width,
        CEO_FLOOR_COLUMNS * ISOMETRIC_COLUMN_WIDTH + 2 * ROOM_PADDING,
      )
    : width;
  const inside = roomWidth - 2 * ROOM_PADDING;
  const isOfficeBeside =
    hasOffice && !isCeo && inside >= OFFICE_WIDTH + ISOMETRIC_COLUMN_WIDTH;
  const officeWidth = isOfficeBeside ? OFFICE_WIDTH : inside;
  const columns = Math.min(
    columnsIn(
      isOfficeBeside ? inside - OFFICE_WIDTH : inside,
      ISOMETRIC_COLUMN_WIDTH,
    ),
    isCeo ? CEO_FLOOR_COLUMNS : Number.POSITIVE_INFINITY,
  );
  return {
    roomWidth,
    officeWidth,
    isOfficeBeside,
    hasOffice,
    columns,
    memberRows: memberRows(memberIds, columns),
    firstMemberRow: hasOffice && !isOfficeBeside ? 1 : 0,
  };
}

function roomDepthOf(plan: FloorPlan): number {
  const rowCount = Math.max(1, plan.firstMemberRow + plan.memberRows.length);
  return FIRST_DESK_FRONT + (rowCount - 1) * ROW_DEPTH + FRONT_GAP;
}

function roomHeightOf(roomDepth: number): number {
  return (
    (WALL_HEIGHT + SLAB_HEIGHT) * HEIGHT_TO_SCREEN + roomDepth * DEPTH_TO_SCREEN
  );
}

function deskFrontOf(row: number): number {
  return FIRST_DESK_FRONT + row * ROW_DEPTH;
}

/** The world height of a floor whose wall top shows at `top` on screen. */
function floorYOf(top: number): number {
  return -top / HEIGHT_TO_SCREEN - WALL_HEIGHT;
}

/** The slab under the floor and the back wall. */
function shellBoxes(room: RoomFrame): SceneBox[] {
  return [
    box(
      "floor",
      { x: room.left, y: room.floorY - SLAB_HEIGHT, z: 0 },
      { x: room.right, y: room.floorY, z: room.depth },
    ),
    box(
      "wall",
      { x: room.left, y: room.floorY, z: -WALL_THICKNESS },
      { x: room.right, y: room.wallTop, z: 0 },
    ),
  ];
}

/**
 * The lead office: a carpet, with a glass wall and a frame rail at its side
 * when it lies beside the member rows, else a low rail at its front, which
 * leaves the lead's desk in view.
 */
function officeBoxes(
  plan: FloorPlan,
  room: RoomFrame,
  officeLeft: number,
): SceneBox[] {
  if (!plan.hasOffice) return [];
  const { floorY } = room;
  const officeRight = officeLeft + plan.officeWidth;
  const officeFront = plan.isOfficeBeside
    ? room.depth
    : deskFrontOf(0) + FRONT_GAP / 2;
  const carpet = box(
    "carpet",
    { x: officeLeft, y: floorY, z: 0 },
    { x: officeRight, y: floorY + CARPET_THICKNESS, z: officeFront },
  );
  if (!plan.isOfficeBeside) {
    return [
      carpet,
      box(
        "frame",
        { x: officeLeft, y: floorY, z: officeFront - RAIL_SIZE },
        { x: officeRight, y: floorY + RAIL_SIZE, z: officeFront },
      ),
    ];
  }
  const wallLeft = officeRight - GLASS_THICKNESS;
  const glassTop = floorY + GLASS_HEIGHT;
  return [
    carpet,
    box(
      "glass",
      { x: wallLeft, y: floorY, z: 0 },
      { x: officeRight, y: glassTop, z: officeFront },
    ),
    box(
      "frame",
      { x: wallLeft, y: glassTop, z: 0 },
      { x: officeRight, y: glassTop + RAIL_SIZE, z: officeFront },
    ),
  ];
}

/**
 * The laptop on a desk, as the design copy draws it: a low dark slab whose
 * screen glows at its back while the agent works, and a thinner one when it
 * is closed.
 */
function laptopBoxes(
  x: number,
  deskTop: number,
  deskFront: number,
  laptop: LaptopState,
): SceneBox[] {
  const left = x - LAPTOP_WIDTH / 2;
  const right = x + LAPTOP_WIDTH / 2;
  const front = deskFront - LAPTOP_INSET;
  const back = front - LAPTOP_DEPTH;
  const top =
    deskTop + (laptop === "closed" ? LAPTOP_CLOSED_HEIGHT : LAPTOP_OPEN_HEIGHT);
  const slab = box(
    "laptop",
    { x: left, y: deskTop, z: back },
    { x: right, y: top, z: front },
  );
  if (laptop !== "lit") return [slab];
  const glow = box(
    "screen-lit",
    { x: left + SCREEN_GLOW_INSET, y: top, z: back + SCREEN_GLOW_INSET },
    {
      x: right - SCREEN_GLOW_INSET,
      y: top + SCREEN_GLOW_HEIGHT,
      z: back + SCREEN_GLOW_INSET + SCREEN_GLOW_DEPTH,
    },
  );
  return [slab, glow];
}

function deskBoxes(
  x: number,
  floorY: number,
  deskFront: number,
  desk: Desk | null,
): SceneBox[] {
  const deskBox = deskBoxAt(x, floorY, deskFront);
  const shadowWidth = DESK_SIZE.width + 2 * SHADOW_OVERHANG;
  const shadowDepth = DESK_SIZE.depth + 2 * SHADOW_OVERHANG;
  const shadow: SceneBox = {
    tone: "shadow",
    center: {
      x,
      y: floorY + CARPET_THICKNESS + SHADOW_THICKNESS / 2,
      z: deskBox.center.z,
    },
    size: { x: shadowWidth, y: SHADOW_THICKNESS, z: shadowDepth },
  };
  const laptop =
    desk === null
      ? []
      : laptopBoxes(
          x,
          floorY + DESK_SIZE.height,
          deskFront,
          lookOf(desk.agent.status).laptop,
        );
  return [shadow, { tone: "desk", ...deskBox }, ...laptop];
}

/** The space of the member desks, from the back of their characters to their front row. */
function memberAreaOf(
  plan: FloorPlan,
  room: RoomFrame,
  membersLeft: number,
): MemberArea | null {
  if (plan.memberRows.length === 0) return null;
  const lastRow = plan.firstMemberRow + plan.memberRows.length - 1;
  return {
    floorLeft: plan.isOfficeBeside ? membersLeft : room.left,
    left: membersLeft,
    right: membersLeft + plan.columns * ISOMETRIC_COLUMN_WIDTH,
    back: deskFrontOf(plan.firstMemberRow) - FIRST_DESK_FRONT + BACK_GAP,
    front: deskFrontOf(lastRow),
  };
}

interface PlacedFloor {
  floor: IsometricFloor;
  boxes: SceneBox[];
  props: ScenePropPlacement[];
  rows: FloorRows;
}

function placeFloor(
  floor: Floor,
  plan: FloorPlan,
  top: number,
  left: number,
  isPinned: boolean,
): PlacedFloor {
  const floorY = floorYOf(top);
  const room: RoomFrame = {
    left,
    right: left + plan.roomWidth,
    floorY,
    wallTop: floorY + WALL_HEIGHT,
    depth: roomDepthOf(plan),
  };
  const officeLeft = left + ROOM_PADDING;
  const membersLeft = plan.isOfficeBeside
    ? officeLeft + plan.officeWidth
    : officeLeft;
  const choice = {
    hasPicture: floor.kind === "team",
    hasShelf: floor.kind !== "no-team",
  };
  const wall = wallFurnishing(room, choice);
  const ground = floorFurnishing(room, memberAreaOf(plan, room, membersLeft));
  const desks: IsometricDesk[] = [];
  const boxes = [
    ...shellBoxes(room),
    ...wall.boxes,
    ...ground.boxes,
    ...officeBoxes(plan, room, officeLeft),
  ];

  const placeDesk = (desk: Desk | null, x: number, row: number) => {
    const deskFront = deskFrontOf(row);
    boxes.push(...deskBoxes(x, floorY, deskFront, desk));
    if (desk === null) return;
    desks.push({
      desk,
      floorId: floor.id,
      row,
      home: homeAt(x, floorY, deskFront),
      artBox: artBoxOf(x, floorY, deskFront),
    });
  };

  if (plan.hasOffice) {
    placeDesk(floor.lead, officeLeft + plan.officeWidth / 2, 0);
  }
  const deskById = new Map(floor.others.map((desk) => [desk.agentId, desk]));
  plan.memberRows.forEach((rowIds, rowIndex) => {
    rowIds.forEach((agentId, column) => {
      const x = membersLeft + (column + 0.5) * ISOMETRIC_COLUMN_WIDTH;
      placeDesk(
        deskById.get(agentId) ?? null,
        x,
        plan.firstMemberRow + rowIndex,
      );
    });
  });

  const lead = floor.lead === null ? [] : [[floor.lead.agentId]];
  const wallBottom = top + WALL_HEIGHT * HEIGHT_TO_SCREEN;
  return {
    floor: {
      floor,
      top,
      height: roomHeightOf(room.depth) + CAPTION_SPACE_PX,
      left,
      width: plan.roomWidth,
      isPinned,
      groundTop: wallBottom,
      desks,
    },
    boxes,
    props: [...wall.props, ...ground.props],
    rows: [...lead, ...plan.memberRows],
  };
}

/** The space a prop takes, from its size, standing on its base. */
function propBoxOf(prop: ScenePropPlacement): Omit<SceneBox, "tone"> {
  const size = PROP_SIZES[prop.kind];
  return {
    center: { x: prop.base.x, y: prop.base.y + size.y / 2, z: prop.base.z },
    size,
  };
}

function depthRangeOf(placed: readonly PlacedFloor[]): DepthRange {
  const sceneBoxes = placed.flatMap(({ boxes, props, floor }) => [
    ...boxes,
    ...props.map(propBoxOf),
    ...floor.desks.map(({ home }) => characterBoxAt(home)),
  ]);
  const depths = sceneBoxes
    .flatMap(({ center, size }) => boxCorners(center, size))
    .map(viewDepth);
  return {
    near: Math.max(...depths) + DEPTH_MARGIN,
    far: Math.min(...depths) - DEPTH_MARGIN,
  };
}

/**
 * The Isometric building for a width: floors from the top in the order of the
 * Flat style, each a room with its back wall, its office, and its desks in
 * rows from the back, wrapping so that nothing reaches past `width`.
 */
export function isometricLayout(input: IsometricLayoutInput): IsometricLayout {
  const { building, width, floorAreaHeight } = input;
  const flat = floorLayout({ regionWidth: width, floorAreaHeight });
  const placed: PlacedFloor[] = [];
  let top = 0;
  for (const floor of building.floors) {
    const plan = floorPlanOf(floor, width);
    const left = (width - plan.roomWidth) / 2;
    const isPinned = isFloorPinned(flat, floor);
    const floorPlaced = placeFloor(floor, plan, top, left, isPinned);
    placed.push(floorPlaced);
    top += floorPlaced.floor.height + FLOOR_GAP;
  }
  const pinned = placed.find(({ floor }) => floor.isPinned);
  return {
    floors: placed.map(({ floor }) => floor),
    desks: placed.flatMap(({ floor }) => floor.desks),
    boxes: placed.flatMap(({ boxes }) => boxes),
    props: placed.flatMap(({ props }) => props),
    rows: placed.map(({ rows }) => rows).filter((rows) => rows.length > 0),
    height: Math.max(0, top - FLOOR_GAP),
    pinnedHeight: pinned === undefined ? 0 : pinned.floor.height,
    depth: placed.length === 0 ? EMPTY_DEPTH : depthRangeOf(placed),
  };
}

/** The part of the layout that the scene draws. */
export function sceneContentOf(layout: IsometricLayout): SceneContent {
  return {
    boxes: layout.boxes,
    props: layout.props,
    characters: layout.desks.map(({ desk, home }) => ({
      agentId: desk.agentId,
      kind: characterKindOf(desk.agent.command),
      status: desk.agent.status,
      home,
    })),
    depth: layout.depth,
  };
}

/**
 * A text that changes only when the drawing changes. The building is built
 * again on changes that the scene does not draw, such as the wait times of
 * Needs you, the signs, or a selection, and those must draw no frame
 * (0051/FR-007).
 */
export function sceneContentKey(content: SceneContent): string {
  return JSON.stringify(content);
}
