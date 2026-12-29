// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  lookOf,
  type LaptopState,
} from "../../assets/characters/character-eyes";
import {
  characterKindOf,
  type CharacterKind,
} from "../../assets/characters/character-kind";
import type { Building, Desk, Floor, ProjectGroup } from "../building";
import type { FloorRows } from "../desk-focus";
import {
  CEO_FLOOR_COLUMNS,
  columnsIn,
  floorLayout,
  isFloorPinned,
  memberRows,
} from "../floor-layout";
import {
  BODY_BOX,
  CELL_ANCHOR_CSS,
  CELL_SIZE_CSS,
  CROP_BOX,
  CSS_PX_PER_ART_UNIT,
  EYES_BOX,
  SLEEP_SIGN_BOX,
  type ArtBox,
} from "./character-atlas";
import { arrangementOf } from "./arrangement";
import { chairAt, deskFurniture } from "./desk-furniture";
import {
  deskPropPartsOf,
  deskPropSetKey,
  deskPropSetOf,
  type DeskProp,
} from "./desk-props";
import {
  createBuildCache,
  endFurnishingBuild,
  furnitureFor,
} from "./furnishing-cache";
import type { CorkBoard } from "./cork-boards";
import type { NameBoard } from "./name-boards";
import {
  placeRoomProps,
  placeWallBoard,
  relocatedRoomProps,
  roomPropPlacesOf,
  verdictOf,
  type PlacedRoomProp,
  type PlacementFrame,
  type PlacementVerdict,
  type PropObstacles,
} from "./prop-placement";
import {
  box,
  floorFurnishing,
  hasHighBoard,
  PROP_SIZES,
  STRIP_TOP_GAP,
  wallFurnishing,
  type LeadRoomCorner,
  type MemberArea,
  type Furnishing,
  type FurnishingChoice,
  type RoomFrame,
  type ScenePropPlacement,
  type BoardStrip,
  type WallEnds,
} from "./room-furniture";
import { propPartsOf, WALL_BOARD_FRONT, WALL_BOARD_RIM } from "./room-props";
import type { SceneTone } from "./scene-colors";

/*
 * The building of the Isometric style in world units. x runs to the right, y
 * up, and z toward the viewer; a floor's back wall stands at z = 0. The camera
 * looks from the front and above at one fixed angle: `project` gives that map,
 * `viewMatrix` hands the same numbers to the canvas, and each floor is then
 * drawn in its own perspective (`projectInFloor`, 0051/A2 as changed), so a
 * desk button lies on its drawn desk without reading pixels back. One world
 * unit across is one CSS px; heights and depths shrink by the angle.
 */

/** The angle of the view down from the horizontal; the design copy fixes it. */
const PITCH_RADIANS = (30 * Math.PI) / 180;
/** How much of a world height and of a world depth shows on screen at that angle. */
export const HEIGHT_TO_SCREEN = Math.cos(PITCH_RADIANS);
export const DEPTH_TO_SCREEN = Math.sin(PITCH_RADIANS);
/**
 * Each floor is seen in perspective from its own eye, so the view of a floor
 * does not change while the building scrolls (0051/A2, as changed). The foot
 * of the back wall shrinks by this much and every nearer part by less. A
 * smaller value gives a stronger perspective.
 */
export const BACK_WALL_SHRINK = 0.75;

/** One desk column on screen: the widest plate with its ring, 142 CSS px, and a gap. */
export const ISOMETRIC_COLUMN_WIDTH = 144;
/**
 * The world width of a desk column: even at the back wall it shows a column
 * wide, so the plates of one row never share their width.
 */
const COLUMN_WORLD_WIDTH = ISOMETRIC_COLUMN_WIDTH / BACK_WALL_SHRINK;
const ROOM_PADDING = 12;
const FLOOR_GAP = 20;

/**
 * The ground under the floors of a project (0114/FR-001), in CSS px: its
 * header stands above the first floor and the sign that can rise over it, in
 * line with the captions, and its sides lie in the padding of the view, so no
 * floor gets narrower.
 */
const FRAME_HEADER_HEIGHT_PX = 20;
const FRAME_HEADER_TOP_PX = 8;
const FRAME_HEADER_INSET_PX = 20;
const FRAME_HEAD_PX = 34;
const FRAME_FOOT_PX = 10;
const FRAME_OUTSET_PX = 10;

const WALL_HEIGHT = 70;
/** A back wall with a name board or a cork board is higher, so that no head reaches up to them. */
const HIGH_WALL_HEIGHT = 146;
const WALL_THICKNESS = 6;
const SLAB_HEIGHT = 20;
/** The caption of a floor stands below its slab, on the view background. */
const CAPTION_SPACE_PX = 21;
export const GLASS_HEIGHT = 46;
export const GLASS_THICKNESS = 2;
const RAIL_SIZE = 3;
/** The door of a lead room in the corner: an opening at the front of its side wall. */
export const DOOR_WIDTH = 90;
const CARPET_THICKNESS = 1;

export const DESK_SIZE = { width: 84, height: 24, depth: 40 } as const;
/**
 * The frame of a character: the crop box of the art, upright, as wide and as
 * tall on screen as the 2D art draws it, and thin. It stands with the
 * bottom of the body on `home`; the rest of the box hangs below, behind the
 * desk. The solid mascot stands in it, and its eyes and sleep sign stand
 * where the art draws them (0051/D19).
 */
export const CHARACTER_SIZE = {
  width: CELL_SIZE_CSS.width,
  height: CELL_SIZE_CSS.height / HEIGHT_TO_SCREEN,
  depth: 2,
} as const;
const CHARACTER_SINK =
  (CELL_SIZE_CSS.height - CELL_ANCHOR_CSS.y) / HEIGHT_TO_SCREEN;
/** The solid mascot: the body of the art on screen, and this deep behind its face. */
export const MASCOT_SIZE = {
  width: BODY_BOX.width * CSS_PX_PER_ART_UNIT,
  height: (BODY_BOX.height * CSS_PX_PER_ART_UNIT) / HEIGHT_TO_SCREEN,
  depth: 20,
} as const;
const CHARACTER_GAP = 2;
const SHADOW_THICKNESS = 1;
const SHADOW_OVERHANG = 8;
/** Room for the breathing of a character beyond its box, in world units. */
const DEPTH_MARGIN = 4;
/** The depth range of a building without floors, which draws nothing. */
export const EMPTY_DEPTH: DepthRange = { near: 1, far: -1 };
/** The highest a character rises in its bob, in CSS px on screen (0032/A11). */
export const BOB_LIFT_PX = 2;
/** How much a breathing character grows, from its base. */
export const BREATHE_SCALE = 1.03;
/** How far the sleep sign rises in its drift, in CSS px on screen. */
export const DRIFT_LIFT_PX = 2;

/** From the back wall to the back of the first character. */
const BACK_GAP = 40;
/**
 * From one row of desks to the next on screen at the back wall: room for the
 * art and the plate of a desk above the desk in front.
 */
const ROW_SPACING_PX = 132;
const ROW_DEPTH = ROW_SPACING_PX / DEPTH_TO_SCREEN / BACK_WALL_SHRINK;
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
  /** The top falls from the back of the box to the foot of its front. */
  isSlope?: true;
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
  /** The key of the desk props this desk draws, empty when it draws none. */
  propsKey: string;
}

/**
 * The perspective of one floor, seen from an eye `eyeDistance` before the
 * plane at view depth `near`: its parts shrink toward `aim`, the point that
 * the eye looks straight at, by how far they lie behind that plane. Lines
 * into the depth meet above `aim`, as in a photograph taken from above.
 * `bottom` is the lowest world height of the floor, which tells its parts
 * apart from those of the floor below.
 */
