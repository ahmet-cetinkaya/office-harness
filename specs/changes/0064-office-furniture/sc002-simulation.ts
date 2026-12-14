// SPDX-License-Identifier: AGPL-3.0-or-later

/*
 * The seeded SC-002 check of 0064 (plan D2, T1). It draws a drafted
 * `arrangementOf` over the slot table of research.md (R1) for 1,000 offices of
 * 10 random team ids, each team floor with 8 desks at 5 desk columns in a
 * middle region 1200 CSS px wide, and counts the offices with at most 1 pair of
 * floors that does not differ. "Differ" is the definition of the spec Terms:
 * props are paired by kind first, then by nearest place (for a kind that
 * repeats, the pairing with the least total distance, ties by slot name); the
 * count is the props with no partner plus the pairs that stand further apart
 * than the width of the wider prop of the pair; two floors differ when the
 * count is at least 2.
 *
 * Run: bun specs/changes/0064-office-furniture/sc002-simulation.ts
 * The seed is the first line of research.md and is never changed to pass.
 */

import { readFileSync } from "node:fs";

type Kind = "cabinet" | "seating" | "water" | "lamp";

interface Position {
  /** From the left wall of the room, in world units. */
  x: number;
  /** From the back wall, in world units. */
  z: number;
}

interface Slot {
  name: string;
  family: "lead" | "margin-end" | "side-wall" | "cell" | "ceo-office";
  /** The kinds whose footprint cap fits at every sub-position at the widest width (R1). */
  kinds: readonly Kind[];
  positions: readonly Position[];
}

interface Prop {
  kind: Kind;
  slot: string;
  position: Position;
}

interface Levers {
  /** (a) after the SC-001 minimum, a further slot may take a kind again. */
  isRepeatAllowed: boolean;
  /** (b) a deep slot takes one of its sub-positions. */
  hasSubPositions: boolean;
  /** (c) the side-wall family adds slots. */
  hasSideWall: boolean;
}

/** The widths of the footprint caps (D4), in world units. */
const KIND_WIDTH: Record<Kind, number> = {
  cabinet: 56,
  seating: 64,
  water: 24,
  lamp: 14,
};
const FLOOR_KINDS: readonly Kind[] = ["cabinet", "seating", "water", "lamp"];

const COLUMN = 192;
const ROOM_PADDING = 12;
/** The strip lanes beside the last column, from the right edge of the grid. */
const LANE_INNER = 50;
const LANE_OUTER = 116;
const GRID_COLUMNS = 5;
/** The right edge of the desk grid: 12 units of room padding plus the columns. */
const GRID_RIGHT = ROOM_PADDING + GRID_COLUMNS * COLUMN;

const OFFICES = 1_000;
const TEAMS_PER_OFFICE = 10;
const REQUIRED_SHARE = 0.9;
const MAX_NON_DIFFERENT_PAIRS = 1;
const MIN_DIFFERENCE = 2;
const REPEAT_ODDS = 0.5;

/** SC-001 minimum of new kinds on a floor (OD-13 floors: team 3, CEO 1, No team 2). */
const MINIMUM_KINDS = { team: 4, ceo: 2, noTeam: 3 } as const;

const DEEP_ROW_ZONE = [140, 228, 316, 404] as const;
const LAST_ROW_Z = 472;
const CELL_ZONE = [308, 396] as const;

/** The lead room lamp stands in the back left corner (research R5). */
const LEAD_LAMP: Position = { x: 14, z: 28 };

