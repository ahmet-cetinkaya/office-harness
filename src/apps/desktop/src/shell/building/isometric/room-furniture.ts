// SPDX-License-Identifier: AGPL-3.0-or-later

import type { DecorTone } from "./art/decor-colors";
import { ROOM_FOOTPRINTS } from "./furniture-kinds";
import type { SceneBox, WorldPoint } from "./isometric-layout";
import type { SceneTone } from "./scene-colors";

/*
 * The furniture of a room in the design copy (0051/D16): window strips with
 * their sills on the back wall, a low bookshelf, a picture, plank lines on
 * the floor, a rug under the member rows, and plants. Units are world units,
 * as in the layout: one unit across is one CSS px.
 */

/**
 * The round parts of the room props and the desk props of 0064/D5: a shape of one color that the
 * scene tints with the tone of its part, so a theme change recolors it.
 */
export type RoundPropKind =
  | "lamp-base"
  | "lamp-shade"
  | "water-jug"
  | "cup-body"
  | "desk-lamp-shade"
  | "plant-pot";

/** A shape the scene draws from its own geometry, standing on `base`. */
export type PropKind = "plant" | "hill" | RoundPropKind;

/**
 * The size of each prop in world units: the leaves of a plant, a painting one
 * unit thick, and the box around each round part of a room prop.
 */
export const PROP_SIZES: Record<PropKind, WorldPoint> = {
  plant: { x: 34, y: 46, z: 20 },
  hill: { x: 32, y: 14, z: 1 },
  "lamp-base": { x: 14, y: 2, z: 14 },
  "lamp-shade": { x: 14, y: 14, z: 14 },
  "water-jug": { x: 16, y: 18, z: 16 },
  "cup-body": { x: 10, y: 8.4, z: 10 },
  "desk-lamp-shade": { x: 13, y: 5, z: 13 },
  "plant-pot": { x: 12, y: 5, z: 12 },
};

export interface ScenePropPlacement {
  kind: PropKind;
  /** The middle of the shape's bottom edge, at the front of what it stands on. */
  base: WorldPoint;
}

export interface Furnishing {
  boxes: SceneBox[];
  props: ScenePropPlacement[];
}

/**
 * The window strip of the back wall that the wall board may take the place of:
 * the second one (0064/D12), or the only one for a name board (0114/FR-005).
 */
export interface BoardStrip {
  /** The frame, pane, and sill boxes of the strip, as `boxes` of the wall holds them. */
  boxes: SceneBox[];
  /**
   * The place of the wall board: centred on the strip, its top at the strip
   * top. A name board has the size of the strip with its sill (0114/FR-005).
   */
  board: Omit<SceneBox, "tone">;
}

export interface WallFurnishing extends Furnishing {
  /** Null where the back wall holds no strip that a board may replace. */
  boardStrip: BoardStrip | null;
  /** The cork of the cork board (0115/FR-002), without its frame; null without one. */
  cork: Omit<SceneBox, "tone"> | null;
}

/** The room a floor draws, in world units. */
export interface RoomFrame {
  left: number;
  right: number;
  floorY: number;
  /** The top of the back wall. */
  wallTop: number;
  /** The top of the side walls: lower than a back wall that is raised for a name board. */
  sideWallTop: number;
  depth: number;
}

/** The lead room in the back left corner of a floor, in world units. */
export interface LeadRoomCorner {
  /** The inner face of the floor's left wall, where the room starts. */
  left: number;
  /** The outer face of its glass wall to the right. */
  right: number;
  /** Half way between the faces inside its walls: the lead sits here, and its window is centred here. */
  middle: number;
  front: number;
}

/** The space of the member desks, where the rug lies. */
export interface MemberArea {
  left: number;
  right: number;
  back: number;
  front: number;
  /** The lead room that the rug goes around, if the members sit around it. */
  leadRoom: LeadRoomCorner | null;
}

/** Which pieces a room gets; the CEO floor is compact and has fewer. */
export interface FurnishingChoice {
  hasPicture: boolean;
  hasShelf: boolean;
  /**
   * This room is of a team: its wall board holds the names of the team and its
   * project (0114/FR-005), and beside it hangs a cork board (0115/FR-002).
   */
  hasNameBoard: boolean;
}

