// SPDX-License-Identifier: AGPL-3.0-or-later

import { CEO_FLOOR_ID, NO_TEAM_FLOOR_ID, type FloorKind } from "../building";
import {
  PLACEABLE_ROOM_KINDS,
  ROOM_FOOTPRINTS,
  ROOM_KINDS,
  type RoomKind,
} from "./furniture-kinds";
import { FIT_TABLE, FIT_TABLE_MAX_DESKS } from "./fit-table";
import { hashText, seededPicker } from "./prop-identity";

/*
 * The arrangement of the room props of a floor (0064/D2). An arrangement is a
 * list of `{ kind, slot }`. A slot is a name tied to the desk grid, not to the
 * width, so a resize that keeps the columns moves nothing. The list is a pure
 * function of the floor key, the columns, and the desk count: no name, floor
 * number, time, or chance is read.
 *
 * A slot name is `<family>:<place>`, with `/<index>` added when the slot has
 * several sub-positions (a slot deeper than twice its widest kind). The wall
 * board has no slot (research R1), so no arrangement places it.
 */

export interface ArrangementInput {
  floorKey: string;
  /** Desk columns of the floor, 1 to 5. */
  columns: number;
  deskCount: number;
}

export interface ArrangedProp {
  kind: RoomKind;
  slot: string;
}

export type Arrangement = readonly ArrangedProp[];

/** A point on the floor, in world units from the left wall and the back wall. */
export interface SlotCentre {
  x: number;
  z: number;
}

/** The slot centre of a placed prop, by the slot name it stands in. */
export type CentreOf = (slot: string) => SlotCentre;

export interface Slot {
  name: string;
  /** The kinds whose footprint cap fits at every sub-position (capacity, OD-18). */
  kinds: readonly RoomKind[];
}

export interface FloorSlots {
  /** The lead room slot, drawn first; only a team floor has one. */
  leadSlot: Slot | null;
  floorSlots: readonly Slot[];
  /**
   * The second lead room slot, drawn last and never counted toward the SC-001
   * minimum, so the minimum holds where its prop is left out (0064/D6).
   */
  leadMiddleSlot: Slot | null;
}

/** SC-001 minimum of distinct new kinds on a floor, the lead room lamp included. */
const MINIMUM_KINDS: Record<FloorKind, number> = {
  team: 4,
  ceo: 2,
  "no-team": 3,
};

/** Chance, after the minimum is met, that a free slot takes a kind (lever a). */
const REPEAT_ODDS = 0.5;

/** The slot centre table of research R1, in world units. */
const COLUMN_WIDTH = 192;
const ROOM_PADDING = 12;
/** Lanes beside the last column, from the right edge of the desk grid. */
const LANE_OFFSETS: Record<string, number> = {
  "margin-end": 50,
  "side-wall": 116,
};
/** Sub-positions of the first lane slot, 88 units apart: more than the widest kind. */
const DEEP_ROW_ZONE = [140, 228, 316, 404] as const;
const LAST_ROW_ZONE = [472] as const;
/** The depth of a cell zone behind the desks of row 1; a cell of a later last row lies one row pitch deeper per row. */
const CELL_ZONE = [308, 396] as const;
const CELL_ZONE_ROW = 1;
/** From one row of desks to the next, in world units: `ROW_DEPTH` of the layout. */
const ROW_PITCH = 352;
/**
 * How many sub-positions of a lane slot lie inside a floor of one row: the
 * room is 252 units deep on a team floor and 180 on the No team floor.
 */
const ONE_ROW_LANE_POSITIONS: Record<FloorKind, number> = {
  team: 2,
  ceo: 1,
  "no-team": 1,
};
/** The lead room slots of research R5, from the outer face of its left wall and the back wall. */
const LEAD_CENTRE: SlotCentre = { x: 14, z: 28 };
const LEAD_MIDDLE_CENTRE: SlotCentre = { x: 18, z: 66 };
/** From the left edge of the desk grid, and from the CEO desk, to the two CEO office slots (R1). */
const CEO_LEFT_OFFSET = 14;
const CEO_RIGHT_OFFSET = 216;
const CEO_SLOT_Z = 100;
/** The CEO desk stands in the middle of the room, at every width of the CEO floor. */
function ceoDeskX(roomWidth: number): number {
  return roomWidth / 2;
}
/** The room of `columns` columns at its widest, which the slot table of research R1 is measured at. */
function widestRoomWidthOf(columns: number): number {
  return 2 * ROOM_PADDING + columns * COLUMN_WIDTH;
}