const ALL_KINDS_SLOTS = (levers: Levers): Slot[] => [
  {
    name: "margin-end:0",
    family: "margin-end",
    kinds: FLOOR_KINDS,
    positions: DEEP_ROW_ZONE.map((z) => ({ x: GRID_RIGHT + LANE_INNER, z })),
  },
  ...(levers.hasSideWall
    ? [
        {
          name: "side-wall:0",
          family: "side-wall" as const,
          kinds: FLOOR_KINDS,
          positions: DEEP_ROW_ZONE.map((z) => ({
            x: GRID_RIGHT + LANE_OUTER,
            z,
          })),
        },
      ]
    : []),
  {
    name: "margin-end:1",
    family: "margin-end",
    kinds: FLOOR_KINDS,
    positions: [{ x: GRID_RIGHT + LANE_INNER, z: LAST_ROW_Z }],
  },
  ...(levers.hasSideWall
    ? [
        {
          name: "side-wall:1",
          family: "side-wall" as const,
          // Seating here hides behind a plant of the 0051 set (OD-23).
          kinds: FLOOR_KINDS.filter((kind) => kind !== "seating"),
          positions: [{ x: GRID_RIGHT + LANE_OUTER, z: LAST_ROW_Z }],
        },
      ]
    : []),
  {
    name: "cell:1:3",
    family: "cell",
    kinds: FLOOR_KINDS,
    positions: CELL_ZONE.map((z) => ({ x: ROOM_PADDING + COLUMN * 3.5, z })),
  },
  {
    name: "cell:1:4",
    family: "cell",
    kinds: FLOOR_KINDS,
    positions: CELL_ZONE.map((z) => ({ x: ROOM_PADDING + COLUMN * 4.5, z })),
  },
];

const LEAD_SLOT: Slot = {
  name: "lead:back-left",
  family: "lead",
  kinds: ["lamp"],
  positions: [LEAD_LAMP],
};

/** The second lead room slot: drawn last, never counted toward the minimum (D6, OD-22). */
const LEAD_MIDDLE_SLOT: Slot = {
  name: "lead:left-middle",
  family: "lead",
  kinds: ["water"],
  positions: [{ x: 18, z: 66 }],
};

/** The CEO office beside the CEO desk (one row, 3 columns). */
const CEO_SLOTS: Slot[] = [
  {
    name: "ceo-office:left",
    family: "ceo-office",
    kinds: ["water", "lamp"],
    positions: [{ x: 2, z: 100 }],
  },
  {
    name: "ceo-office:right",
    family: "ceo-office",
    kinds: ["cabinet", "seating", "water"],
    positions: [{ x: COLUMN * 2.625, z: 100 }],
  },
];

const FULL_LEVERS: Levers = {
  isRepeatAllowed: true,
  hasSubPositions: true,
  hasSideWall: true,
};

/* The seeded helpers of D1: 32-bit FNV-1a over UTF-8 and mulberry32. */

const FNV_OFFSET = 0x811c9dc5;
const FNV_PRIME = 0x01000193;

function hashText(text: string): number {
  let hash = FNV_OFFSET;
  for (const byte of new TextEncoder().encode(text)) {
    hash = Math.imul(hash ^ byte, FNV_PRIME) >>> 0;
  }
  return hash;
}

const MULBERRY_STEP = 0x6d2b79f5;
const UINT32_RANGE = 4_294_967_296;

function seededPicker(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + MULBERRY_STEP) >>> 0;
    let mixed = Math.imul(state ^ (state >>> 15), state | 1);
    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);
    return ((mixed ^ (mixed >>> 14)) >>> 0) / UINT32_RANGE;
  };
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
 * The drafted `arrangementOf`: the lead slot first, then the kinds missing
 * from the SC-001 minimum each in a seeded slot that can hold them, then
 * (lever a) a seeded kind in some of the slots that are left. Only the
 * floor key, the columns, and the desks are inputs.
 */