const WALL_MARGIN = 60;
/** The top left of the back wall carries the floor sign, so the windows start past it. */
export const FLOOR_SIGN_SPACE = 110;
export const STRIP_WIDTH = 160;
/** A wall too short for a full strip gets one shorter strip, down to this width. */
const MIN_STRIP_WIDTH = 90;
export const STRIP_HEIGHT = 44;
const STRIP_GAP = 100;
/** From the top of the back wall to the top of its windows. */
export const STRIP_TOP_GAP = 9;
export const STRIP_PANES = 3;
const FRAME_WIDTH = 2;
const FRAME_DEPTH = 1;
/** Panes stand a little in front of their frame, so their face wins the depth test. */
const PANE_DEPTH = 1.5;
const SILL_OVERHANG = 4;
const SILL_HEIGHT = 6;
const SILL_DEPTH = 9;

const SHELF_WIDTH = 70;
const SHELF_RIGHT_GAP = 30;
const SHELF_BOARD_HEIGHT = 16;
const SHELF_DEPTH = 18;
const BOOK_WIDTH = 7;
const BOOK_GAP = 2;
const BOOK_DEPTH = 14;
const BOOK_INSET = 6;
/** The spines from the left, with their heights in world units. */
const BOOKS: readonly { tone: DecorTone; height: number }[] = [
  { tone: "book-red", height: 28 },
  { tone: "book-blue", height: 24 },
  { tone: "book-gold", height: 21 },
  { tone: "book-green", height: 28 },
  { tone: "book-plum", height: 24 },
  { tone: "book-red", height: 21 },
];
/** Room between the shelf and the window strips. */
const SHELF_CLEARANCE = 24;
/** The cork board hangs at the right end of the back wall, above the shelf. */
const CORK_MAX_WIDTH = 250;
const CORK_MIN_WIDTH = 120;
/** Beside a name board it has room for two notes in a row of each column. */
const CORK_MIN_WIDTH_BESIDE_NAMES = 152;
const CORK_HEIGHT = 62;
const CORK_RIGHT_GAP = 20;
/** Between the cork board and the name board or the window beside it. */
const CORK_CLEARANCE = 14;
const CORK_FRAME = 3;
const CORK_FRAME_DEPTH = 2;
/** Room between the side wall of a lead room and the first piece on the back wall past it. */
const LEAD_ROOM_CLEARANCE = 24;

const PICTURE_WIDTH = 44;
const PICTURE_HEIGHT = 37;
const PICTURE_FRAME = 3;
const PICTURE_DEPTH = 1;
/** A shape on a surface stands a little in front of it, so it wins the depth test. */
const PROP_OFFSET = 0.5;

const PLANK_PERIOD = 60;
const PLANK_WIDTH = 1;
const PLANK_HEIGHT = 0.5;
const RUG_HEIGHT = 1;
const RUG_MARGIN = 12;

const POT_WIDTH = 20;
const POT_HEIGHT = 21;
const POT_DEPTH = 16;
/** From a side wall or the back wall to the middle of a plant's pot. */
const PLANT_INSET = 26;
/** The free width beside the member desks that a plant at the front needs. */
const FRONT_PLANT_CLEARANCE = 2 * PLANT_INSET;

export function box(
  tone: SceneTone,
  min: WorldPoint,
  max: WorldPoint,
): SceneBox {
  return {
    tone,
    center: {
      x: (min.x + max.x) / 2,
      y: (min.y + max.y) / 2,
      z: (min.z + max.z) / 2,
    },
    size: { x: max.x - min.x, y: max.y - min.y, z: max.z - min.z },
  };
}

/** Where a back wall runs, from side to side. */
export type WallEnds = Pick<RoomFrame, "left" | "right">;

function shelfLeftOf(room: WallEnds): number {
  return room.right - SHELF_RIGHT_GAP - SHELF_WIDTH;
}

interface WallSpan {
  left: number;
  width: number;
}

/**
 * The window strips that fit between `from` and `to`, centred; a wall too
 * short for a full strip gets one that fills the space.
 */
