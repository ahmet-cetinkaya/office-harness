// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  DESK_SIDES,
  deskPropPartsOf,
  deskPropSetKey,
  deskPropSetOf,
  type DeskProp,
} from "./desk-props";
import { DESK_KINDS } from "./furniture-kinds";
import { seededPicker } from "./prop-identity";

const CALLS = 1_000;
const OFFICES = 1_000;
const AGENTS_PER_FLOOR = 8;
/** SC-004: at least 5 different sets on a floor of 8 in 9 of 10 offices. */
const MIN_DIFFERENT_SETS = 5;
const MIN_OFFICES_WITH_VARIETY = 900;
const SIMULATION_SEED = 64_004;
const HEX_DIGITS = 16;

/** A random agent id in the shape of a UUID, from a seeded picker. */
function agentIdFrom(pick: () => number): string {
  const hex = Array.from({ length: 32 }, () =>
    Math.floor(pick() * HEX_DIGITS).toString(HEX_DIGITS),
  ).join("");
  return [
    hex.slice(0, 8),
    hex.slice(8, 12),
    hex.slice(12, 16),
    hex.slice(16, 20),
    hex.slice(20),
  ].join("-");
}

describe("desk prop sets (0064/D1, D4; FR-003, SC-004)", () => {
  test("the same agent id gives the same set on every call", () => {
    const first = deskPropSetOf("agent-ada");
    for (let call = 0; call < CALLS; call += 1) {
      expect(deskPropSetOf("agent-ada")).toEqual(first);
    }
  });

  test("the set of an id is the same in every session and on every machine", () => {
    // Pinned values: a change of the hash or the draw would move every desk.
    expect(deskPropSetOf("agent-ada")).toEqual([
      { kind: "cup", side: "left" },
      { kind: "paper-stack", side: "right" },
    ]);
    expect(deskPropSetOf("agent-bob")).toEqual([
      { kind: "book", side: "left" },
      { kind: "paper-stack", side: "right" },
    ]);
  });

  test("the text of the built parts names every part of the pinned sets", () => {
    // Pinned values: a part that goes missing or changes tone changes the
    // text that the desk reports. The e2e checks read that text only for its
    // shape and for the same text before and after a change, so this test is
    // the one that catches a missing part.
    const desk = { center: { x: 0, y: 0, z: 0 }, size: { x: 60, y: 7, z: 30 } };
    const builtKeyOf = (agentId: string) =>
      deskPropPartsOf(deskPropSetOf(agentId), desk).builtKey;
    expect(builtKeyOf("agent-ada")).toBe(
      "left:cup:cup-body|right:paper-stack:paper+paper+paper",
    );
    expect(builtKeyOf("agent-bob")).toBe(
      "left:book:book-red+paper+book-red+laptop+laptop|right:paper-stack:paper+paper+paper",
    );
  });

  test("every set holds 1 or 2 desk props, at most one on each side of the laptop", () => {
    const pick = seededPicker(SIMULATION_SEED);
    for (let agent = 0; agent < CALLS * 10; agent += 1) {
      const set = deskPropSetOf(agentIdFrom(pick));
      expect(set.length).toBeGreaterThanOrEqual(1);
      expect(new Set(set.map(({ side }) => side)).size).toBe(set.length);
      for (const { kind, side } of set) {
        expect(DESK_KINDS).toContain(kind);
        expect(DESK_SIDES).toContain(side);
      }
    }
  });

  test("the desks of one floor show at least 5 different sets in 9 of 10 offices", () => {
    const pick = seededPicker(SIMULATION_SEED);
    let officesWithVariety = 0;
    for (let office = 0; office < OFFICES; office += 1) {
      const keys = new Set(
        Array.from({ length: AGENTS_PER_FLOOR }, () =>
          deskPropSetKey(deskPropSetOf(agentIdFrom(pick))),
        ),
      );
      if (keys.size >= MIN_DIFFERENT_SETS) officesWithVariety += 1;
    }
    expect(officesWithVariety).toBeGreaterThanOrEqual(MIN_OFFICES_WITH_VARIETY);
  });

  test("two sets differ when a prop differs in kind or in side", () => {
    const cupLeft: DeskProp[] = [{ kind: "cup", side: "left" }];
    const cupRight: DeskProp[] = [{ kind: "cup", side: "right" }];
    const bookLeft: DeskProp[] = [{ kind: "book", side: "left" }];
    const cupLeftBookRight: DeskProp[] = [
      { kind: "cup", side: "left" },
      { kind: "book", side: "right" },
    ];
    expect(deskPropSetKey(cupLeft)).toBe(deskPropSetKey([...cupLeft]));
    expect(deskPropSetKey(cupLeft)).not.toBe(deskPropSetKey(cupRight));
    expect(deskPropSetKey(cupLeft)).not.toBe(deskPropSetKey(bookLeft));
    expect(deskPropSetKey(cupLeft)).not.toBe(deskPropSetKey(cupLeftBookRight));
  });

  test("every one of the 35 sets can show", () => {
    const pick = seededPicker(SIMULATION_SEED);
    const keys = new Set<string>();
    for (let agent = 0; agent < CALLS * 10; agent += 1) {
      keys.add(deskPropSetKey(deskPropSetOf(agentIdFrom(pick))));
    }
    expect(keys.size).toBe((DESK_KINDS.length + 1) ** 2 - 1);
  });
});