function arrangementOf(
  floorKey: string,
  floorSlots: readonly Slot[],
  minimumKinds: number,
  levers: Levers,
  leadSlot: Slot | null,
): Prop[] {
  const next = seededPicker(hashText(`${floorKey}|${GRID_COLUMNS}|8`));
  const props: Prop[] = [];
  const kinds = new Set<Kind>();
  const place = (slot: Slot, kind: Kind) => {
    const index = levers.hasSubPositions
      ? Math.floor(next() * slot.positions.length)
      : 0;
    props.push({ kind, slot: slot.name, position: slot.positions[index] });
    kinds.add(kind);
  };
  if (leadSlot !== null) place(leadSlot, leadSlot.kinds[0]);
  const order = shuffled(floorSlots, next);
  const free = [...order];
  for (const kind of shuffled(FLOOR_KINDS, next)) {
    if (kinds.size >= minimumKinds) break;
    if (kinds.has(kind)) continue;
    const at = free.findIndex((slot) => slot.kinds.includes(kind));
    if (at < 0) continue;
    place(free.splice(at, 1)[0], kind);
  }
  if (levers.isRepeatAllowed) {
    for (const slot of free) {
      if (next() >= REPEAT_ODDS) continue;
      place(slot, slot.kinds[Math.floor(next() * slot.kinds.length)]);
    }
  }
  if (leadSlot !== null) place(LEAD_MIDDLE_SLOT, LEAD_MIDDLE_SLOT.kinds[0]);
  return props;
}

/* The spec definition of different arrangements. */

function distance(first: Prop, second: Prop): number {
  return Math.hypot(
    first.position.x - second.position.x,
    first.position.z - second.position.z,
  );
}

function permutations<Item>(items: readonly Item[]): Item[][] {
  if (items.length <= 1) return [[...items]];
  return items.flatMap((item, index) =>
    permutations([...items.slice(0, index), ...items.slice(index + 1)]).map(
      (rest) => [item, ...rest],
    ),
  );
}

interface Pairing {
  /** Pairs of props, one from each floor. */
  pairs: [Prop, Prop][];
  unpaired: number;
}

/** Pairs the props of one kind with the least total distance, ties by slot name. */
function pairKind(first: Prop[], second: Prop[]): Pairing {
  const [few, many, isSwapped] =
    first.length <= second.length
      ? [first, second, false]
      : [second, first, true];
  const sortedFew = [...few].sort((a, b) => a.slot.localeCompare(b.slot));
  const sortedMany = [...many].sort((a, b) => a.slot.localeCompare(b.slot));
  let best: { total: number; pairs: [Prop, Prop][] } | null = null;
  for (const order of permutations(sortedMany)) {
    const chosen = order.slice(0, sortedFew.length);
    const pairs = sortedFew.map(
      (prop, index) =>
        (isSwapped ? [chosen[index], prop] : [prop, chosen[index]]) as [
          Prop,
          Prop,
        ],
    );
    const total = pairs.reduce((sum, [a, b]) => sum + distance(a, b), 0);
    if (best === null || total < best.total - 1e-9) best = { total, pairs };
  }
  return {
    pairs: best?.pairs ?? [],
    unpaired: many.length - few.length,
  };
}

function ofKind(props: readonly Prop[], kind: Kind): Prop[] {
  return props.filter((prop) => prop.kind === kind);
}

/** How many props of the two floors have no partner or stand too far from it. */
function differenceCount(
  first: readonly Prop[],
  second: readonly Prop[],
): number {
  let count = 0;
  for (const kind of FLOOR_KINDS) {
    const { pairs, unpaired } = pairKind(
      ofKind(first, kind),
      ofKind(second, kind),
    );
    count += unpaired;
    for (const [a, b] of pairs) {
      if (distance(a, b) > KIND_WIDTH[kind]) count += 1;
    }
  }
  return count;
}

function doFloorsDiffer(
  first: readonly Prop[],
  second: readonly Prop[],
): boolean {
  return differenceCount(first, second) >= MIN_DIFFERENCE;
}

/* The simulation. */

const HEX_RADIX = 16;
const ID_DRAWS = 2;

