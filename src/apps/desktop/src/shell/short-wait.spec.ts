// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { waitText } from "../modules/needs-you";
import { shortWait, spokenWait } from "./short-wait";

const NOW = 10_000_000;
const SECOND_MS = 1_000;
const MINUTE_MS = 60 * SECOND_MS;
const HOUR_MS = 60 * MINUTE_MS;

describe("shortWait", () => {
  test.each([
    [5 * SECOND_MS, "5s"],
    [14 * MINUTE_MS, "14m"],
    [HOUR_MS + 5 * MINUTE_MS, "1h 5m"],
    [2 * HOUR_MS, "2h 0m"],
  ])("shortens the wait of %d ms to %s", (waitedMs, expected) => {
    expect(shortWait(waitText(NOW - waitedMs, NOW))).toBe(expected);
  });

  test("returns text in another shape as it is", () => {
    expect(shortWait("soon")).toBe("soon");
  });
});

describe("spokenWait", () => {
  test.each([
    [SECOND_MS, "waiting 1 second"],
    [50 * SECOND_MS, "waiting 50 seconds"],
    [14 * MINUTE_MS, "waiting 14 minutes"],
    [HOUR_MS + 5 * MINUTE_MS, "waiting 1 hour 5 minutes"],
    [2 * HOUR_MS, "waiting 2 hours 0 minutes"],
  ])("spells out the wait of %d ms as %s", (waitedMs, expected) => {
    expect(spokenWait(waitText(NOW - waitedMs, NOW))).toBe(expected);
  });

  test("returns text in another shape as it is", () => {
    expect(spokenWait("soon")).toBe("soon");
  });
});