const LEAD_SLOT_NAME = "lead:back-left";
const LEAD_MIDDLE_SLOT: Slot = {
  name: "lead:left-middle",
  // A lamp here would stand in front of the lamp of the first slot and hide it (OD-22).
  kinds: ["water-point"],
};
/**
 * Slots whose capacity leaves out a kind that fits but would not show: the
 * seating of `side-wall:1` hides behind a plant of the 0051 set (OD-23).
 */
const KINDS_OF_SLOT: Readonly<Record<string, readonly RoomKind[]>> = {
  "side-wall:1": PLACEABLE_ROOM_KINDS.filter((kind) => kind !== "seating"),
};
const LANE_FAMILIES = ["margin-end", "side-wall"] as const;
const FIRST_ROW_NAME = "0";
const LAST_ROW_NAME = "1";
const MIN_ROWS_FOR_LAST_ROW_LANE = 2;

const CEO_SLOTS: readonly Slot[] = [
  { name: "ceo-office:left", kinds: ["water-point", "floor-lamp"] },
  {
    name: "ceo-office:right",
    kinds: ["cabinet", "seating", "water-point"],
  },
];

export function floorTypeOf(floorKey: string): FloorKind {
  if (floorKey === CEO_FLOOR_ID) return "ceo";
  if (floorKey === NO_TEAM_FLOOR_ID) return "no-team";
  return "team";
}

export function minimumKindsOf(floorKey: string): number {
  return MINIMUM_KINDS[floorTypeOf(floorKey)];
}

function slotOf(name: string): Slot {
  return { name, kinds: KINDS_OF_SLOT[name] ?? PLACEABLE_ROOM_KINDS };
}

function laneSlotsOf(rows: number): Slot[] {
  const rowNames =
    rows >= MIN_ROWS_FOR_LAST_ROW_LANE
      ? [FIRST_ROW_NAME, LAST_ROW_NAME]
      : [FIRST_ROW_NAME];
  return rowNames.flatMap((row) =>
    LANE_FAMILIES.map((family) => slotOf(`${family}:${row}`)),
  );
}

function cellSlotsOf(columns: number, deskCount: number): Slot[] {
  const filledInLastRow = deskCount % columns;
  if (filledInLastRow === 0) return [];
  const lastRow = Math.ceil(deskCount / columns) - 1;
  // A floor of one row is too shallow for a cell behind its desks.
  if (lastRow < CELL_ZONE_ROW) return [];
  const emptyColumns = Array.from(
    { length: columns - filledInLastRow },
    (_, offset) => filledInLastRow + offset,
  );
  return emptyColumns.map((column) => slotOf(`cell:${lastRow}:${column}`));
}

/** The slots that exist for a floor: they depend only on its type, columns, and desks. */
export function slotsOf(input: ArrangementInput): FloorSlots {
  const type = floorTypeOf(input.floorKey);
  if (type === "ceo") {
    return { leadSlot: null, floorSlots: CEO_SLOTS, leadMiddleSlot: null };
  }
  const columns = Math.max(1, input.columns);
  const rows = Math.max(1, Math.ceil(input.deskCount / columns));
  const floorSlots = [
    ...laneSlotsOf(rows),
    ...cellSlotsOf(columns, input.deskCount),
  ];
  const isTeam = type === "team";
  const leadSlot = isTeam
    ? { name: LEAD_SLOT_NAME, kinds: ["floor-lamp" as const] }
    : null;
  return {
    leadSlot,
    floorSlots,
    leadMiddleSlot: isTeam ? LEAD_MIDDLE_SLOT : null,
  };
}

/** The sub-position centres of a slot (without the `/<index>` suffix). */
function positionsOf(
  columns: number,
  baseName: string,
  roomWidth: number = widestRoomWidthOf(columns),
): SlotCentre[] {
  const [family, ...place] = baseName.split(":");
  const gridRight = ROOM_PADDING + columns * COLUMN_WIDTH;
  if (Object.hasOwn(LANE_OFFSETS, family)) {
    const zone = place[0] === FIRST_ROW_NAME ? DEEP_ROW_ZONE : LAST_ROW_ZONE;
    return zone.map((z) => ({ x: gridRight + LANE_OFFSETS[family], z }));
  }
  if (family === "cell") {
    const column = Number(place[1]);
    const x = ROOM_PADDING + COLUMN_WIDTH * (column + 0.5);
    const shift = (Number(place[0]) - CELL_ZONE_ROW) * ROW_PITCH;
    return CELL_ZONE.map((z) => ({ x, z: z + shift }));
  }
  if (baseName === LEAD_SLOT_NAME) return [LEAD_CENTRE];
  if (baseName === LEAD_MIDDLE_SLOT.name) return [LEAD_MIDDLE_CENTRE];
  if (baseName === CEO_SLOTS[0].name) {
    return [{ x: ROOM_PADDING + CEO_LEFT_OFFSET, z: CEO_SLOT_Z }];
  }
  if (baseName === CEO_SLOTS[1].name) {
    return [{ x: ceoDeskX(roomWidth) + CEO_RIGHT_OFFSET, z: CEO_SLOT_Z }];
  }
  throw new Error(`Unknown prop slot: ${baseName}`);
}

