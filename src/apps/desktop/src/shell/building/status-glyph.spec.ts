// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { statusGlyphPath } from "./status-glyph";

const STATUSES = [
  "working",
  "waiting_for_input",
  "failed",
  "asleep",
  "stopped",
  "starting",
  "exited",
  "interrupted",
];

describe("statusGlyphPath", () => {
  test("every status has a path", () => {
    for (const status of STATUSES) {
      expect(statusGlyphPath(status).length).toBeGreaterThan(0);
    }
  });

  test("the statuses that tell the user to look differ from each other", () => {
    const paths = [
      "working",
      "waiting_for_input",
      "failed",
      "asleep",
      "stopped",
    ].map(statusGlyphPath);
    expect(new Set(paths).size).toBe(paths.length);
  });

  test("an unknown status gets the ring that starting also uses", () => {
    expect(statusGlyphPath("something_new")).toBe(statusGlyphPath("starting"));
  });
});
