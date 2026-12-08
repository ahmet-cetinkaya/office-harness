// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { serverStatusOf } from "./server-status";

describe("server status", () => {
  test("says running once the office is read", () => {
    expect(serverStatusOf("ready")).toEqual({
      text: "Server running",
      tone: "ok",
    });
  });

  test("says the office is being read while it loads", () => {
    expect(serverStatusOf("loading").tone).toBe("pending");
  });

  test("says the server did not answer when the office read failed", () => {
    expect(serverStatusOf("failed")).toEqual({
      text: "Server did not answer",
      tone: "bad",
    });
  });
});