/** How many sub-positions the slot of this base name has at `columns`. */
export function subPositionCount(columns: number, baseName: string): number {
  return positionsOf(columns, baseName).length;
}

/**
 * The centre of each slot, in world units from the left wall: at the widest
 * width of its column count unless `roomWidth` says otherwise. Only the right
 * slot of the CEO office reads the width, since it keeps its place from the
 * CEO desk, which stands in the middle of the room (0064/FR-002).
 */
export function slotCentreOf(columns: number, roomWidth?: number): CentreOf {
  return (slot) => {
    const [baseName, index = "0"] = slot.split("/");
    return positionsOf(columns, baseName, roomWidth)[Number(index)];
  };
}

interface Draft {
  next: () => number;
  input: ArrangementInput;
  props: ArrangedProp[];
}

function distinctKindCount(props: readonly ArrangedProp[]): number {
  return new Set(props.map((prop) => prop.kind)).size;
}

function shuffled<Item>(items: readonly Item[], next: () => number): Item[] {
  const copy = [...items];
  for (let index = copy.length - 1; index > 0; index--) {
    const other = Math.floor(next() * (index + 1));
    [copy[index], copy[other]] = [copy[other], copy[index]];
  }
  return copy;
}

/** The name of one sub-position of a slot: only a slot with several carries an index. */
function spotName(slotName: string, index: number, count: number): string {
  return count > 1 ? `${slotName}/${index}` : slotName;
}

/**
 * The key of a spot in the fit table: the floor type, the columns, the rows
 * (at most as many as the table was measured with), and the spot. A cell is
 * named by its column only, because the rows are in the key (0064/T12a).
 */
export function fitKeyOf(input: ArrangementInput, spot: string): string {
  const { floorKey, columns, deskCount } = input;
  const rows = Math.min(
    Math.ceil(deskCount / columns),
    Math.ceil(FIT_TABLE_MAX_DESKS / columns),
  );
  const cell = /^cell:\d+:/.exec(spot);
  const place = cell === null ? spot : `cell:${spot.slice(cell[0].length)}`;
  return [floorTypeOf(floorKey), columns, rows, place].join("|");
}

/**
 * Whether `kind` was measured to be placed, not left out, at `spot` of the
 * floor at the widest width of its columns (0064/T12a, OD-18). A spot that the
 * table does not list holds no kind.
 */
export function fitsAt(
  input: ArrangementInput,
  spot: string,
  kind: RoomKind,
): boolean {
  return FIT_TABLE[fitKeyOf(input, spot)]?.includes(kind) ?? false;
}

/** The sub-positions of `slot` where the draw may put `kind`. */
export function fittingPositions(
  input: ArrangementInput,
  slot: Slot,
  kind: RoomKind,
): number[] {
  if (!slot.kinds.includes(kind)) return [];
  const count = usableSubPositionCount(input, slot.name);
  return Array.from({ length: count }, (_, index) => index).filter((index) =>
    fitsAt(input, spotName(slot.name, index, count), kind),
  );
}

/** Puts `kind` in `slot` at a seeded sub-position where it fits (lever b); leaves it out where none does. */
function placeKind(draft: Draft, slot: Slot, kind: RoomKind): void {
  const positions = fittingPositions(draft.input, slot, kind);
  if (positions.length === 0) return;
  const index = positions[Math.floor(draft.next() * positions.length)];
  const count = usableSubPositionCount(draft.input, slot.name);
  draft.props.push({ kind, slot: spotName(slot.name, index, count) });
}

/** Puts each kind still missing in a seeded free slot that can hold it, up to the minimum. */
function fillMinimum(
  draft: Draft,
  slots: readonly Slot[],
  minimum: number,
): Slot[] {
  const free = shuffled(slots, draft.next);
  for (const kind of shuffled(PLACEABLE_ROOM_KINDS, draft.next)) {
    if (distinctKindCount(draft.props) >= minimum) break;
    if (draft.props.some((prop) => prop.kind === kind)) continue;
    const at = free.findIndex(
      (slot) => fittingPositions(draft.input, slot, kind).length > 0,
    );
    if (at < 0) continue;
    placeKind(draft, free.splice(at, 1)[0], kind);
  }
  return free;
}

