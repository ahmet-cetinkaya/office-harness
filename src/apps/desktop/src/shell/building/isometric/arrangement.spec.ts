// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, spyOn, test } from "bun:test";

import { CEO_FLOOR_ID, NO_TEAM_FLOOR_ID } from "../building";
import {
  arrangementOf,
  differenceCount,
  differentArrangements,
  fittingPositions,
  fitsAt,
  minimumKindsOf,
  slotCentreOf,
  slotsOf,
  subPositionCount,
  type ArrangedProp,
  type Arrangement,
  type ArrangementInput,
} from "./arrangement";
import { CEO_FLOOR_COLUMNS } from "../floor-layout";
import { fakeClock } from "./fake-clock";
import {
  PLACEABLE_ROOM_KINDS,
  ROOM_FOOTPRINTS,
  type RoomKind,
} from "./furniture-kinds";
import { hashText, seededPicker } from "./prop-identity";

const WIDEST_COLUMNS = 5;
const EIGHT_DESKS = 8;
const TEAM_INPUT: ArrangementInput = {
  floorKey: "team-alpha",
  columns: WIDEST_COLUMNS,
  deskCount: EIGHT_DESKS,
};
/** The CEO floor with the CEO alone: the only CEO floor that SC-001 counts. */
const CEO_ONLY_DESK = 1;
const REPEATED_CALLS = 1_000;
const SAMPLE_TEAM_COUNT = 150;
const MAX_DESKS = 14;
const LEAD_SLOT = "lead:back-left";
const LEAD_MIDDLE_SLOT = "lead:left-middle";
const centreAtFiveColumns = slotCentreOf(WIDEST_COLUMNS);

/** The seed text of the SC-002 check: the first line of research.md. */
const SC002_SEED = "0064-sc002";
const OFFICES = 1_000;
const TEAMS_PER_OFFICE = 10;
const MAX_NON_DIFFERENT_PAIRS = 1;
const REQUIRED_SHARE = 0.9;
const ID_DRAWS = 2;
const HEX_RADIX = 16;
const UINT32_RANGE = 4_294_967_296;

/** The desk columns that a floor really has at its widest: the CEO floor is narrower. */
function columnsOfFloor(floorKey: string): number {
  return floorKey === CEO_FLOOR_ID ? CEO_FLOOR_COLUMNS : WIDEST_COLUMNS;
}

function baseSlotOf(slot: string): string {
  return slot.split("/")[0];
}

function sampleInputs(): ArrangementInput[] {
  const floorKeys = [
    CEO_FLOOR_ID,
    NO_TEAM_FLOOR_ID,
    ...Array.from({ length: SAMPLE_TEAM_COUNT }, (_, id) => `team-${id}`),
  ];
  return floorKeys.flatMap((floorKey) =>
    Array.from(
      { length: columnsOfFloor(floorKey) },
      (_, index) => index + 1,
    ).flatMap((columns) =>
      Array.from({ length: MAX_DESKS }, (_, index) => ({
        floorKey,
        columns,
        deskCount: index + 1,
      })),
    ),
  );
}

function prop(kind: RoomKind, slot: string): ArrangedProp {
  return { kind, slot };
}

/** Every slot of a floor: the lead slot, the floor slots, and the second lead slot. */
function everySlotOf(input: ArrangementInput) {
  const { leadSlot, floorSlots, leadMiddleSlot } = slotsOf(input);
  return [leadSlot, ...floorSlots, leadMiddleSlot].filter(
    (slot) => slot !== null,
  );
}

/** The most distinct kinds that one kind per slot can reach, where a slot may stay empty. */
function mostDistinctKinds(kindsPerSlot: readonly RoomKind[][]): number {
  let reachable = new Map<string, number>([["", 0]]);
  for (const kinds of kindsPerSlot) {
    const next = new Map(reachable);
    for (const chosen of reachable.keys()) {
      for (const kind of kinds) {
        const union = [
          ...new Set([...chosen.split(",").filter(Boolean), kind]),
        ];
        next.set(union.sort().join(","), union.length);
      }
    }
    reachable = next;
  }
  return Math.max(...reachable.values());
}