function teamIdFrom(next: () => number): string {
  return Array.from({ length: ID_DRAWS }, () =>
    Math.floor(next() * UINT32_RANGE)
      .toString(HEX_RADIX)
      .padStart(8, "0"),
  ).join("-");
}

function teamArrangement(teamId: string, levers: Levers): Prop[] {
  return arrangementOf(
    teamId,
    ALL_KINDS_SLOTS(levers),
    MINIMUM_KINDS.team,
    levers,
    LEAD_SLOT,
  );
}

interface Result {
  share: number;
  minimumDistinctKinds: number;
}

function simulate(seedText: string, levers: Levers): Result {
  const next = seededPicker(hashText(seedText));
  let goodOffices = 0;
  let minimumDistinctKinds = Infinity;
  for (let office = 0; office < OFFICES; office++) {
    const floors = Array.from({ length: TEAMS_PER_OFFICE }, () =>
      teamArrangement(teamIdFrom(next), levers),
    );
    let sameCount = 0;
    for (let a = 0; a < floors.length; a++) {
      minimumDistinctKinds = Math.min(
        minimumDistinctKinds,
        new Set(
          floors[a]
            .filter((prop) => prop.slot !== LEAD_MIDDLE_SLOT.name)
            .map((prop) => prop.kind),
        ).size,
      );
      for (let b = a + 1; b < floors.length; b++) {
        if (!doFloorsDiffer(floors[a], floors[b])) sameCount += 1;
      }
    }
    if (sameCount <= MAX_NON_DIFFERENT_PAIRS) goodOffices += 1;
  }
  return { share: goodOffices / OFFICES, minimumDistinctKinds };
}

function distinctKinds(props: readonly Prop[]): number {
  return new Set(props.map((prop) => prop.kind)).size;
}

const seedText = readFileSync(`${import.meta.dir}/research.md`, "utf8")
  .split("\n")[0]
  .trim();

const NO_LEVERS: Levers = {
  isRepeatAllowed: false,
  hasSubPositions: false,
  hasSideWall: false,
};
const steps: [string, Levers][] = [
  ["no lever", NO_LEVERS],
  ["lever a (repeat a kind)", { ...NO_LEVERS, isRepeatAllowed: true }],
  [
    "levers a and b (sub-positions)",
    { ...NO_LEVERS, isRepeatAllowed: true, hasSubPositions: true },
  ],
  ["levers a, b, and c (side-wall slots)", FULL_LEVERS],
];

console.log(
  `seed ${seedText}; ${OFFICES} offices of ${TEAMS_PER_OFFICE} team ids; 8 desks, ${GRID_COLUMNS} columns`,
);
for (const [label, levers] of steps) {
  const { share, minimumDistinctKinds } = simulate(seedText, levers);
  console.log(
    `${label}: share ${share.toFixed(3)} (offices with at most ${MAX_NON_DIFFERENT_PAIRS} pair that does not differ), fewest new kinds on a team floor ${minimumDistinctKinds}`,
  );
}
const full = simulate(seedText, FULL_LEVERS);
console.log(
  `SC-002 share with the three levers: ${full.share.toFixed(3)} (required ${REQUIRED_SHARE})`,
);
console.log(
  full.share >= REQUIRED_SHARE
    ? "SC-002 holds"
    : "SC-002 below the bar: early stop (OD-14)",
);

const ceo = arrangementOf(
  "ceo",
  CEO_SLOTS,
  MINIMUM_KINDS.ceo,
  FULL_LEVERS,
  null,
);
const noTeam = arrangementOf(
  "no-team",
  ALL_KINDS_SLOTS(FULL_LEVERS),
  MINIMUM_KINDS.noTeam,
  FULL_LEVERS,
  null,
);
console.log(
  `CEO floor (fixed seed): ${distinctKinds(ceo)} new kinds (SC-001 asks 2)`,
);
console.log(
  `No team floor of 8 (fixed seed): ${distinctKinds(noTeam)} new kinds (SC-001 asks 3)`,
);
