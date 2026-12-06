// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { waitText } from "../modules/needs-you";
import { shortWait } from "./short-wait";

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