function distinctKindsOf(arrangement: Arrangement): number {
  return new Set(arrangement.map((entry) => entry.kind)).size;
}

describe("arrangementOf identity (0064/FR-002)", () => {
  test("returns the same list on 1,000 calls", () => {
    const first = arrangementOf(TEAM_INPUT);
    for (let call = 0; call < REPEATED_CALLS; call++) {
      expect(arrangementOf(TEAM_INPUT)).toEqual(first);
    }
  });

  test("returns the same list in a new module instance, as after a restart", async () => {
    const freshPath = "./arrangement.ts?after-restart";
    const fresh = (await import(freshPath)) as typeof import("./arrangement");
    expect(fresh.arrangementOf).not.toBe(arrangementOf);
    expect(fresh.arrangementOf(TEAM_INPUT)).toEqual(arrangementOf(TEAM_INPUT));
  });

  test("differs when only the team changes", () => {
    const other = { ...TEAM_INPUT, floorKey: "team-beta" };
    expect(arrangementOf(other)).not.toEqual(arrangementOf(TEAM_INPUT));
  });

  test("ignores the time and chance", () => {
    const expected = arrangementOf(TEAM_INPUT);
    const { advance } = fakeClock();
    const now = spyOn(Date, "now").mockReturnValue(1);
    const random = spyOn(Math, "random");
    advance(86_400_000);
    now.mockReturnValue(2 ** 40);
    try {
      expect(arrangementOf(TEAM_INPUT)).toEqual(expected);
      expect(random).not.toHaveBeenCalled();
    } finally {
      now.mockRestore();
      random.mockRestore();
    }
  });
});

