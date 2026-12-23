// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { ARRIVAL_MS, createArrivalGuard } from "./arrival-guard";

function guardAt() {
  let time = 1_000;
  return {
    guard: createArrivalGuard(() => time),
    pass: (ms: number) => (time += ms),
  };
}

describe("createArrivalGuard", () => {
  test("refuses an activation that began right after the detail came", () => {
    const { guard, pass } = guardAt();

    pass(ARRIVAL_MS - 1);
    guard.press();
    pass(ARRIVAL_MS);
    expect(guard.accepts()).toBe(false);

    guard.press();
    expect(guard.accepts()).toBe(true);
  });

  test("refuses a held key", () => {
    const { guard, pass } = guardAt();
    pass(ARRIVAL_MS * 2);

    guard.press(true);

    expect(guard.accepts()).toBe(false);
  });
});
