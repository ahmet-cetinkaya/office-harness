// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  DAY_LOOK,
  lookKeyOf,
  lookNameOf,
  NIGHT_LOOK,
  officeLookOf,
  phaseAt,
  type OfficeLook,
} from "./office-look";

const MINUTES_PER_DAY = 1440;

function at(hour: number, minute: number): Date {
  return new Date(2026, 5, 15, hour, minute);
}

function followAt(hour: number, minute: number): OfficeLook {
  return officeLookOf({
    time: at(hour, minute),
    officeLight: "follow",
    isForcedColors: false,
  });
}

function eachMinuteOfDay(): { hour: number; minute: number }[] {
  return Array.from({ length: MINUTES_PER_DAY }, (_, index) => ({
    hour: Math.floor(index / 60),
    minute: index % 60,
  }));
}

describe("phase of a local time", () => {
  test("splits the day at 06:00, 07:00, 18:00, and 19:00", () => {
    expect(phaseAt(at(5, 59)).phase).toBe("night");
    expect(phaseAt(at(6, 0))).toEqual({ phase: "dawn", minute: 0 });
    expect(phaseAt(at(6, 59))).toEqual({ phase: "dawn", minute: 59 });
    expect(phaseAt(at(7, 0)).phase).toBe("day");
    expect(phaseAt(at(17, 59)).phase).toBe("day");
    expect(phaseAt(at(18, 30))).toEqual({ phase: "dusk", minute: 30 });
    expect(phaseAt(at(19, 0)).phase).toBe("night");
  });
});

describe("look under Follow the time of day (0092/FR-001, FR-003)", () => {
  test("is the day look from 07:00 to 17:59", () => {
    for (const { hour, minute } of eachMinuteOfDay()) {
      if (hour < 7 || hour > 17) continue;
      expect(followAt(hour, minute)).toEqual({ step: 0, areLampsLit: false });
    }
  });

  test("is the night look from 19:00 to 05:59", () => {
    for (const { hour, minute } of eachMinuteOfDay()) {
      if (hour >= 6 && hour < 19) continue;
      expect(followAt(hour, minute)).toEqual({ step: 60, areLampsLit: true });
    }
  });

  test("steps toward night through dusk and lights the lamps at 18:30", () => {
    expect(followAt(18, 0)).toEqual({ step: 1, areLampsLit: false });
    expect(followAt(18, 29)).toEqual({ step: 30, areLampsLit: false });
    expect(followAt(18, 30)).toEqual({ step: 31, areLampsLit: true });
    expect(followAt(18, 59)).toEqual({ step: 60, areLampsLit: true });
  });

  test("steps toward day through dawn and puts the lamps out at 06:30", () => {
    expect(followAt(6, 0)).toEqual({ step: 59, areLampsLit: true });
    expect(followAt(6, 29)).toEqual({ step: 30, areLampsLit: true });
    expect(followAt(6, 30)).toEqual({ step: 29, areLampsLit: false });
    expect(followAt(6, 59)).toEqual({ step: 0, areLampsLit: false });
  });

  test("gives 18:59 the look of 19:00 and 06:59 the look of 07:00", () => {
    expect(followAt(18, 59)).toEqual(followAt(19, 0));
    expect(followAt(6, 59)).toEqual(followAt(7, 0));
  });

  test("changes the key 60 times from 17:55 to 19:05 and never after 19:00", () => {
    let changes = 0;
    let changesAfterNight = 0;
    let previous = lookKeyOf(followAt(17, 55));
    for (let minute = 17 * 60 + 56; minute <= 19 * 60 + 5; minute += 1) {
      const key = lookKeyOf(followAt(Math.floor(minute / 60), minute % 60));
      if (key !== previous) {
        changes += 1;
        if (minute > 19 * 60) changesAfterNight += 1;
      }
      previous = key;
    }
    expect(changes).toBe(60);
    expect(changesAfterNight).toBe(0);
  });

  test("changes the key 60 times from 05:55 to 07:05", () => {
    let changes = 0;
    let previous = lookKeyOf(followAt(5, 55));
    for (let minute = 5 * 60 + 56; minute <= 7 * 60 + 5; minute += 1) {
      const key = lookKeyOf(followAt(Math.floor(minute / 60), minute % 60));
      if (key !== previous) changes += 1;
      previous = key;
    }
    expect(changes).toBe(60);
  });

  test("tells a dusk step from the dawn step of the same number by its lamps", () => {
    expect(followAt(18, 29).step).toBe(followAt(6, 29).step);
    expect(lookKeyOf(followAt(18, 29))).not.toBe(lookKeyOf(followAt(6, 29)));
  });
});

describe("look under a fixed choice or forced colors", () => {
  test("Always day and Always night ignore the time", () => {
    for (const { hour, minute } of eachMinuteOfDay()) {
      const time = at(hour, minute);
      const base = { time, isForcedColors: false };
      expect(officeLookOf({ ...base, officeLight: "day" })).toEqual(DAY_LOOK);
      expect(officeLookOf({ ...base, officeLight: "night" })).toEqual(
        NIGHT_LOOK,
      );
    }
  });

  test("forced colors give the day look under each choice (0092/FR-001)", () => {
    for (const officeLight of ["follow", "day", "night"] as const) {
      expect(
        officeLookOf({ time: at(23, 0), officeLight, isForcedColors: true }),
      ).toEqual(DAY_LOOK);
    }
  });
});

describe("look names", () => {
  test("name the two ends and the steps between", () => {
    expect(lookNameOf(DAY_LOOK)).toBe("day");
    expect(lookNameOf(NIGHT_LOOK)).toBe("night");
    expect(lookNameOf({ step: 17, areLampsLit: false })).toBe("step-17");
  });
});