describe("arrangementOf invariants (0064/D2)", () => {
  const inputs = sampleInputs();

  test("holds only kinds of the closed list that have a slot", () => {
    for (const input of inputs) {
      for (const { kind } of arrangementOf(input)) {
        expect(PLACEABLE_ROOM_KINDS).toContain(kind);
        expect(ROOM_FOOTPRINTS[kind].hasSlot).toBe(true);
      }
    }
  });

  test("never places the wall board", () => {
    for (const input of inputs) {
      expect(arrangementOf(input).map((entry) => entry.kind)).not.toContain(
        "wall-board",
      );
    }
  });

  test("uses each slot at most once and only slots that exist", () => {
    for (const input of inputs) {
      const existing = everySlotOf(input).map((slot) => slot.name);
      const used = arrangementOf(input).map((entry) => baseSlotOf(entry.slot));
      expect(new Set(used).size).toBe(used.length);
      for (const name of used) expect(existing).toContain(name);
    }
  });

  test("never puts a kind in a slot whose capacity it exceeds", () => {
    for (const input of inputs) {
      const slots = everySlotOf(input);
      for (const { kind, slot } of arrangementOf(input)) {
        const home = slots.find(
          (candidate) => candidate.name === baseSlotOf(slot),
        );
        expect(home?.kinds).toContain(kind);
      }
    }
  });

  test("holds at least the smaller of the SC-001 minimum and what the slots allow, without the second lead slot (0064/D6)", () => {
    for (const input of inputs) {
      const { leadSlot, floorSlots } = slotsOf(input);
      const slots = [leadSlot, ...floorSlots].filter((slot) => slot !== null);
      const allowed = mostDistinctKinds(
        slots.map((slot) =>
          slot.kinds.filter(
            (kind) => fittingPositions(input, slot, kind).length > 0,
          ),
        ),
      );
      const withoutMiddle = arrangementOf(input).filter(
        (entry) => entry.slot !== LEAD_MIDDLE_SLOT,
      );
      expect(distinctKindsOf(withoutMiddle)).toBeGreaterThanOrEqual(
        Math.min(minimumKindsOf(input.floorKey), allowed),
      );
    }
  });

  test("meets the SC-001 minimum of each floor type at 8 desks and 5 columns", () => {
    const distinctOf = (floorKey: string) =>
      new Set(
        arrangementOf({
          ...TEAM_INPUT,
          floorKey,
          columns: columnsOfFloor(floorKey),
          deskCount: floorKey === CEO_FLOOR_ID ? CEO_ONLY_DESK : EIGHT_DESKS,
        }).map((entry) => entry.kind),
      ).size;
    expect(distinctOf(CEO_FLOOR_ID)).toBeGreaterThanOrEqual(2);
    expect(distinctOf(NO_TEAM_FLOOR_ID)).toBeGreaterThanOrEqual(3);
    for (let id = 0; id < SAMPLE_TEAM_COUNT; id++) {
      expect(distinctOf(`team-${id}`)).toBeGreaterThanOrEqual(4);
    }
  });

  test("repeats a kind only after the minimum is met, except in the two lead slots", () => {
    for (const input of inputs) {
      const minimum = minimumKindsOf(input.floorKey);
      const drawn = arrangementOf(input);
      drawn.forEach((entry, index) => {
        const earlier = drawn.slice(0, index);
        const isRepeat = earlier.some((other) => other.kind === entry.kind);
        const isLeadSlot = [LEAD_SLOT, LEAD_MIDDLE_SLOT].includes(entry.slot);
        if (!isRepeat || isLeadSlot) return;
        const distinctBefore = new Set(earlier.map((other) => other.kind)).size;
        expect(distinctBefore).toBeGreaterThanOrEqual(minimum);
      });
    }
  });

  test("draws the lead slot first and always gives it a kind on a team floor", () => {
    for (const input of inputs.filter((one) =>
      one.floorKey.startsWith("team-"),
    )) {
      expect(arrangementOf(input)[0]).toEqual(prop("floor-lamp", LEAD_SLOT));
    }
    for (const floorKey of [CEO_FLOOR_ID, NO_TEAM_FLOOR_ID]) {
      const slots = arrangementOf({ ...TEAM_INPUT, floorKey }).map(
        (entry) => entry.slot,
      );
      expect(slots).not.toContain(LEAD_SLOT);
    }
  });

  test("draws the second lead slot last, with the water point, only on a team floor where it fits (0064/D6, OD-22)", () => {
    for (const input of inputs) {
      const drawn = arrangementOf(input);
      const middle = drawn.filter((entry) => entry.slot === LEAD_MIDDLE_SLOT);
      if (!input.floorKey.startsWith("team-")) {
        expect(middle).toEqual([]);
        continue;
      }
      if (!fitsAt(input, LEAD_MIDDLE_SLOT, "water-point")) {
        expect(middle).toEqual([]);
        continue;
      }
      expect(middle).toEqual([prop("water-point", LEAD_MIDDLE_SLOT)]);
      expect(drawn.at(-1)).toEqual(prop("water-point", LEAD_MIDDLE_SLOT));
    }
  });

  test("never puts seating in side-wall:1 (0064/OD-23)", () => {
    for (const input of inputs) {
      const seatings = arrangementOf(input).filter(
        (entry) =>
          entry.kind === "seating" && baseSlotOf(entry.slot) === "side-wall:1",
      );
      expect(seatings).toEqual([]);
    }
  });

  test("keeps the sub-positions of a slot further apart than its widest kind", () => {
    for (const input of inputs) {
      const centreOf = slotCentreOf(input.columns);
      for (const slot of everySlotOf(input)) {
        const widest = Math.max(
          ...slot.kinds.map((kind) => ROOM_FOOTPRINTS[kind].width),
        );
        const centres = Array.from(
          { length: subPositionCount(input.columns, slot.name) },
          (_, index) => centreOf(`${slot.name}/${index}`),
        );
        for (const [index, first] of centres.entries()) {
          for (const second of centres.slice(index + 1)) {
            expect(
              Math.hypot(first.x - second.x, first.z - second.z),
            ).toBeGreaterThan(widest);
          }
        }
      }
    }
  });

  test("lists the slots of 8 desks at 5 columns from the table of research R1", () => {
    const { leadSlot, floorSlots, leadMiddleSlot } = slotsOf(TEAM_INPUT);
    expect(leadSlot).toEqual({ name: LEAD_SLOT, kinds: ["floor-lamp"] });
    expect(leadMiddleSlot).toEqual({
      name: LEAD_MIDDLE_SLOT,
      kinds: ["water-point"],
    });
    expect(centreAtFiveColumns(LEAD_SLOT)).toEqual({ x: 14, z: 28 });
    expect(centreAtFiveColumns(LEAD_MIDDLE_SLOT)).toEqual({ x: 18, z: 66 });
    expect(floorSlots.map((slot) => slot.name)).toEqual([
      "margin-end:0",
      "side-wall:0",
      "margin-end:1",
      "side-wall:1",
      "cell:1:3",
      "cell:1:4",
    ]);
    expect(centreAtFiveColumns("margin-end:0/2")).toEqual({ x: 1022, z: 316 });
    expect(centreAtFiveColumns("side-wall:1")).toEqual({ x: 1088, z: 472 });
    expect(centreAtFiveColumns("cell:1:3/0")).toEqual({ x: 684, z: 308 });
    expect(centreAtFiveColumns("cell:1:4/1")).toEqual({ x: 876, z: 396 });
  });
});

