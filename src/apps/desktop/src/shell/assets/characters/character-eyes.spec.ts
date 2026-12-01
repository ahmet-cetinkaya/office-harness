// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { lookOf } from "./character-eyes";

describe("eyes by status (0032)", () => {
  test("working looks down, blinks, and lights the laptop", () => {
    const look = lookOf("working");
    expect(look.shape).toBe("open");
    expect(look.gaze.y).toBeGreaterThan(0);
    expect(look.blinks).toBe(true);
    expect(look.laptop).toBe("lit");
  });

  test("waiting for input is wide open and looks forward", () => {
    const look = lookOf("waiting_for_input");
    expect(look.shape).toBe("open");
    expect(look.gaze).toEqual({ x: 0, y: 0 });
  });

  test("failed shows crosses", () => {
    expect(lookOf("failed").shape).toBe("cross");
  });

  test("asleep is closed with the sleep sign", () => {
    const look = lookOf("asleep");
    expect(look.shape).toBe("closed");
    expect(look.hasSleepSign).toBe(true);
  });

  test("stopped is open, faded, and does not blink", () => {
    const look = lookOf("stopped");
    expect(look.shape).toBe("open");
    expect(look.isFaded).toBe(true);
    expect(look.blinks).toBe(false);
  });

  test("starting is half open", () => {
    expect(lookOf("starting").shape).toBe("half");
  });

  test("exited is closed with no sleep sign and a closed laptop", () => {
    const look = lookOf("exited");
    expect(look.shape).toBe("closed");
    expect(look.hasSleepSign).toBe(false);
    expect(look.laptop).toBe("closed");
  });

  test("interrupted is half open and looks to the side", () => {
    const look = lookOf("interrupted");
    expect(look.shape).toBe("half");
    expect(look.gaze.x).toBeGreaterThan(0);
  });

  test("only asleep has the sleep sign and only stopped is faded", () => {
    const statuses = [
      "working",
      "waiting_for_input",
      "failed",
      "asleep",
      "stopped",
      "starting",
      "exited",
      "interrupted",
    ];
    expect(statuses.filter((s) => lookOf(s).hasSleepSign)).toEqual(["asleep"]);
    expect(statuses.filter((s) => lookOf(s).isFaded)).toEqual(["stopped"]);
  });

  test("working bobs, waiting for input and asleep breathe, the rest stand still", () => {
    const statuses = [
      "working",
      "waiting_for_input",
      "failed",
      "asleep",
      "stopped",
      "starting",
      "exited",
      "interrupted",
    ];
    expect(statuses.map((status) => lookOf(status).movement)).toEqual([
      "bob",
      "breathe",
      "still",
      "breathe",
      "still",
      "still",
      "still",
      "still",
    ]);
  });

  test("a status that is new looks like starting", () => {
    expect(lookOf("paused")).toEqual(lookOf("starting"));
  });
});
