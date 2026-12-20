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
 * The arrangement of the room props of a floor (0064/D2, 0089). An
 * arrangement is a list of `{ kind, slot }`. A slot is a named place against
 * a wall, so every prop backs onto a wall as it would in a real office, and
 * no prop stands in the middle of the floor or between the desks (0089). The
 * list is a pure function of the floor key, the columns, and the desk count:
 * no name, floor number, time, or chance is read.
 *
 * Each slot holds at most one prop. The slots of the open floor stand in a
 * line along each side wall, from the back wall forward, and a prop there
 * turns to face into the room. The wall board has no slot (research
 * R1), so no arrangement places it.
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

/**
 * A point on the floor, in world units from the left wall and the back wall.
 * For a slot against a side wall, `x` is where the back of its prop meets
 * the wall.
 */
export interface SlotCentre {
  x: number;
  z: number;
}

/** The slot centre of a placed prop, by the slot name it stands in. */
export type CentreOf = (slot: string) => SlotCentre;

/**
 * Where the front of a prop looks: toward the viewer, or into the room from
 * a side wall (`left` from the right wall, `right` from the left wall).
 */
export type Facing = "front" | "left" | "right";

export interface Slot {
  name: string;
  /** The kinds whose footprint cap fits the slot (capacity, OD-18). */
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

/** Chance, after the minimum is met, that a kind not yet on the floor takes a free slot. */
const EXTRA_KIND_ODDS = 0.5;

/** The gap between the back of a prop and the wall it backs onto. */
export const WALL_GAP = 6;
/** The slot families along the side walls, and where a prop in each looks. */
const SIDE_WALL_FACING = {
  "left-wall": "right",
  "side-wall": "left",
} as const satisfies Record<string, Facing>;
type SideWallFamily = keyof typeof SIDE_WALL_FACING;
const SIDE_WALL_FAMILIES = Object.keys(SIDE_WALL_FACING) as SideWallFamily[];
/** Each side wall holds at most this many slots. */
const SIDE_WALL_SLOT_COUNT = 5;
/**
 * On a team floor, the first slots of the left wall lie inside the lead room
 * in the back left corner; the lead room has slots of its own.
 */
export const LEFT_WALL_SLOTS_IN_LEAD_ROOM = 2;
/** From the back wall to the first wall slot, clear of the shelf and the plant in the back corner. */
const SIDE_WALL_FIRST_Z = 84;
/** From one wall slot to the next: more than the longest kind, so two props never touch. */
const SIDE_WALL_PITCH = 88;
/** The lead room slots of research R5, from the outer face of its left wall and the back wall. */
const LEAD_CENTRE: SlotCentre = { x: 14, z: 28 };
const LEAD_MIDDLE_CENTRE: SlotCentre = { x: 18, z: 66 };
/** The left slot of the CEO office, from the left wall, and the depth of both CEO office slots (R1). */
const CEO_LEFT_X = 26;
const CEO_SLOT_Z = 100;

const LEAD_SLOT_NAME = "lead:back-left";
const LEAD_MIDDLE_SLOT: Slot = {
  name: "lead:left-middle",
  // A lamp here would stand in front of the lamp of the first slot and hide it (OD-22).
  kinds: ["water-point"],
};
const CEO_LEFT_SLOT_NAME = "ceo-office:left";
const CEO_RIGHT_SLOT_NAME = "ceo-office:right";

const CEO_SLOTS: readonly Slot[] = [
  { name: CEO_LEFT_SLOT_NAME, kinds: ["water-point", "floor-lamp"] },
  {
    name: CEO_RIGHT_SLOT_NAME,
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

/**
 * Slots whose capacity leaves out a kind that fits but would not show: along
 * the right wall a nearer prop can hide more than half of a thin or low prop
 * behind it (0064/OD-23).
 */
const KINDS_HIDDEN_AT: Readonly<Record<string, readonly RoomKind[]>> = {
  "side-wall:1": ["water-point", "floor-lamp"],
  "side-wall:4": ["seating"],
};

function sideWallSlotOf(name: string): Slot {
  const hidden = KINDS_HIDDEN_AT[name] ?? [];
  return {
    name,
    kinds: PLACEABLE_ROOM_KINDS.filter((kind) => !hidden.includes(kind)),
  };
}

function sideWallSlots(hasLeadRoom: boolean): Slot[] {
  return SIDE_WALL_FAMILIES.flatMap((family) => {
    const first =
      hasLeadRoom && family === "left-wall" ? LEFT_WALL_SLOTS_IN_LEAD_ROOM : 0;
    return Array.from({ length: SIDE_WALL_SLOT_COUNT - first }, (_, offset) =>
      sideWallSlotOf(`${family}:${first + offset}`),
    );
  });
}

/** The slots that exist for a floor: they depend only on its type. */
export function slotsOf(input: ArrangementInput): FloorSlots {
  const type = floorTypeOf(input.floorKey);
  if (type === "ceo") {
    return { leadSlot: null, floorSlots: CEO_SLOTS, leadMiddleSlot: null };
  }
  const isTeam = type === "team";
  const leadSlot = isTeam
    ? { name: LEAD_SLOT_NAME, kinds: ["floor-lamp" as const] }
    : null;
  return {
    leadSlot,
    floorSlots: sideWallSlots(isTeam),
    leadMiddleSlot: isTeam ? LEAD_MIDDLE_SLOT : null,
  };
}

interface SideWallSpot {
  family: SideWallFamily;
  index: number;
}

function sideWallSpotOf(slot: string): SideWallSpot | null {
  const [family, index, ...rest] = slot.split(":");
  const isSideWall =
    rest.length === 0 && SIDE_WALL_FAMILIES.some((name) => name === family);
  if (!isSideWall || !/^\d+$/.test(index ?? "")) return null;
  return { family: family as SideWallFamily, index: Number(index) };
}

/** Where the prop of `slot` looks: a prop against a side wall faces into the room. */
export function facingOf(slot: string): Facing {
  if (slot === CEO_RIGHT_SLOT_NAME) return "left";
  const spot = sideWallSpotOf(slot);
  return spot === null ? "front" : SIDE_WALL_FACING[spot.family];
}

/** The width (`x`) and depth (`z`) that `kind` takes on the floor, turned with its facing. */
export function floorFootprintOf(
  kind: RoomKind,
  facing: Facing,
): { x: number; z: number } {
  const { width, depth } = ROOM_FOOTPRINTS[kind];
  return facing === "front" ? { x: width, z: depth } : { x: depth, z: width };
}

/**
 * The centre of each slot, in world units from the left wall, for a room
 * `roomWidth` wide. A slot against the right wall follows that wall, so its
 * prop keeps its back to the wall at every width (0089).
 */
export function slotCentreOf(roomWidth: number): CentreOf {
  const rightWall = roomWidth - WALL_GAP;
  return (slot) => {
    const spot = sideWallSpotOf(slot);
    if (spot !== null) {
      return {
        x: spot.family === "side-wall" ? rightWall : WALL_GAP,
        z: SIDE_WALL_FIRST_Z + spot.index * SIDE_WALL_PITCH,
      };
    }
    if (slot === LEAD_SLOT_NAME) return LEAD_CENTRE;
    if (slot === LEAD_MIDDLE_SLOT.name) return LEAD_MIDDLE_CENTRE;
    if (slot === CEO_LEFT_SLOT_NAME) return { x: CEO_LEFT_X, z: CEO_SLOT_Z };
    if (slot === CEO_RIGHT_SLOT_NAME) return { x: rightWall, z: CEO_SLOT_Z };
    throw new Error(`Unknown prop slot: ${slot}`);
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

/**
 * The key of a slot in the fit table: the floor type, the columns, the rows
 * (at most as many as the table was measured with), and the slot (0064/T12a).
 */
export function fitKeyOf(input: ArrangementInput, slot: string): string {
  const { floorKey, columns, deskCount } = input;
  const rows = Math.min(
    Math.ceil(deskCount / columns),
    Math.ceil(FIT_TABLE_MAX_DESKS / columns),
  );
  return [floorTypeOf(floorKey), columns, rows, slot].join("|");
}

/**
 * Whether `kind` was measured to be placed, not left out, at `slot` of the
 * floor at the widest width of its columns (0064/T12a, OD-18). A slot that the
 * table does not list holds no kind.
 */
export function fitsAt(
  input: ArrangementInput,
  slot: string,
  kind: RoomKind,
): boolean {
  return FIT_TABLE[fitKeyOf(input, slot)]?.includes(kind) ?? false;
}

/** Whether the draw may put `kind` in `slot`: the slot can hold it and it was measured to fit. */
export function canHold(
  input: ArrangementInput,
  slot: Slot,
  kind: RoomKind,
): boolean {
  return slot.kinds.includes(kind) && fitsAt(input, slot.name, kind);
}

/** Puts `kind` in `slot` where it fits; leaves it out where it does not. */
function placeKind(draft: Draft, slot: Slot, kind: RoomKind): void {
  if (!canHold(draft.input, slot, kind)) return;
  draft.props.push({ kind, slot: slot.name });
}

function hasKind(draft: Draft, kind: RoomKind): boolean {
  return draft.props.some((prop) => prop.kind === kind);
}

/** Whether `kind` already stands on the open floor, outside the lead room (0089/FR-003). */
function isOnOpenFloor(draft: Draft, kind: RoomKind): boolean {
  return draft.props.some(
    (prop) => prop.kind === kind && prop.slot !== LEAD_SLOT_NAME,
  );
}

/** Takes the first free slot that can hold `kind` out of `free` and puts the kind there. */
function placeInFreeSlot(draft: Draft, free: Slot[], kind: RoomKind): void {
  const at = free.findIndex((slot) => canHold(draft.input, slot, kind));
  if (at < 0) return;
  placeKind(draft, free.splice(at, 1)[0], kind);
}

interface Placing {
  kind: RoomKind;
  slot: Slot;
}

/**
 * The first placings, in the seeded order of `kinds` and `free`, that put
 * `needed` kinds in different free slots, or the most kinds that fit when no
 * placing reaches `needed`. A search, so that an early kind never takes the
 * only slot that a later kind fits.
 */
function placingsOf(
  input: ArrangementInput,
  kinds: readonly RoomKind[],
  free: readonly Slot[],
  needed: number,
): Placing[] {
  if (needed <= 0 || kinds.length === 0) return [];
  const [kind, ...rest] = kinds;
  let best = placingsOf(input, rest, free, needed);
  for (const slot of free) {
    if (best.length >= needed) break;
    if (!canHold(input, slot, kind)) continue;
    const others = free.filter((other) => other !== slot);
    const withKind = [
      { kind, slot },
      ...placingsOf(input, rest, others, needed - 1),
    ];
    if (withKind.length > best.length) best = withKind;
  }
  return best;
}

/** Puts each kind still missing in a seeded free slot that can hold it, up to the minimum. */
function fillMinimum(
  draft: Draft,
  slots: readonly Slot[],
  minimum: number,
): Slot[] {
  const free = shuffled(slots, draft.next);
  const missing = shuffled(PLACEABLE_ROOM_KINDS, draft.next).filter(
    (kind) => !hasKind(draft, kind),
  );
  const needed = minimum - distinctKindCount(draft.props);
  for (const { kind, slot } of placingsOf(draft.input, missing, free, needed)) {
    placeKind(draft, slot, kind);
    free.splice(free.indexOf(slot), 1);
  }
  return free;
}

/**
 * Once the minimum is met, a kind not yet on the open floor may take a free
 * slot too. No kind stands twice on the open floor, so the room never reads
 * as scattered copies of one piece (0089/FR-003).
 */
function addOtherKinds(draft: Draft, freeSlots: Slot[]): void {
  for (const kind of shuffled(PLACEABLE_ROOM_KINDS, draft.next)) {
    if (draft.next() >= EXTRA_KIND_ODDS) continue;
    if (isOnOpenFloor(draft, kind)) continue;
    placeInFreeSlot(draft, freeSlots, kind);
  }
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
    addOtherKinds(draft, freeSlots);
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