describe("the slots of floors of one row and of three rows (0064/D2)", () => {
  /** The rooms are 252 units deep on a team floor and 180 on the No team floor, at one row. */
  const ONE_ROW_SUB_POSITIONS = { team: 2, "no-team": 1 } as const;
  const ROW_PITCH = 352;

  test("a floor of one row has no cell slot, whatever its desk count", () => {
    for (const columns of [2, 3, 5]) {
      for (let deskCount = 1; deskCount <= columns; deskCount++) {
        const { floorSlots } = slotsOf({
          floorKey: "team-alpha",
          columns,
          deskCount,
        });
        expect(floorSlots.some(({ name }) => name.startsWith("cell:"))).toBe(
          false,
        );
      }
    }
  });

  test("a floor of one row places no prop past the sub-positions that lie inside its room", () => {
    const cases = [
      ...Array.from({ length: SAMPLE_TEAM_COUNT }, (_, id) => ({
        floorKey: `team-${id}`,
        limit: ONE_ROW_SUB_POSITIONS.team,
      })),
      { floorKey: NO_TEAM_FLOOR_ID, limit: ONE_ROW_SUB_POSITIONS["no-team"] },
    ];
    for (const { floorKey, limit } of cases) {
      for (const { slot } of arrangementOf({
        floorKey,
        columns: 5,
        deskCount: 5,
      })) {
        const index = Number(slot.split("/")[1] ?? 0);
        expect(index).toBeLessThan(limit);
      }
    }
  });

  test("a cell of a later last row lies one row pitch deeper per row", () => {
    const firstRow = slotCentreOf(5)("cell:1:3/0");
    expect(slotCentreOf(5)("cell:2:3/0")).toEqual({
      x: firstRow.x,
      z: firstRow.z + ROW_PITCH,
    });
    expect(slotCentreOf(5)("cell:3:4/1").z).toBe(396 + 2 * ROW_PITCH);
  });

  test("the right slot of the CEO office keeps its offset from the CEO desk at every room width", () => {
    const CEO_DESK_TO_RIGHT_SLOT = 216;
    for (const roomWidth of [408, 500, 599, 600]) {
      const roomMiddle = roomWidth / 2;
      expect(slotCentreOf(3, roomWidth)("ceo-office:right").x).toBe(
        roomMiddle + CEO_DESK_TO_RIGHT_SLOT,
      );
    }
  });
});