/** Lever a: once the minimum is met, a free slot may take a kind that fits it again. */
function repeatKinds(draft: Draft, freeSlots: readonly Slot[]): void {
  for (const slot of freeSlots) {
    if (draft.next() >= REPEAT_ODDS) continue;
    const kinds = slot.kinds.filter(
      (kind) => fittingPositions(draft.input, slot, kind).length > 0,
    );
    if (kinds.length === 0) continue;
    placeKind(draft, slot, kinds[Math.floor(draft.next() * kinds.length)]);
  }
}

/** How many sub-positions of a slot the draw may use on this floor: a floor of one row is shallow. */
export function usableSubPositionCount(
  input: ArrangementInput,
  baseName: string,
): number {
  const { floorKey, columns, deskCount } = input;
  const isOneRow = deskCount <= Math.max(1, columns);
  const limit = isOneRow
    ? ONE_ROW_LANE_POSITIONS[floorTypeOf(floorKey)]
    : Number.POSITIVE_INFINITY;
  return Math.min(subPositionCount(columns, baseName), limit);
}

export function arrangementOf(input: ArrangementInput): Arrangement {
  const { floorKey, columns, deskCount } = input;
  const draft: Draft = {
    next: seededPicker(hashText(`${floorKey}|${columns}|${deskCount}`)),
    input,
    props: [],
  };
  const { leadSlot, floorSlots, leadMiddleSlot } = slotsOf(input);
  if (leadSlot !== null) placeKind(draft, leadSlot, leadSlot.kinds[0]);
  const minimum = minimumKindsOf(floorKey);
  const freeSlots = fillMinimum(draft, floorSlots, minimum);
  if (distinctKindCount(draft.props) >= minimum) {
    repeatKinds(draft, freeSlots);
  }
  if (leadMiddleSlot !== null) {
    placeKind(draft, leadMiddleSlot, leadMiddleSlot.kinds[0]);
  }
  return draft.props;
}

/* The spec definition of different arrangements (SPEC Terms, 0064/D2). */

/** Two floors differ when at least this many props have no partner or moved too far. */
const MIN_DIFFERENCE = 2;
const DISTANCE_TIE_TOLERANCE = 1e-9;

function distanceBetween(
  first: ArrangedProp,
  second: ArrangedProp,
  centreOf: CentreOf,
): number {
  const from = centreOf(first.slot);
  const to = centreOf(second.slot);
  return Math.hypot(from.x - to.x, from.z - to.z);
}

function permutations<Item>(items: readonly Item[]): Item[][] {
  if (items.length <= 1) return [[...items]];
  return items.flatMap((item, index) =>
    permutations([...items.slice(0, index), ...items.slice(index + 1)]).map(
      (rest) => [item, ...rest],
    ),
  );
}

function bySlotName(first: ArrangedProp, second: ArrangedProp): number {
  return first.slot.localeCompare(second.slot);
}

type Pair = [ArrangedProp, ArrangedProp];

/** Pairs the props of one kind with the least total distance; ties go to the slot name order. */
function pairOfKind(
  first: ArrangedProp[],
  second: ArrangedProp[],
  centreOf: CentreOf,
): { pairs: Pair[]; unpaired: number } {
  const isFirstShorter = first.length <= second.length;
  const few = (isFirstShorter ? first : second).sort(bySlotName);
  const many = (isFirstShorter ? second : first).sort(bySlotName);
  let best: { total: number; pairs: Pair[] } | null = null;
  for (const order of permutations(many)) {
    const pairs = few.map((prop, index): Pair =>
      isFirstShorter ? [prop, order[index]] : [order[index], prop],
    );
    const total = pairs.reduce(
      (sum, [a, b]) => sum + distanceBetween(a, b, centreOf),
      0,
    );
    if (best === null || total < best.total - DISTANCE_TIE_TOLERANCE) {
      best = { total, pairs };
    }
  }
  return { pairs: best?.pairs ?? [], unpaired: many.length - few.length };
}

function ofKind(arrangement: Arrangement, kind: RoomKind): ArrangedProp[] {
  return arrangement.filter((prop) => prop.kind === kind);
}

/** The props of both floors with no partner, plus the pairs further apart than their width. */
export function differenceCount(
  first: Arrangement,
  second: Arrangement,
  centreOf: CentreOf,
): number {
  let count = 0;
  for (const kind of ROOM_KINDS) {
    const { pairs, unpaired } = pairOfKind(
      ofKind(first, kind),
      ofKind(second, kind),
      centreOf,
    );
    count += unpaired;
    const width = ROOM_FOOTPRINTS[kind].width;
    count += pairs.filter(
      ([a, b]) => distanceBetween(a, b, centreOf) > width,
    ).length;
  }
  return count;
}

export function differentArrangements(
  first: Arrangement,
  second: Arrangement,
  centreOf: CentreOf,
): boolean {
  return differenceCount(first, second, centreOf) >= MIN_DIFFERENCE;
}