function windowSpans(from: number, to: number): WallSpan[] {
  const space = to - from;
  if (space < MIN_STRIP_WIDTH) return [];
  const count = Math.floor((space + STRIP_GAP) / (STRIP_WIDTH + STRIP_GAP));
  if (count === 0) return [{ left: from, width: space }];
  const groupWidth = count * STRIP_WIDTH + (count - 1) * STRIP_GAP;
  const first = from + (space - groupWidth) / 2;
  return Array.from({ length: count }, (_, index) => ({
    left: first + index * (STRIP_WIDTH + STRIP_GAP),
    width: STRIP_WIDTH,
  }));
}

function windowStrip(span: WallSpan, wallTop: number): SceneBox[] {
  const top = wallTop - STRIP_TOP_GAP;
  const bottom = top - STRIP_HEIGHT;
  const stripLeft = span.left;
  const right = stripLeft + span.width;
  const paneWidth =
    (span.width - (STRIP_PANES + 1) * FRAME_WIDTH) / STRIP_PANES;
  const panes = Array.from({ length: STRIP_PANES }, (_, index) => {
    const paneLeft =
      stripLeft + FRAME_WIDTH + index * (paneWidth + FRAME_WIDTH);
    return box(
      "pane",
      { x: paneLeft, y: bottom + FRAME_WIDTH, z: 0 },
      { x: paneLeft + paneWidth, y: top - FRAME_WIDTH, z: PANE_DEPTH },
    );
  });
  return [
    box(
      "frame",
      { x: stripLeft, y: bottom, z: 0 },
      { x: right, y: top, z: FRAME_DEPTH },
    ),
    ...panes,
    box(
      "sill",
      { x: stripLeft - SILL_OVERHANG, y: bottom - SILL_HEIGHT, z: 0 },
      { x: right + SILL_OVERHANG, y: bottom, z: SILL_DEPTH },
    ),
  ];
}

function shelf(room: RoomFrame): SceneBox[] {
  const shelfLeft = shelfLeftOf(room);
  const boardTop = room.floorY + SHELF_BOARD_HEIGHT;
  const books = BOOKS.map(({ tone, height }, index) => {
    const bookLeft = shelfLeft + BOOK_INSET + index * (BOOK_WIDTH + BOOK_GAP);
    return box(
      tone,
      { x: bookLeft, y: boardTop, z: 1 },
      { x: bookLeft + BOOK_WIDTH, y: boardTop + height, z: 1 + BOOK_DEPTH },
    );
  });
  return [
    box(
      "frame",
      { x: shelfLeft, y: room.floorY, z: 0 },
      { x: shelfLeft + SHELF_WIDTH, y: boardTop, z: SHELF_DEPTH },
    ),
    ...books,
  ];
}

/** A framed picture centred on `middle`, with a hill drawn on its paper. */
function picture(middle: number, room: RoomFrame): Furnishing {
  const top = room.wallTop - STRIP_TOP_GAP;
  const bottom = top - PICTURE_HEIGHT;
  const left = middle - PICTURE_WIDTH / 2;
  const right = middle + PICTURE_WIDTH / 2;
  return {
    boxes: [
      box(
        "frame",
        { x: left, y: bottom, z: 0 },
        { x: right, y: top, z: PICTURE_DEPTH },
      ),
      box(
        "paper",
        { x: left + PICTURE_FRAME, y: bottom + PICTURE_FRAME, z: 0 },
        { x: right - PICTURE_FRAME, y: top - PICTURE_FRAME, z: PANE_DEPTH },
      ),
    ],
    props: [
      {
        kind: "hill",
        base: {
          x: middle,
          y: bottom + PICTURE_FRAME,
          z: PANE_DEPTH + PROP_OFFSET,
        },
      },
    ],
  };
}

/**
 * Where the pieces on the back wall may start: past the floor sign, and past
 * the side wall of a lead room, so that no piece crosses a wall of the room.
 */
function wallPiecesStart(
  room: WallEnds,
  leadRoom: LeadRoomCorner | null,
): number {
  const pastSign = room.left + FLOOR_SIGN_SPACE;
  if (leadRoom === null) return pastSign;
  return Math.max(pastSign, leadRoom.right + LEAD_ROOM_CLEARANCE);
}

/**
 * The own window of a lead room: one strip centred on the room, right behind
 * the lead, the same clearance from both of its walls. It keeps its height on
 * a raised back wall, so the room takes the same furniture everywhere.
 */