export interface FloorView {
  bottom: number;
  aim: WorldPoint;
  near: number;
  eyeDistance: number;
}

export interface IsometricFloor {
  floor: Floor;
  /** The floor's box on screen: from the top of its wall to its caption. */
  top: number;
  height: number;
  /** The room's left edge and width on screen, which its drawing stays inside. */
  left: number;
  width: number;
  isPinned: boolean;
  /** Where the floor meets the back wall, on screen: a note stands there. */
  groundTop: number;
  /** Where a note stands on screen: the left end of the back wall, past a lead room. */
  backLeft: number;
  sign: FloorSign;
  /** Where the lead's plate would stand in an empty lead office; null on every other floor. */
  emptyLeadPlate: ScreenBox | null;
  view: FloorView;
  desks: IsometricDesk[];
  /** What the overlay and the scene can use on screen, whatever the state (0064/D3). */
  reservedPlaces: ReservedPlace[];
  /** The room props of the floor with their state; empty while props are hidden (0064/D7). */
  roomProps: PlacedRoomProp[];
  /**
   * The wall board in place of the second window strip, or left out (0064/D12);
   * null where the back wall holds fewer than 2 strips, or while props are hidden.
   */
  wallBoard: PlacedRoomProp | null;
  /** The cork of the cork board, or null where the wall has none (0115/FR-002). */
  cork: Omit<SceneBox, "tone"> | null;
  /** Where the view shows the cork, or null without one. */
  corkBox: ScreenBox | null;
}

export type ReservedPlaceKind =
  | "plate"
  | "needs-you-sign"
  | "selected-mark"
  | "focus-mark"
  | "sleep-sign"
  | "mascot"
  | "floor-sign"
  | "floor-note";

/**
 * A place on screen that a prop must stay clear of: the largest place that
 * `kind` takes in any state. `agentId` names the desk it belongs to, or is
 * null for a place of the floor.
 */
export interface ReservedPlace {
  kind: ReservedPlaceKind;
  agentId: string | null;
  box: ScreenBox;
}

/** Where the floor sign stands, in CSS px. */
export interface FloorSign {
  /** From the floor's top; a negative top lifts the sign above the back wall. */
  top: number;
  height: number;
  /** The sign's left edge on screen, or its middle WHILE `isCentered`. */
  x: number;
  isCentered: boolean;
  /** The widest the sign may be; a longer name ends in an ellipsis. */
  maxWidth: number;
}

/** The nearest and farthest view depth of the building, for the depth test. */
export interface DepthRange {
  near: number;
  far: number;
}

/** The ground under the floors of one project, on screen (0114/FR-001). */
export interface ProjectFrame {
  id: string;
  label: string;
  box: ScreenBox;
  /** The line at the top of the box that the label may fill. */
  header: ScreenBox;
}

export interface IsometricLayout {
  floors: IsometricFloor[];
  projectFrames: ProjectFrame[];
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
  nameBoards: readonly NameBoard[];
  corkBoards: readonly CorkBoard[];
  depth: DepthRange;
  floorViews: readonly FloorView[];
}