describe("differentArrangements (SPEC Terms, 0064/D2)", () => {
  const base: Arrangement = [
    prop("floor-lamp", LEAD_SLOT),
    prop("cabinet", "margin-end:0/0"),
    prop("seating", "side-wall:1"),
    prop("water-point", "cell:1:3/0"),
  ];

  test("does not differ for the same list", () => {
    expect(differentArrangements(base, base, centreAtFiveColumns)).toBe(false);
  });

  test("does not differ when one prop moved far", () => {
    const moved = base.map((entry) =>
      entry.kind === "cabinet" ? prop("cabinet", "margin-end:0/3") : entry,
    );
    expect(differenceCount(base, moved, centreAtFiveColumns)).toBe(1);
    expect(differentArrangements(base, moved, centreAtFiveColumns)).toBe(false);
  });

  test("does not differ when a prop moved only a little", () => {
    const nudged = base.map((entry) =>
      entry.kind === "water-point" ? prop("water-point", "cell:1:3/1") : entry,
    );
    expect(differentArrangements(base, nudged, centreAtFiveColumns)).toBe(
      false,
    );
  });

  test("differs when two props moved far", () => {
    const moved = base.map((entry) => {
      if (entry.kind === "cabinet") return prop("cabinet", "margin-end:0/3");
      if (entry.kind === "water-point")
        return prop("water-point", "cell:1:4/1");
      return entry;
    });
    expect(differentArrangements(base, moved, centreAtFiveColumns)).toBe(true);
  });

  test("differs when one kind is replaced by another", () => {
    const replaced = base.map((entry) =>
      entry.kind === "cabinet" ? prop("floor-lamp", entry.slot) : entry,
    );
    expect(differenceCount(base, replaced, centreAtFiveColumns)).toBe(2);
    expect(differentArrangements(base, replaced, centreAtFiveColumns)).toBe(
      true,
    );
  });

  test("pairs a repeated kind by the least total distance", () => {
    const first: Arrangement = [
      prop("cabinet", "margin-end:0/0"),
      prop("cabinet", "margin-end:0/3"),
    ];
    const second: Arrangement = [
      prop("cabinet", "margin-end:0/3"),
      prop("cabinet", "margin-end:0/0"),
    ];
    expect(differenceCount(first, second, centreAtFiveColumns)).toBe(0);
  });
});

describe("SC-002 guide (report only, seed of research R1)", () => {
  function teamIdFrom(next: () => number): string {
    return Array.from({ length: ID_DRAWS }, () =>
      Math.floor(next() * UINT32_RANGE)
        .toString(HEX_RADIX)
        .padStart(8, "0"),
    ).join("-");
  }

  function nonDifferentPairs(floors: readonly Arrangement[]): number {
    let count = 0;
    floors.forEach((first, index) => {
      for (const second of floors.slice(index + 1)) {
        if (!differentArrangements(first, second, centreAtFiveColumns)) count++;
      }
    });
    return count;
  }

  test("prints the share of offices with at most 1 pair that does not differ", () => {
    const next = seededPicker(hashText(SC002_SEED));
    let goodOffices = 0;
    for (let office = 0; office < OFFICES; office++) {
      const floors = Array.from({ length: TEAMS_PER_OFFICE }, () =>
        arrangementOf({
          floorKey: teamIdFrom(next),
          columns: WIDEST_COLUMNS,
          deskCount: EIGHT_DESKS,
        }),
      );
      if (nonDifferentPairs(floors) <= MAX_NON_DIFFERENT_PAIRS) goodOffices++;
    }
    const share = goodOffices / OFFICES;
    console.log(
      `SC-002 guide (seed ${SC002_SEED}): share ${share.toFixed(3)} of ${OFFICES} offices (required ${REQUIRED_SHARE}); report only`,
    );
  });
});