function leadRoomWindow(leadRoom: LeadRoomCorner): WallSpan {
  const left = leadRoom.left + LEAD_ROOM_CLEARANCE;
  return { left, width: 2 * (leadRoom.middle - left) };
}

/**
 * The place of the cork board of a team floor between `piecesStart` and the
 * right end of the wall. It gets narrower to leave the place of a name board;
 * a wall too short for both holds the cork board alone, and one too short for
 * that holds none.
 */
function corkSpanOf(room: WallEnds, piecesStart: number): WallSpan | null {
  const right = room.right - CORK_RIGHT_GAP;
  const space = right - piecesStart;
  const besideNames = space - STRIP_WIDTH - CORK_CLEARANCE;
  const width = Math.min(
    CORK_MAX_WIDTH,
    besideNames >= CORK_MIN_WIDTH_BESIDE_NAMES ? besideNames : space,
  );
  return width < CORK_MIN_WIDTH ? null : { left: right - width, width };
}

/** Whether the shelf fits on the back wall, the cork board, and the window strips beside them. */
function wallPlanOf(
  room: WallEnds,
  choice: FurnishingChoice,
  leadRoom: LeadRoomCorner | null,
): { hasShelf: boolean; cork: WallSpan | null; spans: WallSpan[] } {
  const piecesStart = wallPiecesStart(room, leadRoom);
  const hasShelf = choice.hasShelf && shelfLeftOf(room) >= piecesStart;
  const cork = choice.hasNameBoard ? corkSpanOf(room, piecesStart) : null;
  if (cork !== null) {
    const spans = windowSpans(piecesStart, cork.left - CORK_CLEARANCE);
    return { hasShelf, cork, spans };
  }
  const stripsEnd = hasShelf
    ? shelfLeftOf(room) - SHELF_CLEARANCE
    : room.right - WALL_MARGIN;
  return { hasShelf, cork, spans: windowSpans(piecesStart, stripsEnd) };
}

/**
 * Which strip the wall board may replace: the second, or, for a name board, the
 * only one, WHILE it has the full width; the lead room keeps its own window.
 */
function boardSpanIndexOf(
  spans: readonly WallSpan[],
  { hasNameBoard }: FurnishingChoice,
): number | null {
  if (spans.length >= 2) return 1;
  const hasOneFullStrip = spans.length === 1 && spans[0].width === STRIP_WIDTH;
  return hasNameBoard && hasOneFullStrip ? 0 : null;
}

/** Whether the back wall holds a board that hangs above the heads, so that it is higher. */
export function hasHighBoard(
  room: WallEnds,
  choice: FurnishingChoice,
  leadRoom: LeadRoomCorner | null,
): boolean {
  const { cork, spans } = wallPlanOf(room, choice, leadRoom);
  return cork !== null || boardSpanIndexOf(spans, choice) !== null;
}

/**
 * The back wall: the own window of a lead room, and to the right of the room
 * window strips, a picture between the first two, and the shelf; a wall too
 * short for the shelf there has none.
 */
export function wallFurnishing(
  room: RoomFrame,
  choice: FurnishingChoice,
  leadRoom: LeadRoomCorner | null,
): WallFurnishing {
  const { hasShelf, cork, spans } = wallPlanOf(room, choice, leadRoom);
  const strips = spans.map((span) => windowStrip(span, room.wallTop));
  const boxes = strips.flat();
  if (leadRoom !== null) {
    boxes.push(...windowStrip(leadRoomWindow(leadRoom), room.sideWallTop));
  }
  if (hasShelf) boxes.push(...shelf(room));
  if (cork !== null) boxes.push(corkFrame(cork, room));
  const props: ScenePropPlacement[] = [];
  if (choice.hasPicture && spans.length >= 2) {
    const [first, second] = spans;
    const between = (first.left + first.width + second.left) / 2;
    const framed = picture(between, room);
    boxes.push(...framed.boxes);
    props.push(...framed.props);
  }
  return {
    boxes,
    props,
    boardStrip: boardStripOf(spans, strips, room, choice),
    cork: cork === null ? null : corkFaceOf(corkFrame(cork, room)),
  };
}

function corkFrame(span: WallSpan, room: RoomFrame): SceneBox {
  const top = room.wallTop - STRIP_TOP_GAP;
  return box(
    "frame",
    { x: span.left, y: top - CORK_HEIGHT, z: 0 },
    { x: span.left + span.width, y: top, z: CORK_FRAME_DEPTH },
  );
}