export interface IsometricLayoutInput {
  building: Building;
  /** The width the building may take, in CSS px. */
  width: number;
  /** The height of the area in which the floors scroll, in CSS px. */
  floorAreaHeight: number;
  /** Whether the floors hold room props; tests hide them (0064/A14). Default true. */
  hasProps?: boolean;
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

/** How much a point shrinks in its floor's perspective: 1 in the eye's plane. */
export function shrinkIn(view: FloorView, point: WorldPoint): number {
  const behind = view.near - viewDepth(point);
  return view.eyeDistance / (view.eyeDistance + behind);
}

/**
 * Where a point of a floor shows in the floor's perspective. The scene's
 * shaders apply the same shrink after the camera matrix (`floor-perspective`).
 */
export function projectInFloor(
  view: FloorView,
  point: WorldPoint,
): ScreenPoint {
  const flat = project(point);
  const aim = project(view.aim);
  const shrink = shrinkIn(view, point);
  return {
    x: aim.x + (flat.x - aim.x) * shrink,
    y: aim.y + (flat.y - aim.y) * shrink,
  };
}

/**
 * The eye of a floor looks from before the middle of its room toward the back
 * wall, at the height of the side walls, so a higher back wall changes no place
 * inside the room. The eye's plane touches
 * the top front edge of the side walls, the nearest part of the room, so
 * every part shrinks and the drawing stays inside the room's box. The eye
 * stands as far back as makes the foot of the back wall shrink by
 * `BACK_WALL_SHRINK`, so a deep room and a shallow one look alike.
 */
function floorViewOf(room: RoomFrame): FloorView {
  const near = viewDepth({ y: room.sideWallTop, z: room.depth });
  const backWallFoot = near - viewDepth({ y: room.floorY, z: 0 });
  return {
    bottom: room.floorY - SLAB_HEIGHT,
    aim: { x: (room.left + room.right) / 2, y: room.sideWallTop, z: 0 },
    near,
    eyeDistance: (backWallFoot * BACK_WALL_SHRINK) / (1 - BACK_WALL_SHRINK),
  };
}

/**
 * The perspective of the floor that a part at world height `y` belongs to:
 * the floors run from the top, so it is the first whose bottom is below `y`.
 */
export function floorViewAt(
  views: readonly FloorView[],
  y: number,
): FloorView | undefined {
  return views.find((view) => view.bottom <= y);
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

/** The smallest screen box that holds every point in its floor's perspective. */
export function screenBoundsOf(
  view: FloorView,
  points: readonly WorldPoint[],
): ScreenBox {
  const projected = points.map((point) => projectInFloor(view, point));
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

/** The frame of the character standing on `home`, raised by `liftPx` on screen. */
function characterFrameAt(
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

/** The eyes stand on the face, and the sleep sign a little in front of it. */
const EYES_IN_FRONT = 0.5;
const SIGN_IN_FRONT = 1;
/** The names stand a little in front of the board that they are written on. */
const NAMES_IN_FRONT = 0.25;

/**
 * A picture that the art draws in `box`, as an upright quad where it stands in
 * the frame of the character on `home`, raised with the character by `liftPx`.
 */
function pictureInFrame(
  home: WorldPoint,
  liftPx: number,
  box: ArtBox,
  inFront: number,
): Omit<SceneBox, "tone"> {
  const frame = characterFrameAt(home, liftPx);
  const frameLeft = frame.center.x - frame.size.x / 2;
  const frameTop = frame.center.y + frame.size.y / 2;
  const width = box.width * CSS_PX_PER_ART_UNIT;
  const height = liftToWorld(box.height * CSS_PX_PER_ART_UNIT);
  const offsetTop = liftToWorld((box.y - CROP_BOX.y) * CSS_PX_PER_ART_UNIT);
  return {
    center: {
      x: frameLeft + (box.x - CROP_BOX.x) * CSS_PX_PER_ART_UNIT + width / 2,
      y: frameTop - offsetTop - height / 2,
      z: home.z + inFront,
    },
    size: { x: width, y: height, z: CHARACTER_SIZE.depth },
  };
}

/** The eyes of the character on `home`, where the art draws them on the face. */
export function eyesQuadAt(
  home: WorldPoint,
  liftPx: number,
): Omit<SceneBox, "tone"> {
  return pictureInFrame(home, liftPx, EYES_BOX, EYES_IN_FRONT);
}

/**
 * The sleep sign of the character on `home`: where the art draws it beside the
 * head, raised with the character by `liftPx` and on its own by `signLiftPx`.
 */
export function sleepSignQuadAt(
  home: WorldPoint,
  liftPx: number,
  signLiftPx: number,
): Omit<SceneBox, "tone"> {
  const sign = pictureInFrame(home, liftPx, SLEEP_SIGN_BOX, SIGN_IN_FRONT);
  return {
    ...sign,
    center: { ...sign.center, y: sign.center.y + liftToWorld(signLiftPx) },
  };
}

/**
 * The space the character takes in every pose: its frame, resting and at the
 * top of its bob, from its face back to the middle of the mascot, where the
 * features of its head stand.
 */
export function characterBoxAt(home: WorldPoint): Omit<SceneBox, "tone"> {
  const resting = characterFrameAt(home, 0);
  const lift = liftToWorld(BOB_LIFT_PX);
  const front = resting.center.z + resting.size.z / 2;
  const back = home.z - MASCOT_SIZE.depth / 2;
  return {
    center: {
      ...resting.center,
      y: resting.center.y + lift / 2,
      z: (front + back) / 2,
    },
    size: { ...resting.size, y: resting.size.y + lift, z: front - back },
  };
}

function artBoxOf(
  x: number,
  floorY: number,
  deskFront: number,
  view: FloorView,
): ScreenBox {
  const desk = deskBoxAt(x, floorY, deskFront);
  const character = characterBoxAt(homeAt(x, floorY, deskFront));
  return screenBoundsOf(view, [
    ...boxCorners(desk.center, desk.size),
    ...boxCorners(character.center, character.size),
  ]);
}

/**
 * How a floor's desks sit. Every team floor has the lead office as a room in
 * its back left corner, the same on every floor: one desk column wide and as
 * deep as the back row with the lead's plate. The member desks fill the rest
 * of the grid in reading order: the back row beside the room, then the rows
 * in front, under the room too (0051/FR-002); a floor one column wide has
 * them all in front. The compact CEO floor has the office as the row at the
 * back; the No team floor has no office.
 */
interface FloorPlan {
  roomWidth: number;
  officeWidth: number;
  isCornerRoom: boolean;
  hasOffice: boolean;
  columns: number;
  /** How many member desks stand in the back row beside the corner room. */
  seatsBesideRoom: number;
  memberRows: string[][];
  firstMemberRow: number;
}

/** The member desks in rows of `columns`, the first row short by the seats taken by the room. */
function rowsAroundCornerRoom(
  agentIds: readonly string[],
  columns: number,
  seatsBesideRoom: number,
): string[][] {
  const besideRoom = agentIds.slice(0, seatsBesideRoom);
  if (besideRoom.length === 0) return memberRows(agentIds, columns);
  return [besideRoom, ...memberRows(agentIds.slice(seatsBesideRoom), columns)];
}

function floorPlanOf(floor: Floor, width: number): FloorPlan {
  const memberIds = floor.others.map((desk) => desk.agentId);
  const hasOffice = floor.kind !== "no-team";
  const isCeo = floor.kind === "ceo";
  const roomWidth = isCeo
    ? Math.min(width, CEO_FLOOR_COLUMNS * COLUMN_WORLD_WIDTH + 2 * ROOM_PADDING)
    : width;
  const inside = roomWidth - 2 * ROOM_PADDING;
  const columns = Math.min(
    columnsIn(inside, COLUMN_WORLD_WIDTH),
    isCeo ? CEO_FLOOR_COLUMNS : Number.POSITIVE_INFINITY,
  );
  const isCornerRoom = hasOffice && !isCeo;
  const seatsBesideRoom = isCornerRoom ? columns - 1 : 0;
  return {
    roomWidth,
    officeWidth: isCornerRoom ? COLUMN_WORLD_WIDTH : inside,
    isCornerRoom,
    hasOffice,
    columns,
    seatsBesideRoom,
    memberRows: isCornerRoom
      ? rowsAroundCornerRoom(memberIds, columns, seatsBesideRoom)
      : memberRows(memberIds, columns),
    firstMemberRow: hasOffice && seatsBesideRoom === 0 ? 1 : 0,
  };
}

/** The first column of a member row: the back row starts past a corner room. */
function firstColumnOf(plan: FloorPlan, memberRow: number): number {
  return plan.seatsBesideRoom > 0 && memberRow === 0 ? 1 : 0;
}

/** The rows of desks for the keys: the lead first, in the back row with the members beside a corner room. */
function keyRowsOf(plan: FloorPlan, leadId: string | null): string[][] {
  const leadRow = leadId === null ? [] : [leadId];
  if (plan.seatsBesideRoom === 0) {
    return leadId === null ? plan.memberRows : [leadRow, ...plan.memberRows];
  }
  const [besideRoom = [], ...frontRows] = plan.memberRows;
  const backRow = [...leadRow, ...besideRoom];
  return backRow.length === 0 ? frontRows : [backRow, ...frontRows];
}

/** The floor depth that its rows need, and at least room for a corner room with floor in front of it. */
function roomDepthOf(plan: FloorPlan): number {
  const rowCount = Math.max(1, plan.firstMemberRow + plan.memberRows.length);
  const rowsDepth = FIRST_DESK_FRONT + (rowCount - 1) * ROW_DEPTH + FRONT_GAP;
  if (!plan.isCornerRoom) return rowsDepth;
  return Math.max(rowsDepth, CORNER_ROOM_FRONT + FLOOR_BEFORE_CORNER_ROOM);
}

function deskFrontOf(row: number): number {
  return FIRST_DESK_FRONT + row * ROW_DEPTH;
}

/** The room whose back wall shows its top at `top` on screen. */
function roomFrameOf(
  walls: WallEnds,
  top: number,
  backWallHeight: number,
  depth: number,
): RoomFrame {
  const roomAt = (floorY: number): RoomFrame => ({
    ...walls,
    floorY,
    wallTop: floorY + backWallHeight,
    sideWallTop: floorY + WALL_HEIGHT,
    depth,
  });
  const atZero = roomAt(0);
  const topAtZero = projectInFloor(floorViewOf(atZero), {
    x: 0,
    y: atZero.wallTop,
    z: 0,
  }).y;
  return roomAt((topAtZero - top) / HEIGHT_TO_SCREEN);
}

/** On each side wall, the part that rises to a raised back wall, so that wall meets wall. */
function sideWallSlopes(room: RoomFrame): SceneBox[] {
  if (room.wallTop === room.sideWallTop) return [];
  return [room.left, room.right - WALL_THICKNESS].map((x) => ({
    ...box(
      "wall",
      { x, y: room.sideWallTop, z: 0 },
      { x: x + WALL_THICKNESS, y: room.wallTop, z: room.depth },
    ),
    isSlope: true,
  }));
}

/** The slab under the floor, the back wall, and the two side walls. */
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
    box(
      "wall",
      { x: room.left, y: room.floorY, z: 0 },
      { x: room.left + WALL_THICKNESS, y: room.sideWallTop, z: room.depth },
    ),
    box(
      "wall",
      { x: room.right - WALL_THICKNESS, y: room.floorY, z: 0 },
      { x: room.right, y: room.sideWallTop, z: room.depth },
    ),
    ...sideWallSlopes(room),
  ];
}

/** The front of the lead office across the back row: half way to the next row. */
const OFFICE_FRONT = FIRST_DESK_FRONT + FRONT_GAP / 2;
/** The front wall of a lead room in the corner stands past the lead's plate. */
const PLATE_CLEARANCE = 24;
const CORNER_ROOM_FRONT = FIRST_DESK_FRONT + FRONT_GAP + PLATE_CLEARANCE;
/** The floor that a floor of one row keeps in front of its corner room. */
const FLOOR_BEFORE_CORNER_ROOM = FRONT_GAP / 2;

/**
 * The lead room in the corner of the grid that starts at `gridLeft`, if the
 * floor has one: from the floor's left wall to the first column's end.
 */
function leadRoomOf(
  plan: FloorPlan,
  room: WallEnds,
  gridLeft: number,
): LeadRoomCorner | null {
  if (!plan.isCornerRoom) return null;
  const left = room.left + WALL_THICKNESS;
  const right = gridLeft + plan.officeWidth;
  return {
    left,
    right,
    middle: (left + right - GLASS_THICKNESS) / 2,
    front: CORNER_ROOM_FRONT,
  };
}

/** The floor sign in the view: its height, and its inset from the floor's top left. */
const SIGN_HEIGHT_PX = 22;
const SIGN_INSET_PX = 12;
/** Between the sign over a lead room and the top of the room's window. */
const SIGN_WINDOW_GAP_PX = 2;

/**
 * The floor sign. Over a lead room it stands centred above the room's window,
 * on the top of the back wall, so that it covers no window; elsewhere it
 * hangs at the top left of the back wall, before the windows.
 */
function floorSignOf(
  room: RoomFrame,
  view: FloorView,
  top: number,
  leadRoom: LeadRoomCorner | null,
): FloorSign {
  const floorLeft = room.left + SIGN_INSET_PX;
  const floorRight = room.right - SIGN_INSET_PX;
  if (leadRoom === null) {
    return {
      top: SIGN_INSET_PX,
      height: SIGN_HEIGHT_PX,
      x: floorLeft,
      isCentered: false,
      maxWidth: floorRight - floorLeft,
    };
  }
  const windowTop = projectInFloor(view, {
    x: leadRoom.middle,
    y: room.sideWallTop - STRIP_TOP_GAP,
    z: 0,
  });
  // On a raised wall the windows beside the room hang as high as the sign.
  const isBesideWindows = room.wallTop > room.sideWallTop;
  const signEnd = isBesideWindows
    ? projectInFloor(view, { x: leadRoom.right, y: room.sideWallTop, z: 0 }).x
    : floorRight;
  const halfWidth = Math.min(windowTop.x - floorLeft, signEnd - windowTop.x);
  return {
    top: windowTop.y - top - SIGN_WINDOW_GAP_PX - SIGN_HEIGHT_PX,
    height: SIGN_HEIGHT_PX,
    x: windowTop.x,
    isCentered: true,
    maxWidth: 2 * halfWidth,
  };
}

/**
 * The walls of a lead room in the corner: glass to its right and at its front
 * in a frame of rails at the top and the foot, with a post at the corner, and
 * a door at the front of the right wall, where the first member desk stands.
 */
function cornerRoomWalls(
  room: RoomFrame,
  leadRoom: LeadRoomCorner,
): SceneBox[] {
  const { floorY } = room;
  const { left: roomLeft, right: roomRight, front } = leadRoom;
  const sideWall = roomRight - GLASS_THICKNESS;
  const glassFoot = floorY + RAIL_SIZE;
  const glassTop = floorY + GLASS_HEIGHT;
  const railTop = glassTop + RAIL_SIZE;
  const railBack = front - RAIL_SIZE;
  const doorBack = railBack - DOOR_WIDTH;
  const post = (z: number) =>
    box(
      "frame",
      { x: roomRight - RAIL_SIZE, y: glassFoot, z: z - RAIL_SIZE },
      { x: roomRight, y: glassTop, z },
    );
  return [
    box(
      "glass",
      { x: sideWall, y: glassFoot, z: 0 },
      { x: roomRight, y: glassTop, z: doorBack - RAIL_SIZE },
    ),
    box(
      "glass",
      { x: roomLeft, y: glassFoot, z: front - GLASS_THICKNESS },
      { x: roomRight - RAIL_SIZE, y: glassTop, z: front },
    ),
    box(
      "frame",
      { x: sideWall, y: glassTop, z: 0 },
      { x: roomRight, y: railTop, z: railBack },
    ),
    box(
      "frame",
      { x: roomLeft, y: glassTop, z: railBack },
      { x: roomRight, y: railTop, z: front },
    ),
    box(
      "frame",
      { x: sideWall, y: floorY, z: 0 },
      { x: roomRight, y: glassFoot, z: doorBack },
    ),
    box(
      "frame",
      { x: roomLeft, y: floorY, z: railBack },
      { x: roomRight, y: glassFoot, z: front },
    ),
    post(doorBack),
    post(front),
  ];
}

function officeCarpet(
  room: RoomFrame,
  [left, right]: readonly number[],
  front: number,
): SceneBox {
  return box(
    "carpet",
    { x: left, y: room.floorY, z: 0 },
    { x: right, y: room.floorY + CARPET_THICKNESS, z: front },
  );
}

/**
 * The lead office: a carpet, as a walled room in the corner, else across the
 * back row with a low rail at its front, which leaves the lead's desk in view.
 */
function officeBoxes(
  plan: FloorPlan,
  room: RoomFrame,
  gridLeft: number,
  leadRoom: LeadRoomCorner | null,
): SceneBox[] {
  if (!plan.hasOffice) return [];
  if (leadRoom !== null) {
    return [
      officeCarpet(room, [leadRoom.left, leadRoom.right], leadRoom.front),
      ...cornerRoomWalls(room, leadRoom),
    ];
  }
  const { floorY } = room;
  const officeRight = gridLeft + plan.officeWidth;
  return [
    officeCarpet(room, [gridLeft, officeRight], OFFICE_FRONT),
    box(
      "frame",
      { x: gridLeft, y: floorY, z: OFFICE_FRONT - RAIL_SIZE },
      { x: officeRight, y: floorY + RAIL_SIZE, z: OFFICE_FRONT },
    ),
  ];
}

/** The state of the laptop on a desk, or null at an empty desk. */
function laptopOf(desk: Desk | null): LaptopState | null {
  return desk === null ? null : lookOf(desk.agent.status).laptop;
}

/**
 * The laptop that placement assumes on an occupied desk: the largest state
 * (lit, with its glow), so no prop changes with an agent's status (0064/D3,
 * 0051/FR-008).
 */
export const LARGEST_LAPTOP: LaptopState = "lit";

/** The boxes and the round shapes of one desk, its props included. */
interface DeskParts {
  boxes: SceneBox[];
  shapes: ScenePropPlacement[];
  /** The text of the props that were built, for the desk's `data-desk-props`. */
  propsKey: string;
}

function deskBoxes(
  x: number,
  floorY: number,
  deskFront: number,
  laptop: LaptopState | null,
  props: readonly DeskProp[],
): DeskParts {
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
  const home = homeAt(x, floorY, deskFront);
  const propParts = deskPropPartsOf(props, deskBox);
  return {
    boxes: [
      shadow,
      ...deskFurniture(deskBox, laptop, propParts.boxes),
      ...chairAt({ ...home, z: home.z - CHARACTER_SIZE.depth / 2 }),
    ],
    shapes: propParts.shapes,
    propsKey: propParts.builtKey,
  };
}

/** The props of a desk and the text that names them, empty when it has none. */
interface DeskPropChoice {
  props: readonly DeskProp[];
  key: string;
}

const NO_DESK_PROPS: DeskPropChoice = { props: [], key: "" };

// A rebuild that changes no desk, such as a wait time of Needs you, reuses
// the prop choice of each agent and the parts of each desk (0064/OD-17).
const deskPropChoices = createBuildCache<DeskPropChoice>();
const deskParts = createBuildCache<DeskParts>();

/** The props of the desk of an agent; an empty desk shows none (0064/OD-10). */
function deskPropChoiceOf(
  desk: Desk | null,
  hasProps: boolean,
): DeskPropChoice {
  if (desk === null || !hasProps) return NO_DESK_PROPS;
  return deskPropChoices.valueFor(desk.agentId, () => {
    const props = deskPropSetOf(desk.agentId);
    return { props, key: deskPropSetKey(props) };
  });
}

/** `deskBoxes`, kept by every input it reads. */
function cachedDeskBoxes(
  x: number,
  floorY: number,
  deskFront: number,
  laptop: LaptopState | null,
  choice: DeskPropChoice,
): DeskParts {
  const key = [x, floorY, deskFront, laptop ?? "", choice.key].join("|");
  return deskParts.valueFor(key, () =>
    deskBoxes(x, floorY, deskFront, laptop, choice.props),
  );
}

/** The space of the member desks, from the back of their characters to their front row. */
function memberAreaOf(
  plan: FloorPlan,
  gridLeft: number,
  leadRoom: LeadRoomCorner | null,
): MemberArea | null {
  if (plan.memberRows.length === 0) return null;
  const lastRow = plan.firstMemberRow + plan.memberRows.length - 1;
  return {
    left: gridLeft,
    right: gridLeft + plan.columns * COLUMN_WORLD_WIDTH,
    back: deskFrontOf(plan.firstMemberRow) - FIRST_DESK_FRONT + BACK_GAP,
    front: deskFrontOf(lastRow),
    leadRoom: plan.seatsBesideRoom > 0 ? leadRoom : null,
  };
}

/*
 * The sizes of the overlay, in CSS px. The components keep them as Tailwind
 * classes (`desk.svelte`) and as a local inset (`isometric-building.svelte`);
 * an e2e probe fails when a class and its constant drift apart (0064/OD-16).
 */
/** `px-[3px]` and `py-1` of the desk button. */
const DESK_BUTTON_PADDING_X_PX = 3;
const DESK_BUTTON_PADDING_Y_PX = 4;
/** `max-w-35` and `min-w-24` of the desk button. */
const DESK_BUTTON_MAX_WIDTH_PX = 140;
const DESK_BUTTON_MIN_WIDTH_PX = 96;
/** `gap-0.5` between the art and the plate. */
const ART_PLATE_GAP_PX = 2;
/** `h-[34px]` and `min-w-[91px]` of the plate. */
const PLATE_HEIGHT_PX = 34;
const PLATE_MIN_WIDTH_PX = 91;
/** The plate fills the button's content box at the most. */
const PLATE_MAX_WIDTH_PX =
  DESK_BUTTON_MAX_WIDTH_PX - 2 * DESK_BUTTON_PADDING_X_PX;
/** `border` and `px-2` of the plate, and `leading-4` of its lines. */
const PLATE_BORDER_PX = 1;
const PLATE_PADDING_X_PX = 8;
const PLATE_LINE_HEIGHT_PX = 16;
/** `outline-2 outline-offset-2` of the Needs you ring around the plate. */
const NEEDS_YOU_RING_OUTSET_PX = 4;
/** `h-5 w-5` and `-right-3` of the Needs you sign over the art. */
const NEEDS_YOU_SIGN_SIZE_PX = 20;
const NEEDS_YOU_SIGN_OUTSET_PX = 12;
/** `h-3 w-3` of the selected mark in the plate. */
const SELECTED_MARK_SIZE_PX = 12;
/** The focus mark of `app.css`: 2 px wide, set off by 2 px. */
export const FOCUS_MARK_WIDTH_PX = 2;
export const FOCUS_MARK_OFFSET_PX = 2;
/** The note's distance from the back wall's left end and from the ground. */
export const NOTE_INSET_PX = 12;
/**
 * The width the note may take, which the building view sets as its maximum
 * width. The longest note text, which says that the CEO is outside the
 * project choice, is 318.4 px wide on the font measured here, and a text
 * wider than this wraps.
 */
export const NOTE_LONGEST_WIDTH_PX = 320;
/** The height of one line of the note (20.1 px measured). */
const NOTE_TEXT_HEIGHT_PX = 21;
/**
 * The lines the place of the note holds. The note wraps at its maximum
 * width, and 2 lines hold the longest text on a font up to about twice as
 * wide as the one measured.
 */
const NOTE_MAX_LINES = 2;

function centerXOf(box: ScreenBox): number {
  return box.left + box.width / 2;
}

function plateTopOf(art: ScreenBox): number {
  return art.top + art.height + ART_PLATE_GAP_PX;
}

/** The plate in its widest state, with the room of its Needs you ring. */
function plateBoxOf(art: ScreenBox): ScreenBox {
  return {
    left: centerXOf(art) - PLATE_MAX_WIDTH_PX / 2 - NEEDS_YOU_RING_OUTSET_PX,
    top: plateTopOf(art) - NEEDS_YOU_RING_OUTSET_PX,
    width: PLATE_MAX_WIDTH_PX + 2 * NEEDS_YOU_RING_OUTSET_PX,
    height: PLATE_HEIGHT_PX + 2 * NEEDS_YOU_RING_OUTSET_PX,
  };
}

function needsYouSignBoxOf(art: ScreenBox): ScreenBox {
  return {
    left:
      art.left + art.width + NEEDS_YOU_SIGN_OUTSET_PX - NEEDS_YOU_SIGN_SIZE_PX,
    top: art.top,
    width: NEEDS_YOU_SIGN_SIZE_PX,
    height: NEEDS_YOU_SIGN_SIZE_PX,
  };
}

/** The mark stands at the left of the plate, which is as wide as its text needs. */
function selectedMarkBoxOf(art: ScreenBox): ScreenBox {
  const inset = PLATE_BORDER_PX + PLATE_PADDING_X_PX;
  const widest = centerXOf(art) - PLATE_MAX_WIDTH_PX / 2 + inset;
  const narrowest = centerXOf(art) - PLATE_MIN_WIDTH_PX / 2 + inset;
  return {
    left: widest,
    top:
      plateTopOf(art) +
      PLATE_BORDER_PX +
      (PLATE_LINE_HEIGHT_PX - SELECTED_MARK_SIZE_PX) / 2,
    width: narrowest - widest + SELECTED_MARK_SIZE_PX,
    height: SELECTED_MARK_SIZE_PX,
  };
}

/**
 * The four bands of the focus mark around the desk button, from the narrowest
 * button to the widest, so that one box holds the mark at any width.
 */
function focusMarkBoxesOf(art: ScreenBox): ScreenBox[] {
  const reach = FOCUS_MARK_OFFSET_PX + FOCUS_MARK_WIDTH_PX;
  const center = centerXOf(art);
  const widest = DESK_BUTTON_MAX_WIDTH_PX / 2;
  const narrowest = DESK_BUTTON_MIN_WIDTH_PX / 2;
  const buttonTop = art.top - DESK_BUTTON_PADDING_Y_PX;
  const buttonBottom =
    plateTopOf(art) + PLATE_HEIGHT_PX + DESK_BUTTON_PADDING_Y_PX;
  const sideBand = (left: number): ScreenBox => ({
    left,
    top: buttonTop - reach,
    width: widest - narrowest + FOCUS_MARK_WIDTH_PX,
    height: buttonBottom - buttonTop + 2 * reach,
  });
  const crossBand = (top: number): ScreenBox => ({
    left: center - widest - reach,
    top,
    width: 2 * (widest + reach),
    height: FOCUS_MARK_WIDTH_PX,
  });
  return [
    sideBand(center - widest - reach),
    sideBand(center + narrowest + FOCUS_MARK_OFFSET_PX),
    crossBand(buttonTop - reach),
    crossBand(buttonBottom + FOCUS_MARK_OFFSET_PX),
  ];
}

/** The sleep sign at rest and at the top of its drift, on a character at rest and at the top of its bob. */
function sleepSignBoxOf(view: FloorView, home: WorldPoint): ScreenBox {
  const quads = [0, BOB_LIFT_PX].flatMap((liftPx) =>
    [0, DRIFT_LIFT_PX].map((signLiftPx) =>
      sleepSignQuadAt(home, liftPx, signLiftPx),
    ),
  );
  return screenBoundsOf(
    view,
    quads.flatMap(({ center, size }) => boxCorners(center, size)),
  );
}

/**
 * The mascot of every kind in every pose: each stays inside the character's
 * box (checked in `mascots.spec.ts`), at rest and at the top of its
 * bob, and a breath grows it from its base.
 */
function mascotBoxOf(view: FloorView, home: WorldPoint): ScreenBox {
  const { center, size } = characterBoxAt(home);
  const grown = (value: number, base: number) =>
    base + (value - base) * BREATHE_SCALE;
  const grownCenter = {
    x: grown(center.x, home.x),
    y: grown(center.y, home.y),
    z: grown(center.z, home.z),
  };
  const grownSize = {
    x: size.x * BREATHE_SCALE,
    y: size.y * BREATHE_SCALE,
    z: size.z * BREATHE_SCALE,
  };
  return screenBoundsOf(view, [
    ...boxCorners(center, size),
    ...boxCorners(grownCenter, grownSize),
  ]);
}

function deskPlacesOf(view: FloorView, placed: IsometricDesk): ReservedPlace[] {
  const { artBox, home } = placed;
  const agentId = placed.desk.agentId;
  return [
    { kind: "plate", agentId, box: plateBoxOf(artBox) },
    { kind: "needs-you-sign", agentId, box: needsYouSignBoxOf(artBox) },
    { kind: "selected-mark", agentId, box: selectedMarkBoxOf(artBox) },
    ...focusMarkBoxesOf(artBox).map((box): ReservedPlace => ({
      kind: "focus-mark",
      agentId,
      box,
    })),
    { kind: "sleep-sign", agentId, box: sleepSignBoxOf(view, home) },
    { kind: "mascot", agentId, box: mascotBoxOf(view, home) },
  ];
}

function floorSignBoxOf(sign: FloorSign, floorTop: number): ScreenBox {
  return {
    left: sign.isCentered ? sign.x - sign.maxWidth / 2 : sign.x,
    top: floorTop + sign.top,
    width: sign.maxWidth,
    height: sign.height,
  };
}

/** The note at its longest text, wrapped to `NOTE_MAX_LINES`. */
function floorNoteBoxOf(groundTop: number, backLeft: number): ScreenBox {
  return {
    left: backLeft + NOTE_INSET_PX,
    top: groundTop + NOTE_INSET_PX,
    width: NOTE_LONGEST_WIDTH_PX,
    height: NOTE_MAX_LINES * NOTE_TEXT_HEIGHT_PX,
  };
}

/**
 * Every place of a floor that the overlay and the scene can use, in every
 * state. Every floor but the No team floor can show a note, and the note
 * comes and goes with the agents and the search, so its place is kept always.
 */
function reservedPlacesOf(floor: IsometricFloor): ReservedPlace[] {
  const places = floor.desks.flatMap((desk) => deskPlacesOf(floor.view, desk));
  places.push({
    kind: "floor-sign",
    agentId: null,
    box: floorSignBoxOf(floor.sign, floor.top),
  });
  if (floor.emptyLeadPlate !== null) {
    places.push({ kind: "plate", agentId: null, box: floor.emptyLeadPlate });
  }
  if (floor.floor.kind === "no-team") return places;
  places.push({
    kind: "floor-note",
    agentId: null,
    box: floorNoteBoxOf(floor.groundTop, floor.backLeft),
  });
  return places;
}

/** Parts that lie under a prop (a prop may stand on them) and so are no obstacle. */
const FLOOR_COVERING_TONES: ReadonlySet<SceneTone> = new Set([
  "floor",
  "plank",
  "rug",
  "carpet",
]);
/** The parts of a desk that a room prop may not cover on screen. */
const DESK_TONES: ReadonlySet<SceneTone> = new Set([
  "desk",
  "laptop",
  "screen-lit",
]);
/** The parts that can stand in front of a prop and hide it. */
const HIDING_TONES: ReadonlySet<SceneTone> = new Set([
  ...DESK_TONES,
  "chair",
  "pot",
]);
/**
 * What stands on the back wall: windows with sills, the picture, and the
 * shelf. The books stand on the shelf, not on the wall, and are no piece.
 */
const WALL_PIECE_TONES: ReadonlySet<SceneTone> = new Set([
  "pane",
  "frame",
  "sill",
  "paper",
]);
/** The deepest a piece on the back wall stands out of it (the shelf, 18 units). */
const WALL_PIECE_MAX_DEPTH = 20;
/** A part whose back face is this near the back wall stands on it. */
const BACK_WALL_TOLERANCE = 1e-6;

function isWallPiece({ tone, center, size }: SceneBox): boolean {
  const isOnBackWall = center.z - size.z / 2 < BACK_WALL_TOLERANCE;
  return (
    WALL_PIECE_TONES.has(tone) && isOnBackWall && size.z <= WALL_PIECE_MAX_DEPTH
  );
}

/** What the key of a floor holds for a desk slot with an agent, and for one with none. */
const OCCUPIED_DESK_KEY = "agent";
const EMPTY_DESK_KEY = "empty";

/** The desks that a floor draws: its office desk, if any, and its member desks, empty or not (0064/OD-10). */
function deskCountOf(plan: FloorPlan): number {
  return (plan.hasOffice ? 1 : 0) + plan.memberRows.flat().length;
}

/** Where the room props of a floor stand and show; exported for the sweeps of 0064/T5. */
export function placementFrameOf(
  room: RoomFrame,
  view: FloorView,
): PlacementFrame {
  return {
    room,
    screenBoxOf: ({ center, size }) =>
      screenBoundsOf(view, boxCorners(center, size)),
    depthOf: ({ center }) => viewDepth(center),
  };
}

/** What a room prop keeps clear of on this floor (0064/D3); exported for the sweeps of 0064/T5. */
export function propObstaclesOf(
  floor: IsometricFloor,
  boxes: readonly SceneBox[],
  instanced: readonly ScenePropPlacement[],
  frame: PlacementFrame,
): PropObstacles {
  const characters = floor.desks.map(({ home }) => characterBoxAt(home));
  const instancedBoxes = instanced.map(propBoxOf);
  return {
    world: [
      ...boxes.filter(({ tone }) => !FLOOR_COVERING_TONES.has(tone)),
      ...instancedBoxes,
      ...characters,
    ],
    screen: [
      ...roomPropPlacesOf(floor.reservedPlaces),
      // A prop beside a desk at a side wall keeps clear of its whole art (0089).
      ...floor.desks.map(({ artBox }) => artBox),
      ...boxes
        .filter((part) => isWallPiece(part) || DESK_TONES.has(part.tone))
        .map(frame.screenBoxOf),
    ],
    hiding: [
      ...boxes.filter(({ tone }) => HIDING_TONES.has(tone)),
      ...instancedBoxes,
      ...characters,
    ],
  };
}

/** The room props of a floor at its columns and desk count, placed or left out. */
function roomPropsOf(
  floor: IsometricFloor,
  plan: FloorPlan,
  frame: PlacementFrame,
  boxes: readonly SceneBox[],
  instanced: readonly ScenePropPlacement[],
): PlacedRoomProp[] {
  const arrangement = arrangementOf({
    floorKey: floor.floor.id,
    columns: plan.columns,
    deskCount: deskCountOf(plan),
  });
  return placeRoomProps(
    arrangement,
    frame,
    propObstaclesOf(floor, boxes, instanced, frame),
  );
}

/** The wall board of a floor, judged against the floor without the strip it would replace (0064/D12). */
function wallBoardOf(
  floor: IsometricFloor,
  frame: PlacementFrame,
  boxes: readonly SceneBox[],
  instanced: readonly ScenePropPlacement[],
  boardStrip: BoardStrip,
): PlacedRoomProp {
  const withoutStrip = boxes.filter((part) => !boardStrip.boxes.includes(part));
  return placeWallBoard(
    boardStrip.board,
    floor.roomProps,
    frame,
    propObstaclesOf(floor, withoutStrip, instanced, frame),
  );
}

/**
 * What decides where the room props of a floor stand, in terms of the floor
 * and never of its height in the building (0064/D8): the floor id, which
 * seeds its arrangement, and its kind; its plan (widths, columns, and the
 * lengths of the rows, which give the desk count and the depth) and its left
 * edge, which the perspective of the floor is aimed from; and whether each
 * desk slot holds an agent, in placing order, since an occupied desk has a
 * laptop and a character and an empty one has neither. A name, a status, or
 * a note changes no place, since a reserved place has the size of the
 * longest text it can hold and placement assumes the largest laptop.
 */
function furnitureKeyOf(
  floor: Floor,
  plan: FloorPlan,
  left: number,
  occupancy: readonly string[],
): string {
  const { memberRows, ...shape } = plan;
  return JSON.stringify([
    floor.id,
    floor.kind,
    shape,
    left,
    memberRows.map((row) => row.length),
    occupancy,
  ]);
}

/** The wall board of an earlier placement, in `boardStrip` of this floor. */
function relocatedWallBoard(
  board: PlacementVerdict | null,
  boardStrip: BoardStrip | null,
): PlacedRoomProp | null {
  if (board === null || boardStrip === null) return null;
  const { kind, slot, isPlaced, isVisible } = board;
  return { kind, slot, box: isPlaced ? boardStrip.board : null, isVisible };
}

/**
 * The boxes and the shapes of a floor with its room props and wall board,
 * which it places and records on `floor` (0064/D2, D12). A board that shows
 * takes the place of the boxes of its window strip; no other box
 * changes. `placementBoxes` are the boxes that placement judges against, with
 * the largest laptop on each occupied desk, and `boxes` are the boxes that
 * are drawn. The placement is kept under `key` (0064/D8).
 */
function furnishFloor(
  floor: IsometricFloor,
  plan: FloorPlan,
  room: RoomFrame,
  boxes: readonly SceneBox[],
  placementBoxes: readonly SceneBox[],
  instanced: readonly ScenePropPlacement[],
  boardStrip: BoardStrip | null,
  key: string,
): Furnishing {
  const frame = placementFrameOf(room, floor.view);
  const placed = furnitureFor(key, () => {
    const roomProps = roomPropsOf(
      floor,
      plan,
      frame,
      placementBoxes,
      instanced,
    );
    floor.roomProps = roomProps;
    const wallBoard =
      boardStrip === null
        ? null
        : wallBoardOf(floor, frame, placementBoxes, instanced, boardStrip);
    return {
      roomProps: roomProps.map(verdictOf),
      wallBoard: wallBoard === null ? null : verdictOf(wallBoard),
    };
  });
  floor.roomProps = relocatedRoomProps(placed.roomProps, frame);
  floor.wallBoard = relocatedWallBoard(placed.wallBoard, boardStrip);
  const isBoardShowing = (floor.wallBoard?.box ?? null) !== null;
  const replaced = isBoardShowing ? (boardStrip?.boxes ?? []) : [];
  const parts = propPartsOf(furnitureOf(floor));
  return {
    boxes: [
      ...boxes.filter((part) => !replaced.includes(part)),
      ...parts.boxes,
    ],
    props: [...instanced, ...parts.shapes],
  };
}

/** The room props of a floor and its wall board, if any: what `data-furniture` lists. */
export function furnitureOf(floor: IsometricFloor): PlacedRoomProp[] {
  return floor.wallBoard === null
    ? floor.roomProps
    : [...floor.roomProps, floor.wallBoard];
}

interface PlacedFloor {
  floor: IsometricFloor;
  boxes: SceneBox[];
  props: ScenePropPlacement[];
  rows: FloorRows;
}

/** The room of a floor, and what decides the pieces on its back wall. */
interface RoomPlan {
  room: RoomFrame;
  choice: FurnishingChoice;
  leadRoom: LeadRoomCorner | null;
  /** The left edge of the first desk column. */
  gridLeft: number;
}

function roomPlanOf(
  floor: Floor,
  plan: FloorPlan,
  top: number,
  left: number,
): RoomPlan {
  const wallEnds: WallEnds = { left, right: left + plan.roomWidth };
  const gridLeft = left + ROOM_PADDING;
  const choice: FurnishingChoice = {
    hasPicture: floor.kind === "team",
    hasShelf: floor.kind !== "no-team",
    hasNameBoard: floor.kind === "team",
  };
  const leadRoom = leadRoomOf(plan, wallEnds, gridLeft);
  // Every team floor of one width has the same wall, so the building is even.
  const wallHeight =
    choice.hasNameBoard && hasHighBoard(wallEnds, choice, leadRoom)
      ? HIGH_WALL_HEIGHT
      : WALL_HEIGHT;
  const room = roomFrameOf(wallEnds, top, wallHeight, roomDepthOf(plan));
  return { room, choice, leadRoom, gridLeft };
}

/** How far the sign of a floor rises over the top of its back wall, in CSS px. */
function signRiseOf(floor: Floor, plan: FloorPlan, left: number): number {
  const { room, leadRoom } = roomPlanOf(floor, plan, 0, left);
  return Math.max(0, -floorSignOf(room, floorViewOf(room), 0, leadRoom).top);
}

function placeFloor(
  floor: Floor,
  plan: FloorPlan,
  top: number,
  left: number,
  isPinned: boolean,
  hasProps: boolean,
): PlacedFloor {
  const { room, choice, leadRoom, gridLeft } = roomPlanOf(
    floor,
    plan,
    top,
    left,
  );
  const { floorY } = room;
  const view = floorViewOf(room);
  const wall = wallFurnishing(room, choice, leadRoom);
  const ground = floorFurnishing(room, memberAreaOf(plan, gridLeft, leadRoom));
  const desks: IsometricDesk[] = [];
  const roomBoxes = [
    ...shellBoxes(room),
    ...wall.boxes,
    ...ground.boxes,
    ...officeBoxes(plan, room, gridLeft, leadRoom),
  ];
  const boxes = [...roomBoxes];

  const occupancy: string[] = [];
  const placementDeskBoxes: SceneBox[] = [];
  const deskShapes: ScenePropPlacement[] = [];
  const placeDesk = (desk: Desk | null, x: number, row: number) => {
    occupancy.push(desk === null ? EMPTY_DESK_KEY : OCCUPIED_DESK_KEY);
    const deskFront = deskFrontOf(row);
    // The desk props stay out of the key of the room props: they come from
    // the agent id, which that key does not hold, and room props are placed
    // against desks without props (0064/D8).
    const choice = deskPropChoiceOf(desk, hasProps);
    const drawn = cachedDeskBoxes(x, floorY, deskFront, laptopOf(desk), choice);
    boxes.push(...drawn.boxes);
    deskShapes.push(...drawn.shapes);
    placementDeskBoxes.push(
      ...cachedDeskBoxes(
        x,
        floorY,
        deskFront,
        desk === null ? null : LARGEST_LAPTOP,
        NO_DESK_PROPS,
      ).boxes,
    );
    if (desk === null) return;
    desks.push({
      desk,
      floorId: floor.id,
      row,
      home: homeAt(x, floorY, deskFront),
      artBox: artBoxOf(x, floorY, deskFront, view),
      propsKey: drawn.propsKey,
    });
  };

  const leadX = leadRoom?.middle ?? gridLeft + plan.officeWidth / 2;
  if (plan.hasOffice) placeDesk(floor.lead, leadX, 0);
  const emptyLeadPlate =
    leadRoom !== null && floor.lead === null
      ? plateBoxOf(artBoxOf(leadX, floorY, deskFrontOf(0), view))
      : null;
  const deskById = new Map(floor.others.map((desk) => [desk.agentId, desk]));
  plan.memberRows.forEach((rowIds, rowIndex) => {
    const firstColumn = firstColumnOf(plan, rowIndex);
    rowIds.forEach((agentId, column) => {
      const x = gridLeft + (firstColumn + column + 0.5) * COLUMN_WORLD_WIDTH;
      placeDesk(
        deskById.get(agentId) ?? null,
        x,
        plan.firstMemberRow + rowIndex,
      );
    });
  });

  const wallFoot = projectInFloor(view, {
    x: leadRoom?.right ?? left + WALL_THICKNESS,
    y: floorY,
    z: 0,
  });
  const slabFoot = projectInFloor(view, {
    x: left,
    y: floorY - SLAB_HEIGHT,
    z: room.depth,
  });
  const placedFloor: IsometricFloor = {
    floor,
    top,
    height: slabFoot.y - top + CAPTION_SPACE_PX,
    left,
    width: plan.roomWidth,
    isPinned,
    groundTop: wallFoot.y,
    backLeft: wallFoot.x,
    sign: floorSignOf(room, view, top, leadRoom),
    emptyLeadPlate,
    view,
    desks,
    reservedPlaces: [],
    roomProps: [],
    wallBoard: null,
    cork: wall.cork,
    corkBox:
      wall.cork === null
        ? null
        : screenBoundsOf(view, boxCorners(wall.cork.center, wall.cork.size)),
  };
  placedFloor.reservedPlaces = reservedPlacesOf(placedFloor);
  const instanced = [...wall.props, ...ground.props];
  const furnished = hasProps
    ? furnishFloor(
        placedFloor,
        plan,
        room,
        boxes,
        [...roomBoxes, ...placementDeskBoxes],
        instanced,
        wall.boardStrip,
        furnitureKeyOf(floor, plan, left, occupancy),
      )
    : { boxes, props: instanced };
  return {
    floor: placedFloor,
    boxes: furnished.boxes,
    props: [...furnished.props, ...deskShapes],
    rows: keyRowsOf(plan, floor.lead?.agentId ?? null),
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
  // A loop, since spreading every depth into `Math.max` fails past the
  // argument limit of a web view on a large office.
  let nearest = -Infinity;
  let farthest = Infinity;
  for (const { center, size } of sceneBoxes) {
    for (const corner of boxCorners(center, size)) {
      const depth = viewDepth(corner);
      nearest = Math.max(nearest, depth);
      farthest = Math.min(farthest, depth);
    }
  }
  return { near: nearest + DEPTH_MARGIN, far: farthest - DEPTH_MARGIN };
}

function projectFrameOf(
  { id, label }: ProjectGroup,
  first: IsometricFloor,
  top: number,
  bottom: number,
): ProjectFrame {
  const left = first.left - FRAME_OUTSET_PX;
  const width = first.width + 2 * FRAME_OUTSET_PX;
  return {
    id,
    label,
    box: { left, top, width, height: bottom - top },
    header: {
      left: left + FRAME_HEADER_INSET_PX,
      top: top + FRAME_HEADER_TOP_PX,
      width: width - 2 * FRAME_HEADER_INSET_PX,
      height: FRAME_HEADER_HEIGHT_PX,
    },
  };
}

/**
 * The Isometric building for a width: floors from the top in the order of the
 * floor layout, each a room with its back wall, its office, and its desks in
 * rows from the back, wrapping so that nothing reaches past `width`.
 */
export function isometricLayout(input: IsometricLayoutInput): IsometricLayout {
  const { building, width, floorAreaHeight, hasProps = true } = input;
  const flat = floorLayout({ regionWidth: width, floorAreaHeight });
  const placed: PlacedFloor[] = [];
  const projectFrames: ProjectFrame[] = [];
  const groupByFloorId = new Map(
    building.projectGroups.flatMap((group) =>
      group.floors.map(({ id }) => [id, group] as const),
    ),
  );
  let top = 0;
  let frameTop = 0;
  for (const floor of building.floors) {
    const group = groupByFloorId.get(floor.id);
    const plan = floorPlanOf(floor, width);
    const left = (width - plan.roomWidth) / 2;
    if (group?.floors[0].id === floor.id) {
      frameTop = top;
      top += FRAME_HEAD_PX + signRiseOf(floor, plan, left);
    }
    const isPinned = isFloorPinned(flat, floor);
    const floorPlaced = placeFloor(floor, plan, top, left, isPinned, hasProps);
    placed.push(floorPlaced);
    top += floorPlaced.floor.height;
    if (group?.floors.at(-1)?.id === floor.id) {
      const first = placed[placed.length - group.floors.length].floor;
      top += FRAME_FOOT_PX;
      projectFrames.push(projectFrameOf(group, first, frameTop, top));
    }
    top += FLOOR_GAP;
  }
  if (hasProps) endFurnishingBuild();
  deskPropChoices.endBuild();
  deskParts.endBuild();
  const pinned = placed.find(({ floor }) => floor.isPinned);
  return {
    floors: placed.map(({ floor }) => floor),
    projectFrames,
    desks: placed.flatMap(({ floor }) => floor.desks),
    boxes: placed.flatMap(({ boxes }) => boxes),
    props: placed.flatMap(({ props }) => props),
    rows: placed.map(({ rows }) => rows).filter((rows) => rows.length > 0),
    height: Math.max(0, top - FLOOR_GAP),
    pinnedHeight: pinned === undefined ? 0 : pinned.floor.height,
    depth: placed.length === 0 ? EMPTY_DEPTH : depthRangeOf(placed),
  };
}

/** The names on the paper of the wall board of a team floor, if it shows. */
function nameBoardsOf({ floor, wallBoard }: IsometricFloor): NameBoard[] {
  const place = wallBoard?.box ?? null;
  if (place === null || floor.teamName === null) return [];
  const { center, size } = place;
  return [
    {
      team: floor.teamName,
      project: floor.projectName,
      center: { ...center, z: center.z + WALL_BOARD_FRONT + NAMES_IN_FRONT },
      size: {
        x: size.x - 2 * WALL_BOARD_RIM,
        y: size.y - 2 * WALL_BOARD_RIM,
        z: 0,
      },
    },
  ];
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
    nameBoards: layout.floors.flatMap(nameBoardsOf),
    corkBoards: layout.floors.flatMap(({ floor, cork }) =>
      cork === null ? [] : [{ tasks: floor.tasks, ...cork }],
    ),
    depth: layout.depth,
    floorViews: layout.floors.map(({ view }) => view),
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
