// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { onlyModelOf, placeOf, type ModelProgram } from "./meaning";

const program = (address: string, ...names: string[]): ModelProgram => ({
  address,
  program: "ollama",
  reach: "this_computer",
  models: names.map((name) => ({ name, size_bytes: null })),
});

describe("the only model of the programs", () => {
  test("is the one that they offer, also when it is named twice", () => {
    expect(onlyModelOf([program("a"), program("b", "m", "m")])).toEqual({
      address: "b",
      model: "m",
    });
  });

  test("is none when nothing or more than one is offered", () => {
    expect(onlyModelOf([])).toBeNull();
    expect(onlyModelOf([program("a", "m", "n")])).toBeNull();
    expect(onlyModelOf([program("a", "m"), program("b", "m")])).toBeNull();
  });
});

test("only the two usual addresses show under this computer", () => {
  expect(placeOf("http://127.0.0.1:11434")).toBe("here");
  expect(placeOf("http://127.0.0.1:1234")).toBe("here");
  expect(placeOf("http://127.0.0.1:8080")).toBe("elsewhere");
  expect(placeOf("http://192.168.1.20:11434")).toBe("elsewhere");
});
