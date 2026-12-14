// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { hashText, seededPicker } from "./prop-identity";

const SEQUENCE_LENGTH = 50;

function draws(seed: number, count: number): number[] {
  const next = seededPicker(seed);
  return Array.from({ length: count }, () => next());
}

describe("hashText (0064/D1)", () => {
  test("gives the published FNV-1a vectors", () => {
    expect(hashText("")).toBe(0x811c9dc5);
    expect(hashText("a")).toBe(0xe40c292c);
    expect(hashText("foobar")).toBe(0xbf9cf968);
  });

  test("hashes the UTF-8 bytes, so a non-ASCII text has one fixed value", () => {
    expect(hashText("é")).toBe(513665217);
    expect(hashText("0064-sc002")).toBe(1841067682);
  });

  test("always returns an unsigned 32-bit integer", () => {
    for (const text of ["", "x", "team-1|5|8", "ünï-çödé", "a".repeat(500)]) {
      const hash = hashText(text);
      expect(Number.isInteger(hash)).toBe(true);
      expect(hash).toBeGreaterThanOrEqual(0);
      expect(hash).toBeLessThan(2 ** 32);
    }
  });
});

describe("seededPicker (0064/D1)", () => {
  test("returns fixed values for a fixed seed", () => {
    expect(draws(0, 3)).toEqual([
      0.26642920868471265, 0.0003297457005828619, 0.2232720274478197,
    ]);
    expect(draws(hashText("0064-sc002"), 3)).toEqual([
      0.24851119029335678, 0.11854266305454075, 0.8929630208294839,
    ]);
  });

  test("returns the same sequence for the same seed", () => {
    expect(draws(12345, SEQUENCE_LENGTH)).toEqual(
      draws(12345, SEQUENCE_LENGTH),
    );
  });

  test("returns another sequence for another seed", () => {
    expect(draws(1, SEQUENCE_LENGTH)).not.toEqual(draws(2, SEQUENCE_LENGTH));
  });

  test("keeps every number in [0, 1)", () => {
    for (const value of draws(99, 1_000)) {
      expect(value).toBeGreaterThanOrEqual(0);
      expect(value).toBeLessThan(1);
    }
  });
});