/** The cork inside `frame`, a little in front of it. */
function corkFaceOf({ center, size }: SceneBox): Omit<SceneBox, "tone"> {
  return {
    center: { ...center, z: CORK_FRAME_DEPTH + PROP_OFFSET },
    size: { x: size.x - 2 * CORK_FRAME, y: size.y - 2 * CORK_FRAME, z: 0 },
  };
}

function boardStripOf(
  spans: readonly WallSpan[],
  strips: readonly SceneBox[][],
  room: RoomFrame,
  choice: FurnishingChoice,
): BoardStrip | null {
  const index = boardSpanIndexOf(spans, choice);
  if (index === null) return null;
  const { hasNameBoard } = choice;
  const { left, width } = spans[index];
  const plain = ROOM_FOOTPRINTS["wall-board"];
  const size = {
    x: hasNameBoard ? width : plain.width,
    y: hasNameBoard ? STRIP_HEIGHT + SILL_HEIGHT : plain.height,
    z: plain.depth,
  };
  const top = room.wallTop - STRIP_TOP_GAP;
  return {
    boxes: strips[index],
    board: {
      center: {
        x: left + width / 2,
        y: top - size.y / 2,
        z: size.z / 2,
      },
      size,
    },
  };
}

function planks(room: RoomFrame): SceneBox[] {
  const lines: SceneBox[] = [];
  for (let x = room.left + PLANK_PERIOD; x < room.right; x += PLANK_PERIOD) {
    lines.push(
      box(
        "plank",
        { x, y: room.floorY, z: 0 },
        { x: x + PLANK_WIDTH, y: room.floorY + PLANK_HEIGHT, z: room.depth },
      ),
    );
  }
  return lines;
}

function rugPiece(
  room: RoomFrame,
  [left, right]: readonly number[],
  [back, front]: readonly number[],
): SceneBox {
  return box(
    "rug",
    { x: left, y: room.floorY, z: back },
    { x: right, y: room.floorY + RUG_HEIGHT, z: front },
  );
}

/**
 * The rug under the member desks. Around a lead room in the corner it is an
 * L of two pieces: one beside the room and one in front of it.
 */
function rugs(room: RoomFrame, area: MemberArea): SceneBox[] {
  const left = Math.max(room.left, area.left - RUG_MARGIN);
  const right = Math.min(room.right, area.right + RUG_MARGIN);
  const back = Math.max(0, area.back - RUG_MARGIN);
  const front = Math.min(room.depth, area.front + RUG_MARGIN);
  const { leadRoom } = area;
  if (leadRoom === null) return [rugPiece(room, [left, right], [back, front])];
  const beside = rugPiece(
    room,
    [Math.max(left, leadRoom.right), right],
    [back, Math.min(front, leadRoom.front)],
  );
  if (front <= leadRoom.front) return [beside];
  return [beside, rugPiece(room, [left, right], [leadRoom.front, front])];
}

function plant(x: number, z: number, floorY: number): Furnishing {
  return {
    boxes: [
      box(
        "pot",
        { x: x - POT_WIDTH / 2, y: floorY, z: z - POT_DEPTH / 2 },
        { x: x + POT_WIDTH / 2, y: floorY + POT_HEIGHT, z: z + POT_DEPTH / 2 },
      ),
    ],
    props: [{ kind: "plant", base: { x, y: floorY + POT_HEIGHT, z } }],
  };
}

/** The floor: plank lines, the rug under the member desks, and the plants. */
export function floorFurnishing(
  room: RoomFrame,
  area: MemberArea | null,
): Furnishing {
  const plants: Furnishing[] = [
    plant(room.right - PLANT_INSET, PLANT_INSET, room.floorY),
  ];
  if (area !== null && room.right - area.right >= FRONT_PLANT_CLEARANCE) {
    plants.push(
      plant(room.right - PLANT_INSET, room.depth - PLANT_INSET, room.floorY),
    );
  }
  return {
    boxes: [
      ...planks(room),
      ...(area === null ? [] : rugs(room, area)),
      ...plants.flatMap(({ boxes }) => boxes),
    ],
    props: plants.flatMap(({ props }) => props),
  };
}
