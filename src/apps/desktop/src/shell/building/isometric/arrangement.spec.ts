// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, spyOn, test } from "bun:test";

import { CEO_FLOOR_ID, NO_TEAM_FLOOR_ID } from "../building";
import {
  arrangementOf,
  canHold,
  differenceCount,
  differentArrangements,
  facingOf,
  fitsAt,
  floorFootprintOf,
  LEFT_WALL_SLOTS_IN_LEAD_ROOM,
  minimumKindsOf,
  slotCentreOf,
  slotsOf,
  WALL_GAP,
  type ArrangedProp,
  type Arrangement,
  type ArrangementInput,
  type CentreOf,
  type SlotCentre,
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
const LEAD_SLOTS = [LEAD_SLOT, LEAD_MIDDLE_SLOT];
/** The widest room of 5 desk columns (research R1). */
const WIDEST_ROOM_WIDTH = 1128;
const centreAtWidestRoom = slotCentreOf(WIDEST_ROOM_WIDTH);
const SIDE_WALL_FAMILIES = ["left-wall", "side-wall"];

/** The seed text of the SC-002 check: the first line of research.md. */
const SC002_SEED = "0064-sc002";
const OFFICES = 1_000;
const TEAMS_PER_OFFICE = 10;
const PAIRS_PER_OFFICE = (TEAMS_PER_OFFICE * (TEAMS_PER_OFFICE - 1)) / 2;
/** The largest share of pairs of team floors that may not differ (0089, modifies 0064/SC-002). */
const MAX_ALIKE_PAIR_SHARE = 0.1;
const ID_DRAWS = 2;
const HEX_RADIX = 16;
const UINT32_RANGE = 4_294_967_296;

/** The desk columns that a floor really has at its widest: the CEO floor is narrower. */
function columnsOfFloor(floorKey: string): number {
  return floorKey === CEO_FLOOR_ID ? CEO_FLOOR_COLUMNS : WIDEST_COLUMNS;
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
      const used = arrangementOf(input).map((entry) => entry.slot);
      expect(new Set(used).size).toBe(used.length);
      for (const name of used) expect(existing).toContain(name);
    }
  });

  test("never puts a kind in a slot whose capacity it exceeds", () => {
    for (const input of inputs) {
      const slots = everySlotOf(input);
      for (const { kind, slot } of arrangementOf(input)) {
        const home = slots.find((candidate) => candidate.name === slot);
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
          slot.kinds.filter((kind) => canHold(input, slot, kind)),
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

  test("never puts a kind twice on the floor outside the lead room (0089)", () => {
    for (const input of inputs) {
      const kinds = arrangementOf(input)
        .filter((entry) => !LEAD_SLOTS.includes(entry.slot))
        .map((entry) => entry.kind);
      expect(new Set(kinds).size).toBe(kinds.length);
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

  test("lists the slots of a team floor: the lead room, then each side wall from the back", () => {
    const { leadSlot, floorSlots, leadMiddleSlot } = slotsOf(TEAM_INPUT);
    expect(leadSlot).toEqual({ name: LEAD_SLOT, kinds: ["floor-lamp"] });
    expect(leadMiddleSlot).toEqual({
      name: LEAD_MIDDLE_SLOT,
      kinds: ["water-point"],
    });
    expect(centreAtWidestRoom(LEAD_SLOT)).toEqual({ x: 14, z: 28 });
    expect(centreAtWidestRoom(LEAD_MIDDLE_SLOT)).toEqual({ x: 18, z: 66 });
    expect(floorSlots.map((slot) => slot.name)).toEqual([
      "left-wall:2",
      "left-wall:3",
      "left-wall:4",
      "side-wall:0",
      "side-wall:1",
      "side-wall:2",
      "side-wall:3",
      "side-wall:4",
    ]);
    expect(centreAtWidestRoom("side-wall:0")).toEqual({
      x: WIDEST_ROOM_WIDTH - WALL_GAP,
      z: 84,
    });
    expect(centreAtWidestRoom("left-wall:4")).toEqual({ x: WALL_GAP, z: 436 });
  });
});

describe("the wall slots (0089)", () => {
  const inputs = sampleInputs();

  test("every slot of the open floor stands against a side wall, never between the desks", () => {
    for (const input of inputs) {
      if (input.floorKey === CEO_FLOOR_ID) continue;
      for (const { name } of slotsOf(input).floorSlots) {
        const [family] = name.split(":");
        expect(SIDE_WALL_FAMILIES).toContain(family);
      }
    }
  });

  test("a prop against a side wall faces into the room, and every other prop faces the viewer", () => {
    expect(facingOf("side-wall:3")).toBe("left");
    expect(facingOf("ceo-office:right")).toBe("left");
    expect(facingOf("left-wall:2")).toBe("right");
    for (const slot of [LEAD_SLOT, LEAD_MIDDLE_SLOT, "ceo-office:left"]) {
      expect(facingOf(slot)).toBe("front");
    }
  });

  test("a turned prop lies along its wall: its width runs with the wall", () => {
    for (const kind of PLACEABLE_ROOM_KINDS) {
      const { width, depth } = ROOM_FOOTPRINTS[kind];
      expect(floorFootprintOf(kind, "front")).toEqual({ x: width, z: depth });
      expect(floorFootprintOf(kind, "left")).toEqual({ x: depth, z: width });
      expect(floorFootprintOf(kind, "right")).toEqual({ x: depth, z: width });
    }
  });

  test("keeps the slots of a wall further apart than the longest kind, so two props never touch", () => {
    const longest = Math.max(
      ...PLACEABLE_ROOM_KINDS.map((kind) => ROOM_FOOTPRINTS[kind].width),
    );
    for (const family of SIDE_WALL_FAMILIES) {
      const centres = [0, 1, 2, 3, 4].map((index) =>
        centreAtWidestRoom(`${family}:${index}`),
      );
      centres.slice(1).forEach((centre, index) => {
        expect(centre.z - centres[index].z).toBeGreaterThan(longest);
      });
    }
  });

  test("a team floor has no left wall slot inside its lead room", () => {
    const { floorSlots } = slotsOf(TEAM_INPUT);
    const leftWall = floorSlots.filter(({ name }) =>
      name.startsWith("left-wall:"),
    );
    for (const { name } of leftWall) {
      expect(Number(name.split(":")[1])).toBeGreaterThanOrEqual(
        LEFT_WALL_SLOTS_IN_LEAD_ROOM,
      );
    }
    const noTeam = slotsOf({ ...TEAM_INPUT, floorKey: NO_TEAM_FLOOR_ID });
    expect(noTeam.floorSlots.map(({ name }) => name)).toContain("left-wall:0");
  });

  test("a slot against the right wall follows the wall at every room width", () => {
    for (const roomWidth of [408, 500, 599, 600, 983, 1128]) {
      const centreOf = slotCentreOf(roomWidth);
      expect(centreOf("ceo-office:right").x).toBe(roomWidth - WALL_GAP);
      expect(centreOf("side-wall:2").x).toBe(roomWidth - WALL_GAP);
      expect(centreOf("left-wall:2").x).toBe(WALL_GAP);
    }
  });

  test("leaves out of a slot of the right wall each kind that a nearer prop could hide (0064/OD-23)", () => {
    const kindsAt = (name: string) =>
      slotsOf(TEAM_INPUT).floorSlots.find((slot) => slot.name === name)!.kinds;
    expect(kindsAt("side-wall:1")).toEqual(["cabinet", "seating"]);
    expect(kindsAt("side-wall:4")).not.toContain("seating");
    expect(kindsAt("side-wall:2")).toEqual(PLACEABLE_ROOM_KINDS);
  });

  test("an unknown slot is an error", () => {
    expect(() => centreAtWidestRoom("cell:1:3")).toThrow("Unknown prop slot");
  });
});

describe("differentArrangements (SPEC Terms, 0064/D2)", () => {
  /** Places far apart, and one place a little beside another. */
  const centres: Record<string, SlotCentre> = {
    [LEAD_SLOT]: { x: 14, z: 28 },
    "side-wall:0": { x: 1122, z: 84 },
    "side-wall:2": { x: 1122, z: 260 },
    "side-wall:4": { x: 1122, z: 436 },
    "left-wall:3": { x: 6, z: 348 },
    "left-wall:3-nudged": { x: 6, z: 358 },
    "left-wall:4": { x: 6, z: 436 },
  };
  const centreOf: CentreOf = (slot) => centres[slot];
  const base: Arrangement = [
    prop("floor-lamp", LEAD_SLOT),
    prop("cabinet", "side-wall:0"),
    prop("seating", "side-wall:2"),
    prop("water-point", "left-wall:3"),
  ];

  test("does not differ for the same list", () => {
    expect(differentArrangements(base, base, centreOf)).toBe(false);
  });

  test("does not differ when one prop moved far", () => {
    const moved = base.map((entry) =>
      entry.kind === "cabinet" ? prop("cabinet", "side-wall:4") : entry,
    );
    expect(differenceCount(base, moved, centreOf)).toBe(1);
    expect(differentArrangements(base, moved, centreOf)).toBe(false);
  });

  test("does not differ when a prop moved only a little", () => {
    const nudged = base.map((entry) =>
      entry.kind === "water-point"
        ? prop("water-point", "left-wall:3-nudged")
        : entry,
    );
    expect(differentArrangements(base, nudged, centreOf)).toBe(false);
  });

  test("differs when two props moved far", () => {
    const moved = base.map((entry) => {
      if (entry.kind === "cabinet") return prop("cabinet", "side-wall:4");
      if (entry.kind === "water-point") {
        return prop("water-point", "left-wall:4");
      }
      return entry;
    });
    expect(differentArrangements(base, moved, centreOf)).toBe(true);
  });

  test("differs when one kind is replaced by another", () => {
    const replaced = base.map((entry) =>
      entry.kind === "cabinet" ? prop("floor-lamp", entry.slot) : entry,
    );
    expect(differenceCount(base, replaced, centreOf)).toBe(2);
    expect(differentArrangements(base, replaced, centreOf)).toBe(true);
  });

  test("pairs a repeated kind by the least total distance", () => {
    const first: Arrangement = [
      prop("cabinet", "side-wall:0"),
      prop("cabinet", "side-wall:4"),
    ];
    const second: Arrangement = [
      prop("cabinet", "side-wall:4"),
      prop("cabinet", "side-wall:0"),
    ];
    expect(differenceCount(first, second, centreOf)).toBe(0);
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
        if (!differentArrangements(first, second, centreAtWidestRoom)) count++;
      }
    });
    return count;
  }

  test("prints the share of pairs of team floors that do not differ", () => {
    const next = seededPicker(hashText(SC002_SEED));
    let alikePairs = 0;
    for (let office = 0; office < OFFICES; office++) {
      const floors = Array.from({ length: TEAMS_PER_OFFICE }, () =>
        arrangementOf({
          floorKey: teamIdFrom(next),
          columns: WIDEST_COLUMNS,
          deskCount: EIGHT_DESKS,
        }),
      );
      alikePairs += nonDifferentPairs(floors);
    }
    const share = alikePairs / (OFFICES * PAIRS_PER_OFFICE);
    console.log(
      `SC-002 guide (seed ${SC002_SEED}): ${share.toFixed(3)} of the pairs do not differ (at most ${MAX_ALIKE_PAIR_SHARE}); report only`,
    );
  });
});
